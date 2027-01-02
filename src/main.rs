#![deny(warnings)]

use anyhow::{Error, Result, bail, format_err};
use chrono::{DateTime, Duration, Local};
use diffy::create_patch;
use futures::future::{BoxFuture, FutureExt, select_all};
use lazy_static::lazy_static;
use log::{debug, error, info, warn};
use pulldown_cmark::{Event, Parser, Tag};
use regex::Regex;
use reqwest::{Client, StatusCode, Url, header, redirect::Policy};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::io::Write;
use std::ops::Div;
use std::sync::LazyLock;
use std::time;
use std::{cmp::Ordering, fs};
use thiserror::Error;
use tokio::sync::Semaphore;
use tokio::sync::SemaphorePermit;

const MINIMUM_GITHUB_STARS: u32 = 50;
const MINIMUM_CARGO_DOWNLOADS: u32 = 2000;
const MINIMUM_RUST_PERCENTAGE: f64 = 0.01; // FIXME: this should probably be higher

const MIN_BETWEEN_CHECKS: LazyLock<Duration> = LazyLock::new(|| Duration::days(3));
const MAX_ALLOWED_FAILED: LazyLock<Duration> = LazyLock::new(|| Duration::days(7));

// Allow overriding the needed stars for a section. "level" is the header level in the markdown, default is MINIMUM_GITHUB_STARS
// In general, we should just use the defaults. However, for some areas where there's not a lot of well-starred projects, but a
// few that are say just below the thresholds, then it's worth reducing the thresholds so we can get a few more projects.
fn override_stars(level: u32, text: &str) -> Option<u32> {
    if level == 2 && text.contains("Resources") {
        // This is zero because a lot of the resources are non-github/non-cargo links and overriding for all would be annoying
        // These should be evaluated with more primitive means
        Some(0)
    } else {
        None // i.e. use defaults
    }
}

// Allow overriding the needed percentage for a section. "level" is the header level in the markdown, default is MINIMUM_RUST_PERCENTAGE
// In general, we should just use the defaults. However, some projects includes a lot a other file types, like GAMES and resource files,
// then it's worth reducing the thresholds so we can get a few more projects.
fn override_rust_percentage(level: u32, text: &str) -> Option<f64> {
    if level == 2 && text.contains("Resources") {
        // This is zero because a lot of the resources are non-github/non-cargo links and overriding for all would be annoying
        // These should be evaluated with more primitive means
        Some(0.0)
    } else {
        None // i.e. use defaults
    }
}

lazy_static! {
    // We don't explicitly check these, because they just bug out in GitHub. We're _hoping_ they don't go away!
    static ref ASSUME_WORKS: Vec<String> = vec![
        "https://www.reddit.com/r/rust/",
        "https://opcfoundation.org/about/opc-technologies/opc-ua/",
        "https://arangodb.com",
        "https://git.sr.ht/~lessa/pepper",
        "https://www.gnu.org/software/emacs/",
        "http://www.gnu.org/software/gsl/",
        "https://labex.io/skilltrees/rust",
        "https://github.com/TraceMachina/nativelink", // probably broken because @palfrey now works for them...
        "https://www.vulkan.org/",
        "https://www.modbus.org/",
        "https://portmedia.sourceforge.net/portmidi/",
        "https://gitlab.torproject.org/tpo/core/arti",
        "https://cloudsmith.com/product/formats/cargo-registry",
        "https://www.sfml-dev.org/" // keeps on breaking
    ].iter().map(|s| s.to_string()).collect();

    // Overrides for popularity count, each needs a good reason (i.e. downloads/stars we don't support automatic counting of)
    // Each is a URL that's "enough" for an item to pass the popularity checks
    static ref POPULARITY_OVERRIDES: Vec<String> = vec![
        "https://pijul.org", // Uses it's own VCS at https://nest.pijul.com/pijul/pijul with 190 stars at last check
        "https://gitlab.com/veloren/veloren", // No direct gitlab support, but >1000 stars there
        "https://gitlab.redox-os.org/redox-os/redox", // 394 stars
        "https://marketplace.visualstudio.com/items?itemName=vadimcn.vscode-lldb", // > 350k downloads
        "https://gitpod.io", // https://github.com/gitpod-io/gitpod has 4.7k stars
        "https://wiki.gnome.org/Apps/Builder", // https://gitlab.gnome.org/GNOME/gnome-builder has 133 stars
        "https://www.jetbrains.com/rust/", // popular closed-source IDE, free for non-commercial use
        "https://marketplace.visualstudio.com/items?itemName=tamasfe.even-better-toml", // > 1M downloads
        "https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer", // > 260k downloads
        "https://marketplace.visualstudio.com/items?itemName=rust-lang.rust", // > 1M downloads
        "https://docs.rs", // https://github.com/rust-lang/docs.rs has >600 stars
        "https://github.com/rust-bio", // https://github.com/rust-bio/rust-bio on it's own has >900 stars
        "https://github.com/contain-rs", // Lots of repos with good star counts
        "https://github.com/georust", // Lots of repos with good star counts
        "https://github.com/rust-qt", // Various high-stars repositories
        "https://chromium.googlesource.com/chromiumos/platform/crosvm/", // Can't tell count directly, but various mirrors of it (e.g. https://github.com/dgreid/crosvm) have enough stars that it's got enough interest
        "https://crates.io", // This one gets a free pass :)
        "https://cloudsmith.com/product/formats/cargo-registry", // First private cargo registry (https://cloudsmith.com/blog/worlds-first-private-cargo-registry-w-cloudsmith-rust/) and not much in the way of other options yet. See also https://github.com/rust-unofficial/awesome-rust/pull/1141#discussion_r688711555
        "https://gitlab.com/ttyperacer/terminal-typeracer", // GitLab repo with >40 stars.
        "https://gitlab.com/hoptodesk/hoptodesk", // GitLab repo with 155 stars at time of writing
        "https://github.com/esp-rs", // Espressif Rust Organization (Organizations have no stars).
        "https://github.com/arkworks-rs", // Rust ecosystem for zkSNARK programming (Organizations have no stars)
        "https://marketplace.visualstudio.com/items?itemName=jinxdash.prettier-rust", // https://github.com/jinxdash/prettier-plugin-rust has >50 stars
        "https://github.com/andoriyu/uclicious", // FIXME: CI hack. the crate has a higher count, but we don't refresh.
        "https://marketplace.visualstudio.com/items?itemName=fill-labs.dependi", // marketplace link , but also has enough stars
        "https://github.com/TraceMachina/nativelink", // 1.4k stars, probably broken because @palfrey now works for them...
        "https://www.repoflow.io", // added per discussion in the RepoFlow pull request: https://github.com/rust-unofficial/awesome-rust/pull/2054 (see package downloads: https://app.repoflow.io/repoflow-public/package/f429fabf-6289-49c2-acd9-791b39eac746)
        "https://framagit.org/ppom/reaction", // has 56 stars at time of writing
        "https://github.com/shleder/vetto", // added per alternative popularity metrics clause (>8,000 monthly downloads on npm: https://www.npmjs.com/package/@shledery/vetto)
        "https://github.com/Ekin-Kahraman/rustscenic", // 3,557 PyPI downloads excluding mirrors, 2026-05-06 to 2026-10-25: https://pypistats.org/api/packages/rustscenic/overall?mirrors=false
        "https://github.com/pygrpc/pygrpc-native", // 5,685 PyPI downloads excluding mirrors, 2026-10-24 to 2026-11-10: https://pypistats.org/api/packages/pygrpc-native/overall?mirrors=false
        "https://depot.dev/docs/packages/cargo", // closed-source hosted Cargo registry, so no repo to count; Depot's CLI (https://github.com/depot/cli) has >200 stars
        "https://github.com/Squirreljetpack/fist", // >2,000 npm downloads (https://www.npmjs.com/package/@squirreljetpack/fist) and >800 GitHub release downloads
        "https://github.com/dfbustosus/llmrace", // 4,901 PyPI downloads excluding mirrors, 2026-11-25 to 2026-12-20: https://pypistats.org/api/packages/llmrace/overall?mirrors=false
        "https://github.com/BackWrite/BackWriteOSS", // 4,477 combined companion-package npm downloads, 2026-11-23 to 2026-12-22: CLI 2,464 https://api.npmjs.org/downloads/point/2026-11-23:2026-12-22/@backwrite/cli ; MCP 2,013 https://api.npmjs.org/downloads/point/2026-11-23:2026-12-22/@backwrite/mcp
        "https://github.com/MertBak/battray", // 14,881 GitHub Release binary/installer downloads (23,994 total asset downloads): https://api.github.com/repos/MertBak/battray/releases and https://somsubhra.github.io/github-release-stats/?username=MertBak&repository=battray
        "https://github.com/InnerWarden/inner-warden", // 2,154 npm downloads of the Rust binary package, 2026-11-26 to 2026-12-25: https://api.npmjs.org/downloads/point/2026-11-26:2026-12-25/innerwarden
        "https://github.com/mstieblov/oxium", // 3,912 npm downloads (2026-11-27 to 2026-12-26): https://api.npmjs.org/downloads/point/2026-11-27:2026-12-26/oxium ; 2,664 PyPI downloads excluding mirrors: https://pypistats.org/api/packages/oxium/overall?mirrors=false
        "https://github.com/apenugon/maraca", // 2,000 GitHub Release binary downloads (2,125 total asset downloads) + 20,766 verified package downloads on maraca.dev: https://api.github.com/repos/apenugon/maraca/releases , https://somsubhra.github.io/github-release-stats/?username=apenugon&repository=maraca , https://maraca.dev/api/v1/stats
    ].iter().map(|s| s.to_string()).collect();

    // Overrides for rust percentage. Most of these are "this is a tool for rust, but not written in rust", or closed source
    static ref RUST_PERCENTAGE_OVERRIDE: Vec<String> = vec![
        "https://github.com/4worlds4w-svg/inkwell", // 1.3.0 checked with strings, built with rust 1.94.0
        "https://github.com/nix-community/fenix", // nix for rust
        "https://github.com/SiegeLord/RustCMake",
        "https://github.com/cs01/gdbgui",
        "https://github.com/racer-rust/emacs-racer",
        "https://github.com/warpdotdev/Warp",
        "https://github.com/Marve10s/Better-Fullstack",
        "https://github.com/emk/rust-musl-builder",
        "https://github.com/liuchong/docker-rustup",
        "https://github.com/rust-lang/docker-rust",
        "https://github.com/emk/heroku-buildpack-rust",
        "https://github.com/japaric/rust-cross",
        "https://github.com/eclipse-corrosion/corrosion",
        "https://github.com/fiatjaf/module-linker",
        "https://github.com/emacs-rustic/rustic",
        "https://github.com/rust-lang/rust-mode",
        "https://github.com/madeso/ride",
        "https://github.com/Saecki/crates.nvim",
        "https://github.com/rust-lang/rust.vim",
        "https://github.com/racer-rust/vim-racer",
        "https://github.com/jameysharp/corrode",
        "https://github.com/ozkriff/awesome-quads",
        "https://github.com/rofrol/awesome-wgpu",
        "https://depot.dev/docs/packages/cargo", // closed-source hosted Cargo registry
    ].iter().map(|s| s.to_string()).collect();
}

#[derive(Debug, Error, Serialize, Deserialize)]
enum CheckerError {
    #[error("failed to try url")]
    NotTried, // Generally shouldn't happen, but useful to have

    #[error("http error: {status}")]
    HttpError {
        status: u16,
        location: Option<String>,
    },

    #[error("too many requests")]
    TooManyRequests,

    #[error("reqwest error: {error}")]
    ReqwestError { error: String },

    #[error("travis build is unknown")]
    TravisBuildUnknown,

    #[error("travis build image with no branch")]
    TravisBuildNoBranch,
}

fn formatter(err: &CheckerError, url: &String) -> String {
    match err {
        CheckerError::HttpError { status, location } => match location {
            Some(loc) => {
                format!("[{}] {} -> {}", status, url, loc)
            }
            None => {
                format!("[{}] {}", status, url)
            }
        },
        CheckerError::TravisBuildUnknown => {
            format!("[Unknown travis build] {}", url)
        }
        CheckerError::TravisBuildNoBranch => {
            format!("[Travis build image with no branch specified] {}", url)
        }
        _ => {
            format!("{:?}", err)
        }
    }
}

struct MaxHandles {
    remaining: Semaphore,
}

struct Handle<'a> {
    _permit: SemaphorePermit<'a>,
}

impl MaxHandles {
    fn new(max: usize) -> MaxHandles {
        MaxHandles {
            remaining: Semaphore::new(max),
        }
    }

    async fn get(&'_ self) -> Handle<'_> {
        let permit = self.remaining.acquire().await.unwrap();
        Handle { _permit: permit }
    }
}

impl<'a> Drop for Handle<'a> {
    fn drop(&mut self) {
        debug!("Dropping");
    }
}

lazy_static! {
    static ref CLIENT: Client = Client::builder()
        .danger_accept_invalid_certs(true) // because some certs are out of date
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10.14; rv:68.0) Gecko/20100101 Firefox/68.0") // so some sites (e.g. sciter.com) don't reject us
        .redirect(Policy::none())
        .pool_max_idle_per_host(0)
        .timeout(time::Duration::from_secs(20))
        .build().unwrap();

    // This is to avoid errors with running out of file handles, so we only do 20 requests at a time
    static ref HANDLES: MaxHandles = MaxHandles::new(20);
}

fn get_url(url: String) -> BoxFuture<'static, (String, Result<(), CheckerError>)> {
    debug!("Need handle for {}", url);
    async move {
        let _handle = HANDLES.get().await;
        get_url_core(url).await
    }
    .boxed()
}

lazy_static! {
    static ref GITHUB_REPO_REGEX: Regex =
        Regex::new(r"^https://github.com/(?P<org>[^/]+)/(?P<repo>[^/^#]+)(.*)").unwrap();
    static ref GITHUB_API_REGEX: Regex = Regex::new(r"https://api.github.com/").unwrap();
    static ref CRATE_REGEX: Regex =
        Regex::new(r"https://crates.io/crates/(?P<crate>[^/]+)/?$").unwrap();
    static ref ITEM_REGEX: Regex =
        Regex::new(r"(?P<repo>(\S+)(/\S+)?)(?P<crate> \[\S*\])? - (?P<desc>\S.+)").unwrap();
}

#[derive(Deserialize, Debug)]
struct GitHubStars {
    stargazers_count: u32,
    archived: bool,
}

type GitHubLanguageInfo = HashMap<String, usize>;

fn is_github_api_rate_limit_err(err: &reqwest::Error) -> bool {
    if let Some(status) = err.status() {
        status.as_u16() == 403
    } else {
        false
    }
}

fn is_github_api_rate_limit_resp(resp: &reqwest::Response) -> bool {
    resp.status().as_u16() == 403
}

async fn get_stars(github_url: &str) -> Result<Option<u32>, Error> {
    warn!("Downloading GitHub stars for {}", github_url);
    let rewritten = GITHUB_REPO_REGEX
        .replace_all(github_url, "https://api.github.com/repos/$org/$repo")
        .to_string();
    let mut req = CLIENT.get(&rewritten);
    if let Ok(username) = env::var("USERNAME_FOR_GITHUB") {
        if let Ok(password) = env::var("TOKEN_FOR_GITHUB") {
            // needs a token with at least public_repo scope
            req = req.basic_auth(username, Some(password));
        }
    }

    let resp = req.send().await;
    match resp {
        Err(err) if is_github_api_rate_limit_err(&err) => {
            panic!("API request error for {github_url}: {err}");
        }
        Err(err) => {
            warn!("Error while getting {github_url}: {err}");
            return Err(err.into());
        }
        Ok(resp) => {
            if resp.status().is_redirection() {
                warn!("Hit redirect for {github_url}");
                bail!("Hit redirect for {github_url}");
            }
            if is_github_api_rate_limit_resp(&resp) {
                let raw = resp.text().await.unwrap();
                panic!("API rate limit err for {github_url}: {raw}");
            }
            let raw = resp.text().await.unwrap();
            let data = match serde_json::from_str::<GitHubStars>(&raw) {
                Ok(val) => val,
                Err(err) => {
                    warn!("Error while getting {github_url}: {err} - {raw}");
                    return Err(err.into());
                }
            };
            // Don't count archived ones
            if data.archived {
                warn!("Ignoring stars for {github_url} because it's archived");
                bail!("{github_url} is archived");
            } else {
                Ok(Some(data.stargazers_count))
            }
        }
    }
}

async fn get_rust_percentage(github_url: &str) -> Option<f64> {
    warn!("Downloading GitHub language information for {}", github_url);
    let rewritten = GITHUB_REPO_REGEX
        .replace_all(
            github_url,
            "https://api.github.com/repos/$org/$repo/languages",
        )
        .to_string();
    let mut req = CLIENT.get(&rewritten);
    if let Ok(username) = env::var("USERNAME_FOR_GITHUB") {
        if let Ok(password) = env::var("TOKEN_FOR_GITHUB") {
            // needs a token with at least public_repo scope
            req = req.basic_auth(username, Some(password));
        }
    }

    let resp = req.send().await;
    match resp {
        Err(err) => {
            warn!("Error while getting {}: {}", github_url, err);
            None
        }
        Ok(resp) => {
            if resp.status().is_redirection() {
                warn!("Hit redirect for {github_url}");
                return None;
            }
            if is_github_api_rate_limit_resp(&resp) {
                let raw = resp.text().await.unwrap();
                panic!("API rate limit err for {github_url}: {raw}");
            }
            let raw = resp.text().await.unwrap();
            // Example of response:
            // {
            //     "Rust": 1000,
            //     "Python": 500,
            //     "Shell": 100
            // }
            let data = match serde_json::from_str::<GitHubLanguageInfo>(&raw) {
                Ok(val) => val,
                Err(_) => {
                    warn!(
                        "Failure getting rust percentage for {} {:?} {}",
                        github_url, raw, rewritten
                    );
                    return None;
                }
            };
            if data.is_empty() {
                warn!(
                    "{} has no language information, so ignoring Rust lines percentage",
                    github_url
                );
                return Some(0.0);
            }
            if !data.contains_key("Rust") {
                warn!(
                    "{} has no Rust code, so ignoring Rust lines percentage",
                    github_url
                );
                return Some(0.0);
            }
            let total_lines: f64 = data.values().sum::<usize>() as f64;
            let rust_lines: f64 = data.get("Rust").cloned().unwrap() as f64;

            // Checking for division by zero, but this should never happen
            if total_lines > 0.0 {
                Some(rust_lines.div(total_lines))
            } else {
                Some(0.0)
            }
        }
    }
}

#[derive(Deserialize, Debug)]
struct CrateInfo {
    downloads: u64,
}

#[derive(Deserialize, Debug)]
struct Crate {
    #[serde(rename = "crate")]
    info: CrateInfo,
}

async fn get_downloads(github_url: &str) -> Option<u64> {
    warn!("Downloading Crates downloads for {}", github_url);
    let rewritten = CRATE_REGEX
        .replace_all(github_url, "https://crates.io/api/v1/crates/$crate")
        .to_string();
    let req = CLIENT.get(&rewritten);

    let resp = req.send().await.and_then(|r| r.error_for_status());
    match resp {
        Err(err) => {
            warn!("Error while getting {}: {}", github_url, err);
            None
        }
        Ok(ok) => match ok.json::<Crate>().await {
            Ok(d) => Some(d.info.downloads),
            Err(err) => {
                warn!("Error getting crate data from {rewritten}: {err}");
                None
            }
        },
    }
}

fn get_url_core(url: String) -> BoxFuture<'static, (String, Result<(), CheckerError>)> {
    async move {
        if ASSUME_WORKS.contains(&url) {
            info!("We assume {} just works...", url);
            return (url, Ok(()));
        }
        if env::var("USERNAME_FOR_GITHUB").is_ok() && env::var("TOKEN_FOR_GITHUB").is_ok() && GITHUB_REPO_REGEX.is_match(&url) {
            let rewritten = GITHUB_REPO_REGEX.replace_all(&url, "https://api.github.com/repos/$org/$repo");
            info!("Replacing {} with {} to workaround rate limits on GitHub", url, rewritten);
            let (_new_url, res) = get_url_core(rewritten.to_string()).await;
            return (url, res);
        }
        let mut res: Result<(), CheckerError> = Err(CheckerError::NotTried);
        for _ in 0..5u8 {
            debug!("Running {}", url);
            let mut req = CLIENT
                .get(&url)
                .header(header::ACCEPT, "image/svg+xml, text/html, */*;q=0.8");

            if GITHUB_API_REGEX.is_match(&url) {
                if let Ok(username) = env::var("USERNAME_FOR_GITHUB") {
                    if let Ok(password) = env::var("TOKEN_FOR_GITHUB") {
                        // needs a token with at least public_repo scope
                        info!("Using basic auth for {}", url);
                        req = req.basic_auth(username, Some(password));
                    }
                }
            }

            let resp = req.send().await;
            match resp {
                Err(err) => {
                    res = Err(CheckerError::ReqwestError{error: err.to_string()});
                    if [403u16].contains(&err.status().unwrap_or_default().as_u16()) {
                        warn!("Error while getting {}: {}", url, err);
                        return (url, res);
                    } else {
                        warn!("Error while getting {}, retrying: {}", url, err);
                        continue;
                    }
                }
                Ok(ok) => {
                    let status = ok.status();
                    if !vec![StatusCode::OK, StatusCode::ACCEPTED].contains(&status) {
                        lazy_static! {
                            static ref ACTIONS_REGEX: Regex = Regex::new(r"https://github.com/(?P<org>[^/]+)/(?P<repo>[^/]+)/actions(?:\?workflow=.+)?").unwrap();
                            static ref YOUTUBE_VIDEO_REGEX: Regex = Regex::new(r"https://www.youtube.com/watch\?v=(?P<video_id>.+)").unwrap();
                            static ref YOUTUBE_PLAYLIST_REGEX: Regex = Regex::new(r"https://www.youtube.com/playlist\?list=(?P<playlist_id>.+)").unwrap();
                            static ref YOUTUBE_CONSENT_REGEX: Regex = Regex::new(r"https://consent.youtube.com/m\?continue=.+").unwrap();
                            static ref AZURE_BUILD_REGEX: Regex = Regex::new(r"https://dev.azure.com/[^/]+/[^/]+/_build").unwrap();
                        }
                        if status == StatusCode::NOT_FOUND && ACTIONS_REGEX.is_match(&url) {
                            let rewritten = ACTIONS_REGEX.replace_all(&url, "https://github.com/$org/$repo");
                            warn!("Got 404 with GitHub actions, so replacing {} with {}", url, rewritten);
                            let (_new_url, res) = get_url_core(rewritten.to_string()).await;
                            return (url, res);
                        }
                        if status == StatusCode::FOUND && YOUTUBE_VIDEO_REGEX.is_match(&url) {
                            // Based off of https://gist.github.com/tonY1883/a3b85925081688de569b779b4657439b
                            // Guesswork is that the img feed will cause less 302's than the main url
                            // See https://github.com/rust-unofficial/awesome-rust/issues/814 for original issue
                            let rewritten = YOUTUBE_VIDEO_REGEX.replace_all(&url, "http://img.youtube.com/vi/$video_id/mqdefault.jpg");
                            warn!("Got 302 with Youtube, so replacing {} with {}", url, rewritten);
                            let (_new_url, res) = get_url_core(rewritten.to_string()).await;
                            return (url, res);
                        };
                        if status == StatusCode::FOUND && YOUTUBE_PLAYLIST_REGEX.is_match(&url) {
                            let location = ok.headers().get("LOCATION").map(|h| h.to_str().unwrap()).unwrap_or_default();
                            if YOUTUBE_CONSENT_REGEX.is_match(location) {
                                warn!("Got Youtube consent link for {}, so assuming playlist is ok", url);
                                return (url, Ok(()));
                            }
                        };
                        if status == StatusCode::FOUND && AZURE_BUILD_REGEX.is_match(&url) {
                            // Azure build urls always redirect to a particular build id, so no stable url guarantees
                            let redirect = ok.headers().get(header::LOCATION).unwrap().to_str().unwrap();
                            let merged_url = Url::parse(&url).unwrap().join(redirect).unwrap();
                            info!("Got 302 from Azure devops, so replacing {} with {}", url, merged_url);
                            let (_new_url, res) = get_url_core(merged_url.into()).await;
                            return (url, res);
                        }

                        if status == StatusCode::TOO_MANY_REQUESTS {
                            // We get a lot of these, and we should not retry as they'll just fail again
                            warn!("Error while getting {}: {}", url, status);
                            return (url, Err(CheckerError::TooManyRequests));
                        }

                        if status.is_redirection() {
                            if status != StatusCode::TEMPORARY_REDIRECT && status != StatusCode::FOUND { // ignore temporary redirects
                                res = Err(CheckerError::HttpError {status: status.as_u16(), location: ok.headers().get(header::LOCATION).and_then(|h| h.to_str().ok()).map(|x| x.to_string())});
                                warn!("Redirect while getting {} - {}", url, status);
                                break;
                            }
                        } else {
                            res = Err(CheckerError::HttpError {status: status.as_u16(), location: None});
                            if [403u16].contains(&status.as_u16()) {
                                if ok.headers().get("cf-ray").is_some() {
                                    warn!("Cloudflare response, assuming {} is fine", url);
                                    return (url,Ok(()))
                                }
                                warn!("Error while getting {}: {}", url, status);
                                return (url, res);
                            } else {
                                warn!("Error while getting {}, retrying: {}", url, status);
                                continue;
                            }
                        }
                    }
                    lazy_static! {
                        static ref TRAVIS_IMG_REGEX: Regex = Regex::new(r"https://api.travis-ci.(?:com|org)/[^/]+/.+\.svg(\?.+)?").unwrap();
                        static ref GITHUB_ACTIONS_REGEX: Regex = Regex::new(r"https://github.com/[^/]+/[^/]+/workflows/[^/]+/badge.svg(\?.+)?").unwrap();
                    }
                    if let Some(matches) = TRAVIS_IMG_REGEX.captures(&url) {
                        // Previously we checked the Content-Disposition headers, but sometimes that is incorrect
                        // We're now looking for the explicit text "unknown" in the middle of the SVG
                        let content = ok.text().await.unwrap();
                        if content.contains("unknown") {
                            res = Err(CheckerError::TravisBuildUnknown);
                            break;
                        }
                        let query = matches.get(1).map(|x| x.as_str()).unwrap_or("");
                        if !query.starts_with('?') || !query.contains("branch=") {
                            res = Err(CheckerError::TravisBuildNoBranch);
                            break;
                        }
                    }
                    debug!("Finished {}", url);
                    res = Ok(());
                    break;
                }
            }
        }
        (url, res)
    }.boxed()
}

#[derive(Debug, Serialize, Deserialize)]
enum Working {
    Yes,
    No(CheckerError),
}

#[derive(Debug, Serialize, Deserialize)]
struct Link {
    last_working: Option<DateTime<Local>>,
    updated_at: DateTime<Local>,
    working: Working,
}

type Results = BTreeMap<String, Link>;

#[derive(Debug, Serialize, Deserialize)]
struct GithubStars {
    stars: u32,
    updated_at: DateTime<Local>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GithubRustPercentage {
    percent: f64,
    updated_at: DateTime<Local>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PopularityData {
    pub github_stars: BTreeMap<String, GithubStars>,
    pub github_rust_percentage: BTreeMap<String, GithubRustPercentage>,
    pub cargo_downloads: BTreeMap<String, u32>,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();
    let markdown_input = fs::read_to_string("README.md").expect("Can't read README.md");
    let parser = Parser::new(&markdown_input);

    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut results: Results = fs::read_to_string("results/results.yaml")
        .map_err(|e| format_err!("{}", e))
        .and_then(|x| serde_yaml::from_str(&x).map_err(|e| format_err!("{}", e)))
        .unwrap_or_default();

    let mut popularity_data: PopularityData = fs::read_to_string("results/popularity.yaml")
        .map_err(|e| format_err!("{}", e))
        .and_then(|x| serde_yaml::from_str(&x).map_err(|e| format_err!("{}", e)))
        .unwrap_or(PopularityData {
            github_stars: BTreeMap::new(),
            github_rust_percentage: BTreeMap::new(),
            cargo_downloads: BTreeMap::new(),
        });

    let mut url_checks = vec![];

    let mut do_check = |url: String| {
        if !url.starts_with("http") {
            return;
        }
        if used.contains(&url) {
            return;
        }
        used.insert(url.clone());
        if let Some(link) = results.get(&url) {
            if let Working::Yes = link.working {
                let since = Local::now() - link.updated_at;
                if since < *MIN_BETWEEN_CHECKS {
                    return;
                }
            }
        }
        let check = get_url(url).boxed();
        url_checks.push(check);
    };

    let mut to_check: Vec<String> = vec![];

    #[derive(Debug)]
    struct ListInfo {
        data: Vec<String>,
    }

    let mut list_items: Vec<ListInfo> = Vec::new();
    let mut in_list_item = false;
    let mut list_item: String = String::new();

    let mut link_count: u8 = 0;
    let mut github_stars: Option<u32> = None;
    let mut github_rust_percentage: Option<f64> = None;
    let mut cargo_downloads: Option<u32> = None;

    let mut required_stars: u32 = MINIMUM_GITHUB_STARS;
    let mut required_rust_percentage: f64 = MINIMUM_RUST_PERCENTAGE;
    let mut last_level: u32 = 0;
    let mut in_heading = false;
    let mut star_override_level: Option<u32> = None;
    let mut rust_percentage_override_level: Option<u32> = None;
    let now = Local::now();

    let mut has_errors = false;

    for (event, _range) in parser.into_offset_iter() {
        debug!("Event {:?}", event);
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Link(_link_type, url, _title) | Tag::Image(_link_type, url, _title) => {
                        if !url.starts_with('#') {
                            let new_url = url.to_string();
                            link_count += 1;
                            // Check if all metrics should be overridden
                            if POPULARITY_OVERRIDES.contains(&new_url) {
                                github_stars = Some(MINIMUM_GITHUB_STARS);
                                github_rust_percentage = Some(MINIMUM_RUST_PERCENTAGE);
                            } else if GITHUB_REPO_REGEX.is_match(&url) {
                                let github_url = GITHUB_REPO_REGEX
                                    .replace_all(&url, "https://github.com/$org/$repo")
                                    .to_string();
                                if github_stars.is_none() {
                                    let existing = popularity_data.github_stars.get(&github_url);
                                    if let Some(stars) = existing
                                        && ((now - stars.updated_at) < *MIN_BETWEEN_CHECKS)
                                    {
                                        // Use existing star data, but re-retrieve url to check aliveness
                                        // Some will have overrides, so don't check the regex yet
                                        github_stars = Some(stars.stars)
                                    } else {
                                        github_stars = match get_stars(&github_url).await {
                                            Ok(s) => {
                                                if let Some(raw_stars) = s {
                                                    popularity_data.github_stars.insert(
                                                        github_url.clone(),
                                                        GithubStars {
                                                            stars: raw_stars,
                                                            updated_at: now,
                                                        },
                                                    );
                                                    if raw_stars >= required_stars {
                                                        fs::write(
                                                            "results/popularity.yaml",
                                                            serde_yaml::to_string(
                                                                &popularity_data,
                                                            )?,
                                                        )?;
                                                    }
                                                }
                                                s
                                            }
                                            Err(e) => {
                                                error!("Error: {e}");
                                                if let Some(stars) = existing
                                                    && (now - stars.updated_at)
                                                        < *MAX_ALLOWED_FAILED
                                                {
                                                    Some(stars.stars)
                                                } else {
                                                    return Err(e);
                                                }
                                            }
                                        };
                                    }
                                }
                                if RUST_PERCENTAGE_OVERRIDE.contains(&new_url) {
                                    // if github rust percentage is not none, maybe max(github_rust_percentage, MINIMUM_RUST_PERCENTAGE)
                                    github_rust_percentage = Some(MINIMUM_RUST_PERCENTAGE);
                                } else if github_rust_percentage.is_none() {
                                    let existing_github_rust_percentage =
                                        popularity_data.github_rust_percentage.get(&github_url);
                                    if let Some(rust_percentage) = existing_github_rust_percentage
                                        && ((now - rust_percentage.updated_at)
                                            < *MIN_BETWEEN_CHECKS)
                                    {
                                        github_rust_percentage = Some(rust_percentage.percent);
                                    } else {
                                        let rust_percentage =
                                            get_rust_percentage(&github_url).await;
                                        if let Some(raw_rust_percentage) = rust_percentage {
                                            github_rust_percentage = Some(raw_rust_percentage);
                                            popularity_data.github_rust_percentage.insert(
                                                github_url.to_string(),
                                                GithubRustPercentage {
                                                    percent: raw_rust_percentage,
                                                    updated_at: now,
                                                },
                                            );
                                            if raw_rust_percentage >= required_rust_percentage {
                                                fs::write(
                                                    "results/popularity.yaml",
                                                    serde_yaml::to_string(&popularity_data)?,
                                                )?;
                                            }
                                        } else if let Some(rust_percentage) =
                                            existing_github_rust_percentage
                                            && (now - rust_percentage.updated_at)
                                                < *MAX_ALLOWED_FAILED
                                        {
                                            github_rust_percentage = Some(rust_percentage.percent);
                                        }
                                    }
                                }
                                continue;
                            } else if CRATE_REGEX.is_match(&url) {
                                let existing = popularity_data.cargo_downloads.get(&new_url);
                                if let Some(downloads) = existing {
                                    cargo_downloads = Some(*downloads);
                                } else {
                                    let raw_downloads = get_downloads(&url).await;
                                    if let Some(positive_downloads) = raw_downloads {
                                        cargo_downloads = Some(
                                            positive_downloads.clamp(0, u32::MAX as u64) as u32,
                                        );
                                        popularity_data
                                            .cargo_downloads
                                            .insert(new_url, cargo_downloads.unwrap());
                                        if cargo_downloads.unwrap_or(0) >= MINIMUM_CARGO_DOWNLOADS {
                                            fs::write(
                                                "results/popularity.yaml",
                                                serde_yaml::to_string(&popularity_data)?,
                                            )?;
                                        }
                                    }
                                    link_count += 1;
                                    continue;
                                }
                            }

                            to_check.push(url.to_string());
                            link_count += 1;
                        }
                    }
                    Tag::List(_) => {
                        if in_list_item && !list_item.is_empty() {
                            list_items.last_mut().unwrap().data.push(list_item.clone());
                            in_list_item = false;
                        }
                        list_items.push(ListInfo { data: Vec::new() });
                    }
                    Tag::Item => {
                        if in_list_item && !list_item.is_empty() {
                            list_items.last_mut().unwrap().data.push(list_item.clone());
                        }
                        in_list_item = true;
                        list_item = String::new();
                        link_count = 0;
                        github_stars = None;
                        github_rust_percentage = None;
                        cargo_downloads = None;
                    }
                    Tag::Heading(level) => {
                        last_level = level;
                        in_heading = true;
                        if let Some(override_level) = star_override_level {
                            if level == override_level {
                                star_override_level = None;
                                required_stars = MINIMUM_GITHUB_STARS;
                            }
                        }
                        if let Some(override_level) = rust_percentage_override_level {
                            if level == override_level {
                                rust_percentage_override_level = None;
                                required_rust_percentage = MINIMUM_RUST_PERCENTAGE;
                            }
                        }
                    }
                    Tag::Paragraph => {}
                    // Inline formatting is part of the item text, so it must not stop the capture.
                    // Anything else (code blocks, block quotes, tables...) ends the item for us.
                    Tag::Emphasis | Tag::Strong | Tag::Strikethrough => {}
                    _ => {
                        if in_list_item {
                            in_list_item = false;
                        }
                    }
                }
            }
            Event::Text(text) => {
                // Overrides are per-section, so only the heading text can set them. Body text that
                // happens to contain the same word must not.
                if in_heading {
                    let possible_stars_override = override_stars(last_level, &text);
                    if let Some(override_value) = possible_stars_override {
                        star_override_level = Some(last_level);
                        required_stars = override_value;
                    }

                    let possible_rust_percentage_override =
                        override_rust_percentage(last_level, &text);
                    if let Some(override_value) = possible_rust_percentage_override {
                        rust_percentage_override_level = Some(last_level);
                        required_rust_percentage = override_value;
                    }
                }

                if in_list_item {
                    list_item.push_str(&text);
                }
            }
            Event::Code(code) => {
                if in_list_item {
                    list_item.push_str(&code);
                }
            }
            Event::End(tag) => {
                match tag {
                    Tag::Heading(_) => {
                        in_heading = false;
                    }
                    Tag::Item => {
                        if !list_item.is_empty() {
                            if link_count > 0
                                && (github_stars.unwrap_or(0) < required_stars
                                    || github_rust_percentage.unwrap_or(0.0)
                                        < required_rust_percentage)
                                && cargo_downloads.unwrap_or(0) < MINIMUM_CARGO_DOWNLOADS
                            {
                                if github_stars.is_none() || github_rust_percentage.is_none() {
                                    warn!("No valid github link for {list_item}");
                                }
                                if cargo_downloads.is_none() {
                                    warn!("No valid crates link for {list_item}");
                                }
                                has_errors = true;
                                eprintln!(
                                    "Not high enough metrics ({:?} stars < {}, {:?} Rust percentage < {} and {:?} cargo downloads < {}): {}",
                                    github_stars,
                                    required_stars,
                                    github_rust_percentage.map(|f| f * 100.0),
                                    required_rust_percentage * 100.0,
                                    cargo_downloads,
                                    MINIMUM_CARGO_DOWNLOADS,
                                    list_item
                                );
                            }
                            if link_count > 0 && !ITEM_REGEX.is_match(&list_item) {
                                if list_item.contains("—") {
                                    warn!(
                                        "\"{list_item}\" uses a '—' hyphen, not the '-' hyphen and we enforce the use of the latter one"
                                    );
                                }
                                has_errors = true;
                                eprintln!(
                                    "Item does not match the template: \"{list_item}\". See https://github.com/rust-unofficial/awesome-rust/blob/main/CONTRIBUTING.md#tldr"
                                );
                            }
                            list_items.last_mut().unwrap().data.push(list_item.clone());
                            list_item = String::new();
                        }
                        in_list_item = false
                    }
                    Tag::List(_) => {
                        let list_info = list_items.pop().unwrap();
                        if list_info.data.iter().any(|s| *s == "License")
                            && list_info.data.iter().any(|s| *s == "Resources")
                        {
                            // Ignore wrong ordering in top-level list
                            continue;
                        }
                        let mut sorted_recent_list = list_info.data.to_vec();
                        sorted_recent_list.sort_by_key(|a| a.to_lowercase());
                        let joined_recent = list_info.data.join("\n");
                        let joined_sorted = sorted_recent_list.join("\n");
                        let patch = create_patch(&joined_recent, &joined_sorted);
                        if !patch.hunks().is_empty() {
                            println!("{}", patch);
                            has_errors = true;
                            eprintln!("Sorting error");
                        }
                    }
                    _ => {}
                }
            }
            Event::Html(content) => {
                // Allow ToC markers, nothing else
                if !content.contains("<!-- BEGIN mktoc ") && !content.contains("<!-- END mktoc -->")
                {
                    has_errors = true;
                    eprintln!("Contains HTML content, not markdown: '{}'", content);
                }
            }
            _ => {}
        }
    }
    if has_errors {
        return Err(format_err!("Problems, see above"));
    }
    fs::write(
        "results/popularity.yaml",
        serde_yaml::to_string(&popularity_data)?,
    )?;

    to_check.sort_by(|a, b| {
        let get_time = |k| results.get(k).map(|link| link.last_working);
        let res_a = get_time(a);
        let res_b = get_time(b);
        match (res_a, res_b) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => a.cmp(b),
        }
    });

    for url in to_check {
        do_check(url)
    }

    let results_keys = results.keys().cloned().collect::<BTreeSet<String>>();
    let old_links = results_keys.difference(&used);
    for link in old_links {
        results.remove(link).unwrap();
    }
    fs::write("results/results.yaml", serde_yaml::to_string(&results)?)?;

    let mut not_written = 0;
    let mut last_written = Local::now();
    while !url_checks.is_empty() {
        debug!("Waiting for {}", url_checks.len());
        let ((url, res), _index, remaining) = select_all(url_checks).await;
        url_checks = remaining;
        match res {
            Ok(_) => {
                print!("\u{2714} ");
                if let Some(link) = results.get_mut(&url) {
                    link.updated_at = Local::now();
                    link.last_working = Some(Local::now());
                    link.working = Working::Yes;
                } else {
                    results.insert(
                        url.clone(),
                        Link {
                            updated_at: Local::now(),
                            last_working: Some(Local::now()),
                            working: Working::Yes,
                        },
                    );
                }
            }
            Err(err) => {
                print!("\u{2718} ");
                if let Some(link) = results.get_mut(&url) {
                    link.updated_at = Local::now();
                    link.working = Working::No(err);
                } else {
                    results.insert(
                        url.clone(),
                        Link {
                            updated_at: Local::now(),
                            working: Working::No(err),
                            last_working: None,
                        },
                    );
                }
            }
        }
        std::io::stdout().flush().unwrap();

        not_written += 1;
        let duration = Local::now() - last_written;
        if duration > Duration::seconds(5) || not_written > 20 {
            fs::write("results/results.yaml", serde_yaml::to_string(&results)?)?;
            not_written = 0;
            last_written = Local::now();
        }
    }
    fs::write("results/results.yaml", serde_yaml::to_string(&results)?)?;
    println!();
    let mut failed: u32 = 0;

    for (url, link) in results.iter() {
        if let Working::No(ref err) = link.working {
            match err {
                CheckerError::HttpError { status, .. } if *status == 301 || *status == 404 => {
                    println!("{} {:?}", url, link);
                    failed += 1;
                    continue;
                }
                CheckerError::TooManyRequests => {
                    // too many tries
                    if link.last_working.is_some() {
                        info!(
                            "Ignoring 429 failure on {} as we've seen success before",
                            url
                        );
                        continue;
                    }
                }
                _ => {}
            };
            if let Some(last_working) = link.last_working {
                let since = Local::now() - last_working;
                if since > *MAX_ALLOWED_FAILED {
                    println!("{} {:?}", url, link);
                    failed += 1;
                } else {
                    println!(
                        "Failure occurred but only {}, so we're not worrying yet: {}",
                        chrono_humanize::HumanTime::from(-since),
                        formatter(err, url)
                    );
                }
            } else {
                println!("{} {:?}", url, link);
                failed += 1;
                continue;
            }
        }
    }
    if failed == 0 {
        println!("No errors!");
        Ok(())
    } else {
        Err(format_err!("{} urls with errors", failed))
    }
}
