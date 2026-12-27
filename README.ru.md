# Awesome Rust [![lint badge](https://github.com/rust-unofficial/awesome-rust/actions/workflows/lint.yml/badge.svg)](https://github.com/rust-unofficial/awesome-rust/actions/workflows/lint.yml) [![build badge](https://github.com/rust-unofficial/awesome-rust/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/rust-unofficial/awesome-rust/actions/workflows/rust.yml) [![Track Awesome List](https://www.trackawesomelist.com/badge.svg)](https://www.trackawesomelist.com/rust-unofficial/awesome-rust/)

Кураторский список кода и ресурсов на Rust.

Это перевод [английской версии README](README.md) от 27 декабря 2026 года.

Если вы хотите внести вклад, прочитайте [этот документ](CONTRIBUTING.md).

<!-- BEGIN mktoc {"min_depth": 2} -->

- [Приложения](#приложения)
  - [Аудио и музыка](#аудио-и-музыка)
  - [Блокчейн](#блокчейн)
  - [Базы данных](#базы-данных)
  - [Встроенные системы](#встроенные-системы)
  - [Эмуляторы](#эмуляторы)
  - [Файловые менеджеры](#файловые-менеджеры)
  - [Финансы](#финансы)
  - [Игры](#игры)
  - [Графика](#графика)
  - [Обработка изображений](#обработка-изображений)
  - [Промышленная автоматизация](#промышленная-автоматизация)
  - [Очереди сообщений](#очереди-сообщений)
  - [MLOps](#mlops)
  - [Наблюдаемость](#наблюдаемость)
  - [Операционные системы](#операционные-системы)
  - [Менеджеры пакетов](#менеджеры-пакетов)
  - [Платежи](#платежи)
  - [Продуктивность](#продуктивность)
  - [Маршрутизирующие протоколы](#маршрутизирующие-протоколы)
  - [Средства безопасности](#средства-безопасности)
  - [Социальные сети](#социальные-сети)
  - [Системные инструменты](#системные-инструменты)
  - [Планирование задач](#планирование-задач)
  - [Текстовые редакторы](#текстовые-редакторы)
  - [Обработка текста](#обработка-текста)
  - [Утилиты](#утилиты)
  - [Видео](#видео)
  - [Виртуализация](#виртуализация)
  - [Веб](#веб)
  - [Веб-серверы](#веб-серверы)
  - [Автоматизация рабочих процессов](#автоматизация-рабочих-процессов)
- [Инструменты разработки](#инструменты-разработки)
  - [Система сборки](#система-сборки)
  - [Отладка](#отладка)
  - [Развёртывание](#развёртывание)
  - [Встроенное ПО](#встроенное-по)
  - [FFI](#ffi)
  - [Форматировщики](#форматировщики)
  - [IDE](#ide)
  - [Профилирование](#профилирование)
  - [Сервисы](#сервисы)
  - [Статический анализ](#статический-анализ)
  - [Тестирование](#тестирование)
  - [Транспиляция](#транспиляция)
  - [Туннели](#туннели)
- [Библиотеки](#библиотеки)
  - [Искусственный интеллект](#искусственный-интеллект)
    - [Генетические алгоритмы](#генетические-алгоритмы)
    - [Google Gemini](#google-gemini)
    - [Машинное обучение](#машинное-обучение)
    - [OpenAI](#openai)
    - [Инструменты](#инструменты)
  - [Астрономия](#астрономия)
  - [Асинхронность](#асинхронность)
  - [Аудио и музыка](#аудио-и-музыка-1)
  - [Аутентификация](#аутентификация)
  - [Автомобили](#автомобили)
  - [Биоинформатика](#биоинформатика)
  - [Кэширование](#кэширование)
  - [Облако](#облако)
  - [Командная строка](#командная-строка)
  - [Сжатие](#сжатие)
  - [Вычисления](#вычисления)
  - [Конкурентность](#конкурентность)
  - [Конфигурация](#конфигурация)
  - [Криптография](#криптография)
  - [Обработка данных](#обработка-данных)
  - [Потоковая обработка данных](#потоковая-обработка-данных)
  - [Структуры данных](#структуры-данных)
  - [Визуализация данных](#визуализация-данных)
  - [Базы данных](#базы-данных-1)
  - [Дата и время](#дата-и-время)
  - [Распределённые системы](#распределённые-системы)
  - [Доменно-ориентированное проектирование](#доменно-ориентированное-проектирование)
  - [eBPF](#ebpf)
  - [Электронная почта](#электронная-почта)
  - [Кодирование](#кодирование)
  - [Файловая система](#файловая-система)
  - [Финансы](#финансы-1)
  - [Функциональное программирование](#функциональное-программирование)
  - [Разработка игр](#разработка-игр)
  - [Геопространственные данные](#геопространственные-данные)
  - [Графовые алгоритмы](#графовые-алгоритмы)
  - [Графика](#графика-1)
  - [GUI](#gui)
  - [Умный дом](#умный-дом)
  - [Обработка изображений](#обработка-изображений-1)
  - [Спецификация языка](#спецификация-языка)
  - [Лицензирование](#лицензирование)
  - [Логирование](#логирование)
  - [Макросы](#макросы)
  - [Языки разметки](#языки-разметки)
  - [Управление памятью](#управление-памятью)
  - [Мобильные](#мобильные)
  - [Сетевое программирование](#сетевое-программирование)
  - [Парсинг](#парсинг)
  - [Периферийные устройства](#периферийные-устройства)
  - [Платформозависимое](#платформозависимое)
  - [Реверс-инжиниринг](#реверс-инжиниринг)
  - [Скриптовые языки](#скриптовые-языки)
  - [Моделирование](#моделирование)
  - [Социальные сети](#социальные-сети-1)
  - [Система](#система)
  - [Планирование задач](#планирование-задач-1)
  - [Шаблонизаторы](#шаблонизаторы)
  - [Обработка текста](#обработка-текста-1)
  - [Поиск по тексту](#поиск-по-тексту)
  - [Unsafe](#unsafe)
  - [Видео](#видео-1)
  - [Виртуализация](#виртуализация-1)
  - [Веб-программирование](#веб-программирование)
- [Реестры](#реестры)
- [Ресурсы](#ресурсы)
- [Лицензия](#лицензия)
<!-- END mktoc -->

## Приложения

* [ad-si/Woxi](https://github.com/ad-si/Woxi) [[woxi](https://crates.io/crates/woxi)] - Интерпретатор Wolfram Language на Rust.
* [adramelech/MyXterm](https://github.com/adramelech/MyXterm) - Кроссплатформенная рабочая станция для SSH, SFTP, RDP, telnet и последовательных подключений с деревом сохранённых сеансов, в стиле MobaXterm, построена на GPUI [![CI](https://github.com/adramelech/MyXterm/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/adramelech/MyXterm/actions/workflows/ci.yml)
* [alacritty](https://github.com/alacritty/alacritty) - Кроссплатформенный эмулятор терминала с поддержкой GPU
* [alecvs3/MossDL](https://github.com/alecvs3/MossDL) - Кроссплатформенный менеджер загрузок на Tauri с многопоточным ядром передачи на Rust, маршрутизацией WireGuard/прокси для каждой загрузки в пространстве пользователя и обзором файловых хостингов [![CI](https://github.com/alecvs3/MossDL/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alecvs3/MossDL/actions/workflows/ci.yml)
* [alexandrosnt/Reach](https://github.com/alexandrosnt/Reach) - Кроссплатформенный SSH-клиент для десктопа и Android с SFTP, пробросом портов, RDP, VNC и инструментами для работы с базами данных, построен на Tauri [![Build check](https://github.com/alexandrosnt/Reach/actions/workflows/build-check.yml/badge.svg?branch=main)](https://github.com/alexandrosnt/Reach/actions/workflows/build-check.yml)
* [alexsergivan/kwant](https://github.com/alexsergivan/kwant) - Самостоятельно размещаемая команда AI-ботов в одном бинарнике, с пространствами, передачей задач, согласованиями и рутинами [![CI](https://github.com/alexsergivan/kwant/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alexsergivan/kwant/actions/workflows/ci.yml)
* [alookai/alook](https://github.com/alookai/alook) - Открытый чат-воркспейс для команд и сообществ — как для людей, так и для локальных AI-агентов программирования (Claude Code, Codex, OpenCode, Cursor), с кроссплатформенным десктопным приложением на Tauri [![CI](https://github.com/alookai/alook/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alookai/alook/actions/workflows/ci.yml)
* [Andromeda](https://github.com/tryandromeda/andromeda) - Рантайм JavaScript и TypeScript, полностью написанный на Rust 🦀 и работающий на движке The Nova Engine.
* [Arti](https://gitlab.torproject.org/tpo/core/arti) - Реализация Tor. (Пока что это не очень полный клиент. Но следите за обновлениями!) [![Crates.io](https://img.shields.io/crates/v/arti.svg)](https://crates.io/crates/arti)
* [arwidcool/BetterSPICE](https://github.com/arwidcool/BetterSPICE) - Бесплатный симулятор схем, который работает во время рисования, с проверкой SPICE-анализов по данным ngspice. Движок на Rust, который также компилируется в WebAssembly; десктопное приложение построено на Tauri.
* [asm-cli-rust](https://github.com/cch123/asm-cli-rust) - Интерактивная оболочка для ассемблера.
* [Aster-Privacy/Aster-Mail](https://github.com/Aster-Privacy/Aster-Mail) - Приватная электронная почта со сквозным шифрованием, постквантовой защитой, PGP, алиасами и собственными доменами. Десктопное приложение на Tauri.
* [clash-verge-rev/clash-verge-rev](https://github.com/clash-verge-rev/clash-verge-rev) - Кроссплатформенный современный GUI для Clash на tauri и Rust, с поддержкой Windows, macOS и Linux.
* [cloudflare/boringtun](https://github.com/cloudflare/boringtun) - Реализация WireGuard VPN в пространстве пользователя [![build badge](https://img.shields.io/crates/v/boringtun.svg)](https://crates.io/crates/boringtun)
* [daedlock/hyperbox](https://github.com/daedlock/hyperbox) - Почтовый и календарный клиент для Gmail, Outlook, iCloud и любых аккаунтов IMAP, с офлайн-поиском и отрисовкой HTML-писем на GPU без веб-просмотра, построен на Qt/QML
* [datavzrd/datavzrd](https://github.com/datavzrd/datavzrd) [[datavzrd](https://crates.io/crates/datavzrd)] - Создание интерактивных HTML-отчётов из таблиц CSV, TSV, JSON или Parquet с простой конфигурацией в YAML [![build badge](https://github.com/datavzrd/datavzrd/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/datavzrd/datavzrd/actions/workflows/rust.yml)
* [DBX](https://github.com/t8y2/dbx) - Лёгкий инструмент управления базами данных с открытым кодом на Tauri, с поддержкой MySQL, PostgreSQL, SQLite, Redis, MongoDB, DuckDB и других. [![CI](https://github.com/t8y2/dbx/actions/workflows/ci.yml/badge.svg)](https://github.com/t8y2/dbx/actions/workflows/ci.yml)
* [defguard](https://github.com/defguard/defguard) - Корпоративный open source SSO и WireGuard VPN с настоящей двухфакторной/многофакторной аутентификацией (2FA/MFA)
* [denoland/deno](https://github.com/denoland/deno) - Безопасный рантайм JavaScript и TypeScript на V8 и Tokio [![Build Status](https://github.com/denoland/deno/actions/workflows/ci.yml/badge.svg)](https://github.com/denoland/deno/actions)
* [doprz/dipc](https://github.com/doprz/dipc) - Преобразуйте любимые изображения и обои с помощью любимых палитр и цветовых тем [![crates.io](https://img.shields.io/crates/v/dipc)](https://crates.io/crates/dipc)
* [EasyTier](https://github.com/EasyTier/EasyTier) - Простая, многофункциональная децентрализованная mesh-VPN с поддержкой WireGuard. [![crates.io](https://img.shields.io/crates/v/easytier)](https://crates.io/crates/easytier) [![GitHub actions](https://github.com/EasyTier/EasyTier/actions/workflows/core.yml/badge.svg)](https://github.com/EasyTier/EasyTier/actions/)[![GitHub actions](https://github.com/EasyTier/EasyTier/actions/workflows/gui.yml/badge.svg)](https://github.com/EasyTier/EasyTier/actions/)
* [Edit](https://github.com/microsoft/edit) - Простой редактор для простых задач. [![CI](https://github.com/microsoft/edit/actions/workflows/ci.yml/badge.svg)](https://github.com/microsoft/edit/actions/workflows/ci.yml)
* [enapt/SwarmLLM](https://github.com/enapt/SwarmLLM) - Запуск открытых LLM на собственном компьютере: чат-приложение, API, совместимый с OpenAI и Anthropic, и MCP-сервер; компьютеры объединяются peer-to-peer (libp2p) для запуска моделей, слишком больших для одной машины [![CI](https://github.com/enapt/SwarmLLM/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/enapt/SwarmLLM/actions/workflows/ci.yml)
* [fballiano/drivecraft](https://github.com/fballiano/drivecraft) - Десктопный клиент синхронизации для OneDrive, Dropbox, Google Drive, iCloud Drive, MEGA, Nextcloud, S3, SFTP и других, построенный на rclone и egui, с выборочной синхронизацией и файлами по требованию в macOS, Windows и Linux
* [fcsonline/drill](https://github.com/fcsonline/drill) - Приложение для нагрузочного тестирования HTTP, вдохновлённое синтаксисом Ansible
* [fend](https://github.com/printfn/fend) - Калькулятор с произвольной точностью и учётом единиц измерения [![build](https://github.com/printfn/fend/workflows/build/badge.svg)](https://github.com/printfn/fend/actions/workflows/actions.yml)
* [flectar/mail](https://github.com/flectar/mail) - Flectar Mail — лёгкий нативный почтовый, календарный и контактный клиент для десктопа и мобильных устройств, построенный на Slint. Он отрисовывает письма на Rust с помощью Blitz вместо WebView и в простое занимает около 20 МБ приватной памяти.
* [Fractalide](https://github.com/fractalide/fractalide) - Простые микросервисы
* [frank-vpl/Veloce-Desktop](https://github.com/frank-vpl/Veloce-Desktop) - Кроссплатформенный VPN-клиент на Tauri и Rust для Windows, macOS и Linux, с поддержкой sing-box/Xray, WireGuard/AmneziaWG, WARP, Psiphon и Tor.
* [ftooling/fcode](https://github.com/ftooling/fcode) - Нативная среда для coding-агентов на Rust с одним демоном на SQLite WAL, обслуживающим CLI, TUI на Ratatui, десктопное приложение на Tauri v2, клиенты MCP/ACP и песочницу оболочки на уровне ОС (Landlock, Seatbelt, AppContainer). [![CI](https://github.com/ftooling/fcode/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ftooling/fcode/actions/workflows/ci.yml)
* [geek-fun/dockit](https://github.com/geek-fun/dockit) - Кроссплатформенный десктопный клиент на Tauri для Elasticsearch, OpenSearch, DynamoDB, MongoDB и EasySearch с редакторами Monaco, визуальными инструментами запросов и необязательным AI-агентом-ассистентом. [![CI](https://github.com/geek-fun/dockit/actions/workflows/node.yml/badge.svg?branch=master)](https://github.com/geek-fun/dockit/actions/workflows/node.yml)
* [giga-grabber](https://github.com/chanderlud/giga-grabber) - Очень быстрый и относительно стабильный загрузчик Mega [![build](https://github.com/chanderlud/giga-grabber/actions/workflows/release.yml/badge.svg)](https://github.com/chanderlud/giga-grabber/actions/workflows/release.yml)
* [glzr-io/glazewm](https://github.com/glzr-io/glazewm) - Тайловый оконный менеджер для Windows в духе i3wm, с конфигурацией в YAML, поддержкой нескольких мониторов и командами с клавиатуры
* [google/mdbook-i18n-helpers](https://github.com/google/mdbook-i18n-helpers) [[mdbook-i18n-helpers](https://crates.io/crates/mdbook-i18n-helpers)] - Расширения интернационализации и отрисовки для mdbook.
* [Graphicle-AI/graphicle](https://github.com/Graphicle-AI/graphicle) - Порт Graphify на Rust с добавлением памяти о проекте: граф кода, документация, решения и прошлые сеансы агентов для coding-агентов (Claude Code, Codex, Cursor, любой клиент MCP) в одном локальном бинарнике с единственным файлом SQLite [![CI](https://github.com/Graphicle-AI/graphicle/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Graphicle-AI/graphicle/actions/workflows/ci.yml)
* [habitat](https://github.com/habitat-sh/habitat) - Инструмент от Chef для сборки, развёртывания и управления приложениями.
* [HaseebKhalid1507/SynapsCLI](https://github.com/HaseebKhalid1507/SynapsCLI) [[synaps](https://crates.io/crates/synaps)] - Рантайм для AI-агентов прямо в терминале, с TUI на ratatui, параллельными субагентами, MCP-серверами и плагинами на любом языке [![CI](https://github.com/HaseebKhalid1507/SynapsCLI/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/HaseebKhalid1507/SynapsCLI/actions/workflows/ci.yml)
* [Herd](https://github.com/imjacobclark/Herd) - Экспериментальное приложение для нагрузочного тестирования HTTP
* [hickory-dns](https://crates.io/crates/hickory-dns) - DNS-сервер [![Build Status](https://github.com/hickory-dns/hickory-dns/actions/workflows/test.yml/badge.svg)](https://github.com/hickory-dns/hickory-dns/actions?query=workflow%3Atest)
* [innernet](https://github.com/tonarino/innernet) - Наложенная или частная mesh-сеть, использующая Wireguard под капотом
* [jedisct1/flowgger](https://github.com/awslabs/flowgger) - Быстрый, простой и лёгкий сборщик данных
* [jhd3197/Faro](https://github.com/jhd3197/Faro) - Десктопный файловый менеджер и SSH-терминал для SFTP, FTP, S3, WebDAV и облачных дисков, с синхронизацией папок и MCP-сервером, который позволяет локальному AI-агенту использовать открытый сеанс. Построен на Tauri. [![CI](https://github.com/jhd3197/Faro/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/jhd3197/Faro/actions/workflows/ci.yml)
* [kalker](https://github.com/PaddiM8/kalker) - Научный калькулятор с поддержкой математического синтаксиса, пользовательских переменных и функций, дифференцирования, интегрирования и комплексных чисел. Кроссплатформенность + поддержка WASM [![Build Status](https://github.com/PaddiM8/kalker/workflows/Release/badge.svg)](https://github.com/PaddiM8/kalker/actions)
* [kftray](https://github.com/hcavarsan/kftray) - Кроссплатформенное приложение для системного трея, управляющее несколькими конфигурациями kubectl port-forward и позволяющее ими делиться. [![Build Status](https://github.com/hcavarsan/kftray/workflows/Release/badge.svg)](https://github.com/hcavarsan/kftray/actions)
* [koharu-rs/koharu](https://github.com/koharu-rs/koharu) - Переводчик манги на основе ML с автоматическим определением облачек реплик, OCR, инпейнтингом и переводом на LLM, построенный на Candle и Tauri
* [linkerd/linkerd2-proxy](https://github.com/linkerd/linkerd2-proxy) - Сверхлёгкая service mesh для Kubernetes.
* [localixai/localix-cli](https://github.com/localixai/localix-cli) - Терминальный coding-агент и рантайм агентов для CI и скриптов, работающий на любой облачной или локальной модели; один бинарник, команда `llx` [![CI](https://github.com/localixai/localix-cli/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/localixai/localix-cli/actions/workflows/ci.yml)
* [lthoangg/openagentd](https://github.com/lthoangg/openagentd) - Локальный coding-агент в виде десктопного приложения (Tauri) и CLI с нативным бэкендом на Rust; показывает каждый вызов инструмента, diff и команду оболочки, работает с вашими ключами моделей или локальными моделями [![CI](https://github.com/lthoangg/openagentd/actions/workflows/appv3.yml/badge.svg?branch=main)](https://github.com/lthoangg/openagentd/actions/workflows/appv3.yml)
* [LWE](https://github.com/YangYuS8/lwe) - Десктопное приложение для Linux просмотра, управления и применения контента Wallpaper Engine, построенное на Rust и Tauri.
* [lzanini/mdbook-katex](https://github.com/lzanini/mdbook-katex) [[mdbook-katex](https://crates.io/crates/mdbook-katex)] - Препроцессор для [mdBook](https://github.com/rust-lang/mdBook), использующий KaTeX для отрисовки математических выражений LaTeX.
* [MasihMoafi/Elpis](https://github.com/MasihMoafi/Elpis) - Терминальный и десктопный coding-агент для Linux на базе Codex. Его Context Ledger позволяет включать или исключать отдельные файлы и воспоминания и видеть их стоимость в токенах. [![Elpis desktop](https://github.com/MasihMoafi/Elpis/actions/workflows/elpis-desktop.yml/badge.svg?branch=main)](https://github.com/MasihMoafi/Elpis/actions/workflows/elpis-desktop.yml)
* [mdBook](https://github.com/rust-lang/mdBook) - Утилита командной строки для создания книг из файлов markdown [![Build Status](https://github.com/rust-lang/mdBook/actions/workflows/main.yml/badge.svg)](https://github.com/rust-lang/mdBook/actions)
* [Michael-F-Bryan/mdbook-linkcheck](https://github.com/Michael-F-Bryan/mdbook-linkcheck) [[mdbook-linkcheck](https://crates.io/crates/mdbook-linkcheck)] - Бэкенд для mdbook, который проверяет ваши ссылки.
* [mirrord](https://github.com/metalbear-co/mirrord) - Соедините локальный процесс и облачную среду и запускайте локальный код в облачных условиях
* [mmalmi/nostr-vpn](https://github.com/mmalmi/nostr-vpn) [[nvpn](https://crates.io/crates/nvpn)] - Частная mesh-VPN в стиле Tailscale, построенная на идентичностях Nostr и защищённом FIPS транспортном слое. Включает нативные кроссплатформенные приложения (macOS, Linux, Windows, Mobile) и CLI/демон.
* [newdee/magpie](https://github.com/newdee/magpie) - Локальный лаунчер в стиле Spotlight, который семантически ищет ваши GitHub-звёзды, локальные файлы, изображения и видео, полностью на устройстве. [![CI](https://github.com/newdee/magpie/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/newdee/magpie/actions/workflows/ci.yml)
* [nicohman/eidolon](https://github.com/nicohman/eidolon) - Реестр и лаунчер игр из Steam и без DRM для Linux и macOS
* [openBitFun/OpenBitFun](https://github.com/openBitFun/OpenBitFun) - Кроссплатформенный десктопный AI-агент с рантаймом на Rust, который работает в реальных репозиториях и умеет управлять браузером, терминалом и десктопными приложениями
* [openma-ai/Martty](https://github.com/openma-ai/Martty) - Терминальный клиент на Rust/ratatui для DeepSeek Harness и других coding-агентов, совместимых с ACP. [![CI](https://github.com/openma-ai/Martty/actions/workflows/package-npm.yml/badge.svg?branch=main)](https://github.com/openma-ai/Martty/actions/workflows/package-npm.yml)
* [OxideTerm](https://github.com/AnalyseDeCircuit/oxideterm) - SSH-клиент и терминальное приложение с отрисовкой на GPU для Windows, macOS и Linux, построенные на Rust и GPUI. Поддерживает локальные оболочки, SSH, Mosh, Telnet, последовательные подключения, RDP и VNC. Включает SFTP, проброс портов, встроенный удалённый редактор и необязательного AI-ассистента. Интерфейс доступен на 11 языках. [![CI](https://github.com/AnalyseDeCircuit/oxideterm/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AnalyseDeCircuit/oxideterm/actions/workflows/ci.yml)
* [pelazas/p2pmux](https://github.com/pelazas/p2pmux) [[p2pmux](https://crates.io/crates/p2pmux)] - Peer-to-peer мультиплексор терминала для macOS и Linux, к которому несколько пользователей и машин присоединяются к одному сеансу; каждая панель — настоящая оболочка на машине того, кто её открыл [![CI](https://github.com/pelazas/p2pmux/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/pelazas/p2pmux/actions/workflows/ci.yml)
* [Pijul](https://pijul.org) - Распределённая система контроля версий, основанная на патчах
* [Piwqust/BoltTorrent](https://github.com/Piwqust/BoltTorrent) - BitTorrent-клиент для Windows и macOS с веб-интерфейсом и API, совместимыми с qBittorrent, построенный на форке rqbit с окном на GPUI [![CI](https://github.com/Piwqust/BoltTorrent/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Piwqust/BoltTorrent/actions/workflows/ci.yml)
* [provrb/OBDium](https://github.com/provrb/obdium) - Кроссплатформенное приложение на Tauri для всей автомобильной диагностики. Подключайтесь к автомобилю через адаптер ELM327 и считывайте коды неисправностей, живые данные OBD-II, тесты готовности I/M и многое другое!
* [qiluo-admin](https://github.com/chelunfu/qiluo_admin) - Корпоративная платформа быстрой разработки (Axum + SeaORM + JWT + VUE3, поддержка MySQL/Postgres/SQLite)
* [Rauthy](https://github.com/sebadob/rauthy) - Управление идентификацией и доступом с единым входом на базе OpenID Connect
* [reyamira/models](https://github.com/reyamira/models) [[modelsdev](https://crates.io/crates/modelsdev)] - TUI для просмотра AI-моделей, бенчмарков и coding-агентов [![CI](https://github.com/reyamira/models/actions/workflows/ci.yml/badge.svg)](https://github.com/reyamira/models/actions/workflows/ci.yml)
* [Rio](https://github.com/raphamorim/rio) - Аппаратно ускоренный GPU-эмулятор терминала на WebGPU, рассчитанный на работу в десктопах и браузерах.
* [rkik](https://github.com/aguacero7/rkik) - CLI-инструмент для stateless- и пассивной инспекции NTP — так же, как dig или ping для DNS и ICMP. Поддерживает асинхронные запросы и непрерывный мониторинг. [![crates.io](https://img.shields.io/crates/v/rkik?logo=rust)](https://crates.io/crates/rkik)
* [run](https://github.com/Esubaalew/run) [[run-kit](https://crates.io/crates/run-kit)] - Универсальный мультиязычный раннер и умный REPL (25+ языков: Python, JS, Go, C и т.д.).
* [runmat-org/runmat](https://github.com/runmat-org/runmat) [[runmat](https://crates.io/crates/runmat)] - Рантайм для числовых программ с синтаксисом MATLAB, с ускорением на GPU через wgpu. [![CI](https://github.com/runmat-org/runmat/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/runmat-org/runmat/actions/workflows/ci.yml)
* [Rust Iot Platform](https://github.com/iot-ecology/rust-iot-platform) - Высокопроизводительная платформа разработки IoT на Rust, рассчитанная на поддержку нескольких протоколов и обработку данных в реальном времени. Платформа поддерживает протоколы MQTT, WebSockets (WS), TCP и CoAP, что делает её весьма гибкой для разнообразных IoT-приложений.
* [rx](https://github.com/cloudhead/rx) - Современный редактор пиксель-арта в духе Vi
* [Ryot](https://github.com/ignisda/ryot) - Самостоятельно размещаемое приложение для отслеживания потребления медиа, фитнеса и т.п.
* [s00d/switchshuttle](https://github.com/s00d/switchshuttle) - Кроссплатформенное приложение для системного трея, организующее и запускающее заранее заданные терминальные команды с глобальными горячими клавишами, вложенными меню и конфигурацией в JSON (Tauri + Vue).
* [Saga Reader](https://github.com/sopaco/saga-reader) - Быстрый и чрезвычайно лёгкий интернет-читалка на основе AI. Поддерживает получение результатов поисковых систем и RSS.
* [scarletkc/Hatoba](https://github.com/scarletkc/Hatoba) - Десктопный SSH-клиент на Tauri и russh, с AI-ассистентом рядом с каждым терминалом и сквозным шифрованием синхронизации через ваш собственный аккаунт Cloudflare [![CI](https://github.com/scarletkc/Hatoba/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/scarletkc/Hatoba/actions/workflows/ci.yml)
* [Servo](https://github.com/servo/servo) - Прототип веб-браузерного движка
* [shoes](https://github.com/cfal/shoes) - Многопротокольный прокси-сервер
* [SinaXhpm/Submarine](https://github.com/SinaXhpm/Submarine) - Бесплатный клиент SSH, SFTP, FTP, RDP, VNC и Telnet для Windows, macOS, Linux, Android и iOS, с пробросом портов, зеркалированием папок и зашифрованными профилями. Десктопное приложение на Tauri.
* [Sniffnet](https://github.com/GyulyVGC/sniffnet) - Кроссплатформенное приложение для простого мониторинга сетевого трафика [![build badge](https://img.shields.io/github/actions/workflow/status/gyulyvgc/sniffnet/rust.yml?logo=github)](https://github.com/GyulyVGC/sniffnet/blob/main/.github/workflows/rust.yml) [![crate](https://img.shields.io/crates/v/sniffnet?logo=rust)](https://crates.io/crates/sniffnet)
* [suquant/wgrest](https://github.com/suquant/wgrest) - Веб-интерфейс и REST API для управления WireGuard на собственном сервере или роутере OpenWrt [![check](https://github.com/suquant/wgrest/actions/workflows/check.yml/badge.svg?branch=master)](https://github.com/suquant/wgrest/actions/workflows/check.yml)
* [SWC](https://github.com/swc-project/swc) - сверхбыстрый компилятор TypeScript / JavaScript
* [temps](https://github.com/gotempsh/temps) - Самостоятельно размещаемая PaaS, заменяющая Vercel, аналитику, отслеживание ошибок и мониторинг доступности одним бинарником на Rust
* [terraphim/terraphim-ai](https://github.com/terraphim/terraphim-ai) [[terraphim-grep](https://crates.io/crates/terraphim-grep)] - Локальный поисковый движок по графу знаний и приватный AI-ассистент: детерминированный поиск Aho-Corasick по ролевым тезаурусам, нативный MCP-сервер, память сеансов агента
* [tiny](https://github.com/osa1/tiny) - Терминальный IRC-клиент
* [topjohnwu/Magisk](https://github.com/topjohnwu/Magisk) - Набор инструментов с открытым кодом для настройки Android: root-доступ, работа с образом загрузки и модификации без вмешательства в системную область
* [tribgames/mixdog](https://github.com/tribgames/mixdog) - Десктопное приложение для coding-агента на AI от нескольких провайдеров (Windows, macOS, Linux) с ядром на Rust: ведущая модель планирует, а субагенты выполняют поиск, правки и ревью; встроены редактор, терминалы, граф кода, MCP и поддержка клиента Antigravity ACP
* [tunnetio/Tunnet](https://github.com/tunnetio/Tunnet) - Приватная mesh-сеть с публичными туннелями, SSH на основе идентичности и P2P-передачей файлов
* [Tura-AI/tura](https://github.com/Tura-AI/tura) - Локальный coding-агент для терминала, десктопного GUI и работы в командной строке, с постоянным состоянием задач и проверкой на основе доказательств. [![CI](https://github.com/Tura-AI/tura/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Tura-AI/tura/actions/workflows/ci.yml)
* [Typst](https://github.com/typst/typst) - Система вёрстки на основе разметки [![crates.io](https://img.shields.io/crates/v/typst.svg)](https://crates.io/crates/typst)
* [unxsist/jet-pilot](https://github.com/unxsist/jet-pilot) - Десктопный клиент Kubernetes с открытым кодом на Tauri, с представлениями нескольких кластеров, графом ресурсов, структурированными логами и встроенным терминалом kubectl [![Test](https://github.com/unxsist/jet-pilot/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/unxsist/jet-pilot/actions/workflows/test.yml)
* [UpVPN](https://github.com/upvpn/upvpn-app) - WireGuard VPN-клиент для macOS, Linux и Windows на Tauri.
* [vey-proxy](https://github.com/VEY-OSS/vey) - Модульный асинхронный прокси-демон на Rust, объединяющий прямое проксирование HTTP/SOCKS, обратное проксирование HTTP/TLS, прозрачное проксирование TPROXY/SNI, потоковое проксирование TCP/UDP/TLS, динамическую маршрутизацию исходящего трафика, инспекцию TLS/ICAP и горячую перезагрузку конфигурации. [![CodeCoverage](https://github.com/VEY-OSS/vey/actions/workflows/codecov.yml/badge.svg)](https://github.com/VEY-OSS/vey/actions)
* [VinceGHER/openwren](https://github.com/VinceGHER/openwren) - Приватный десктопный почтовый клиент для Gmail и IMAP, хранящий письма зашифрованными на вашем компьютере, построенный на Tauri [![CI](https://github.com/VinceGHER/openwren/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/VinceGHER/openwren/actions/workflows/ci.yml)
* [vortix](https://github.com/Harry-kp/vortix) - Терминальный интерфейс для WireGuard и OpenVPN с телеметрией в реальном времени, обнаружением утечек и kill switch
* [vproxy](https://github.com/0x676e67/vproxy) - Высокопроизводительный прокси-сервер HTTP/HTTPS/SOCKS5 [![crates.io](https://img.shields.io/crates/v/vproxy.svg)](https://crates.io/crates/vproxy)
* [wasmer](https://github.com/wasmerio/wasmer) - Безопасный и быстрый рантайм WebAssembly с поддержкой WASI и Emscripten [![Build Status](https://github.com/wasmerio/wasmer/actions/workflows/build.yml/badge.svg)](https://github.com/wasmerio/wasmer/actions)
* [Weld](https://github.com/serayuzgur/weld) - Полноценный генератор фейковых REST API
* [wezterm](https://github.com/wezterm/wezterm) - Кроссплатформенный эмулятор терминала и мультиплексор с ускорением на GPU
* [yungSNAT/reformed-agent](https://github.com/yungSNAT/reformed-agent) - Порт Hermes Agent на Rust: автономный AI-агент для терминала и чат-платформ, устанавливается как бинарник на Rust и не требует рантайма Python или Node.js [![CI](https://github.com/yungSNAT/reformed-agent/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yungSNAT/reformed-agent/actions/workflows/ci.yml)
* [zellij](https://github.com/zellij-org/zellij) - Мультиплексор терминала (рабочее пространство) со всем необходимым из коробки
* [Zephyr](https://github.com/Juwan-Hwang/Zephyr) - Современный, лёгкий и безопасный GUI-клиент Mihomo (Clash Meta) на Tauri. [![Security Audit](https://github.com/Juwan-Hwang/Zephyr/actions/workflows/security.yml/badge.svg)](https://github.com/Juwan-Hwang/Zephyr/actions/workflows/security.yml)
* [zeroclaw-labs/zeroclaw](https://github.com/zeroclaw-labs/zeroclaw) - Персональный AI-ассистент, работающий одним бинарником на вашей машине, с вашими ключами LLM или локальными моделями, доступный более чем через 30 чат-каналов и запрашивающий подтверждение перед рискованными действиями [![CI](https://github.com/zeroclaw-labs/zeroclaw/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/zeroclaw-labs/zeroclaw/actions/workflows/ci.yml)
* [Zfinix/another](https://github.com/Zfinix/another) - Десктопное приложение на Tauri, зеркалирующее и управляющее Android-смартфонами из macOS, Linux и Windows, с локальным MCP-сервером, который позволяет AI-агентам управлять телефоном

### Аудио и музыка

* [AreevAI/flowcat](https://github.com/AreevAI/flowcat) - Нативный рантайм на Rust для голосовых AI-агентов в реальном времени (телефон + WebRTC), самостоятельно размещаемый, один бинарник, совместим с pipecat
* [dano](https://github.com/kimono-koans/dano) - Нечто вроде hashdeep/md5tree (но гораздо больше) для медиафайлов
* [enginesound](https://github.com/DasEtwas/enginesound) - GUI- и консольное приложение для процедурной генерации полуреалистичных звуков двигателя. Подробная настройка, переменная частота дискретизации и окно частотного анализа.
* [Festival](https://github.com/hinto-janai/festival) - Локальный музыкальный плеер/сервер/клиент [![build-badge](https://github.com/hinto-janai/festival/actions/workflows/ci.yml/badge.svg)](https://github.com/hinto-janai/festival/actions/workflows/ci.yml)
* [figsoda/mmtc](https://github.com/figsoda/mmtc) [[mmtc](https://crates.io/crates/mmtc)] - Минимальный терминальный клиент mpd, простой, но при этом хорошо настраиваемый [![build-badge](https://github.com/figsoda/mmtc/actions/workflows/ci.yml/badge.svg)](https://github.com/figsoda/mmtc/actions/workflows/ci.yml)
* [Glicol](https://github.com/chaosprint/glicol) - Графоориентированный язык живого программирования для совместного музицирования в браузерах.
* [jzbz/azzurro](https://github.com/jzbz/azzurro) - Десктопный контроллер с открытым кодом для аудиоплееров BluOS (Bluesound, NAD и PSB), построенный на Slint [![CI](https://github.com/jzbz/azzurro/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/jzbz/azzurro/actions/workflows/ci.yml)
* [LargeModGames/spotatui](https://github.com/LargeModGames/spotatui) [[spotatui](https://crates.io/crates/spotatui)] - Терминальный клиент Spotify с нативной потоковой передачей, синхронизированными текстами песен и визуализацией звука в реальном времени [![Continuous Deployment](https://github.com/LargeModGames/spotatui/actions/workflows/cd.yml/badge.svg)](https://github.com/LargeModGames/spotatui/actions/workflows/cd.yml)
* [mierak/rmpc](https://github.com/mierak/rmpc) [[rmpc](https://crates.io/crates/rmpc)] - Современный и настраиваемый MPD-клиент в терминале с поддержкой обложек альбомов
* [miskibin/synkopa](https://github.com/miskibin/synkopa) - DAW с открытым кодом и рабочим процессом в стиле FL Studio (паттерны, Channel Rack, фортепианная редактирующая лента, микшер, обработка вокала) и CLI для написания скриптов, построенный на Tauri [![build badge](https://github.com/miskibin/synkopa/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/miskibin/synkopa/actions/workflows/ci.yml)
* [ncspot](https://github.com/hrkfdn/ncspot) - Кроссплатформенный ncurses-клиент Spotify в духе ncmpc и подобных. [![build badge](https://github.com/hrkfdn/ncspot/actions/workflows/ci.yml/badge.svg)](https://github.com/hrkfdn/ncspot/actions?query=workflow%3ABuild)
* [OpenMeters](https://github.com/httpsworldview/openmeters) - Быстрая, простая и профессиональная индикация и визуализация звука для Linux на Rust.
* [openwave-studio/opendj](https://github.com/openwave-studio/opendj) - Быстрое современное DJ- и микшировочное приложение для macOS, Windows и Linux, с поддержкой контроллеров MIDI/HID, разделения на дорожки, удержания тона, хостинга плагинов (CLAP/VST3/AU) и импорта библиотек из rekordbox, VirtualDJ и djay Pro [![CI](https://github.com/openwave-studio/opendj/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/openwave-studio/opendj/actions/workflows/ci.yml)
* [Pinepods](https://github.com/madeofpendletonwool/PinePods) - Система управления подкастами на Rust с поддержкой нескольких пользователей. Pinepods использует центральную базу данных, поэтому такие параметры, как время прослушивания и темы, переходят с устройства на устройство. Клиенты построены на Tauri — это полноценное кроссплатформенное решение для прослушивания! [![Docker Container Build](https://github.com/madeofpendletonwool/PinePods/actions/workflows/docker-publish.yml/badge.svg)](https://github.com/madeofpendletonwool/PinePods/actions/workflows/docker-publish.yml)
* [PodFetch](https://github.com/SamTV12345/PodFetch) - Самостоятельно размещаемый менеджер подкастов, автоматически скачивающий новые выпуски, с веб-интерфейсом для прослушивания и API синхронизации, совместимым с GPodder, для мобильных приложений вроде AntennaPod. [![build badge](https://github.com/SamTV12345/PodFetch/actions/workflows/rust.yml/badge.svg)](https://github.com/SamTV12345/PodFetch/actions/workflows/rust.yml)
* [Polaris](https://github.com/agersant/polaris) - Приложение для потоковой передачи музыки.
* [rusty-amp](https://github.com/danylokravchenko/rusty-amp) - Полноценный гитарный усилитель и педалборд с поддержкой внешних плагинов, работающий прямо в терминале.
* [rzru/nightingale](https://github.com/rzru/nightingale) - Караоке-плеер, превращающий песни из вашей музыкальной библиотеки в караоке с разделением дорожек нейросетью, текстами по таймкодам и оценкой высоты тона — в виде десктопного приложения или самостоятельно размещаемого сервера [![build badge](https://github.com/rzru/nightingale/actions/workflows/release.yml/badge.svg?branch=master)](https://github.com/rzru/nightingale/actions/workflows/release.yml)
* [sonorahq/sonora](https://github.com/sonorahq/sonora) - Нативный клиент потоковой музыки на GPUI; воспроизводит Spotify, YouTube Music, Apple Music, Deezer, серверы Subsonic и локальные файлы [![Build](https://github.com/sonorahq/sonora/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/sonorahq/sonora/actions/workflows/release.yml)
* [Spotify Player](https://github.com/aome510/spotify-player) - Плеер Spotify в терминале с полным набором функций.
* [Spotifyd](https://github.com/Spotifyd/spotifyd) - Открытый клиент Spotify, работающий как демон UNIX. [![Continuous Integration](https://github.com/Spotifyd/spotifyd/actions/workflows/ci.yml/badge.svg)](https://github.com/Spotifyd/spotifyd/actions/workflows/ci.yml)
* [termusic](https://github.com/tramhao/termusic) - Музыкальный плеер в виде TUI
* [tsirysndr/music-player](https://github.com/tsirysndr/music-player) - Музыкальный плеер с воспроизведением на основе [Rockbox](https://github.com/tsirysndr/rockboxd), несколькими интерфейсами и поддержкой потоковой передачи [![tests](https://github.com/tsirysndr/music-player/actions/workflows/ci.yml/badge.svg)](https://github.com/tsirysndr/music-player/actions/workflows/ci.yml)
* [tunein-cli](https://github.com/tsirysndr/tunein-cli) - Просмотр и прослушивание тысяч радиостанций по всему миру прямо из терминала [![CI](https://github.com/tsirysndr/tunein-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/tsirysndr/tunein-cli/actions/workflows/ci.yml)
* [WhatBPM](https://github.com/sergree/whatbpm) - Ежедневный статически генерируемый информационный ресурс для продюсеров электронной танцевальной музыки. Предоставляет ежедневную аналитику наиболее часто используемых значений для каждого жанра EDM: темпы, тональности, тонические ноты и т.д., на основе публично доступных данных, таких как Beatport и Spotify.
* [ZacharyL2/KeyEcho](https://github.com/ZacharyL2/KeyEcho) - Десктопное приложение, воспроизводящее записанные звуки механической клавиатуры во время набора, на Tauri

### Блокчейн

* [Anchor](https://github.com/otter-sec/anchor) - Anchor — ведущая среда разработки для создания безопасных программ (смарт-контрактов) на Solana.
* [artemis](https://github.com/paradigmxyz/artemis) - Простой, модульный и быстрый фреймворк для написания MEV-ботов.
* [Bitcoin Satoshi's Vision](https://github.com/brentongunning/rust-sv) [[sv](https://crates.io/crates/sv)] - Библиотека для работы с Bitcoin SV.
* [cairo](https://github.com/starkware-libs/cairo) - Cairo — первый язык, полный по Тьюрингу, для создания доказуемых программ общего назначения. Это также нативный язык [StarkNet](https://www.starknet.io) — ZK-Rollup, использующего доказательства STARK ![GitHub Workflow Status](https://img.shields.io/github/workflow/status/starkware-libs/cairo/CI?style=flat-square&logo=github)
* [CITA](https://github.com/citahub/cita) - Высокопроизводительное ядро блокчейна для корпоративных пользователей.
* [coinbase-pro-rs](https://github.com/inv2004/coinbase-pro-rs) - Клиент Coinbase Pro, поддерживает синхронный и асинхронный режимы, а также websocket
* [datahaven-xyz/datahaven](https://github.com/datahaven-xyz/datahaven) - Децентрализованное хранилище с приоритетом AI, защищённое EigenLayer.
* [Diem](https://github.com/diem/diem) - Миссия Diem — создать простую глобальную валюту и финансовую инфраструктуру, дающую возможности миллиардам людей.
* [dusk-network/rusk](https://github.com/dusk-network/rusk) - Эталонная реализация Dusk — приватного и масштабируемого FMI для реальных активов (RWA) и финансовых приложений, соответствующих требованиям регуляторов. [![Build Status](https://github.com/dusk-network/rusk/actions/workflows/rusk_ci.yml/badge.svg)](https://github.com/dusk-network/rusk/actions/workflows/rusk_ci.yml)
* [electrumrs](https://github.com/romanz/electrs) - Эффективная повторная реализация Electrum Server.
* [ethabi](https://github.com/rust-ethereum/ethabi) - Кодирование и декодирование вызовов смарт-контрактов.
* [ethaddrgen](https://github.com/Limeth/ethaddrgen) - Генератор красивых адресов Ethereum по заданному шаблону
* [etk](https://github.com/quilt/etk) - etk — набор инструментов для записи, чтения и анализа байткода EVM.
* [Forest](https://github.com/ChainSafe/forest) - Реализация Filecoin [![Build Status](https://img.shields.io/circleci/build/gh/ChainSafe/forest/main?branch=master)](https://app.circleci.com/pipelines/github/ChainSafe/forest?branch=main)
* [Foundry](https://github.com/foundry-rs/foundry) - Foundry — невероятно быстрый, переносимый и модульный набор инструментов для разработки приложений на Ethereum. ![Build Status](https://img.shields.io/github/workflow/status/foundry-rs/foundry/test?style=flat-square)
* [Grin](https://github.com/mimblewimble/grin/) - Эволюция протокола MimbleWimble
* [Holochain](https://github.com/holochain/holochain) - Масштабируемая P2P-альтернатива блокчейну для всех тех распределённых приложений, которые вы всегда хотели создать. [![detect critical check failures](https://github.com/holochain/holochain/actions/workflows/autorebase.yml/badge.svg)](https://github.com/holochain/holochain/actions/)
* [Hyperlane](https://github.com/hyperlane-xyz/hyperlane-monorepo) - Фреймворк для безразрешительной модульной интероперабельности. Оффчейн-клиенты написаны на Rust, как и смарт-контракты для Solana VM и CosmWasm.
* [HyperSync](https://github.com/enviodev/hypersync-client-rust) [[hypersync-client](https://crates.io/crates/hypersync-client)] - Клиент для HyperSync от Envio — API данных блокчейна, возвращающего отфильтрованные блоки, транзакции и логи в альтернативу JSON-RPC. [![Build Status](https://github.com/enviodev/hypersync-client-rust/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/enviodev/hypersync-client-rust/actions/workflows/ci.yaml)
* [ibc-rs](https://github.com/informalsystems/hermes) - Реализация протокола [Interblockchain Communication](https://ibcprotocol.dev/docs)
* [infincia/bip39-rs](https://github.com/infincia/bip39-rs) [[bip39](https://crates.io/crates/bip39)] - Реализация BIP39.
* [Joystream](https://github.com/Joystream/joystream) - Видео-платформа, управляемая пользователями
* [Kaspa](https://github.com/kaspanet/rusty-kaspa) - Самый быстрый в мире открытый, децентрализованный и полностью масштабируемый Layer-1.
* [Lighthouse](https://github.com/sigp/lighthouse) - Клиент слоя консенсуса (CL) Ethereum [![Build Status](https://github.com/sigp/lighthouse/actions/workflows/test-suite.yml/badge.svg)](https://github.com/sigp/lighthouse/actions)
* [linera-io/linera-protocol](https://github.com/linera-io/linera-protocol) - Децентрализованная блокчейн-инфраструктура, созданная для высокомасштабируемых приложений Web3 с низкой задержкой [![Build Status](https://github.com/linera-io/linera-protocol/actions/workflows/rust.yml/badge.svg)](https://github.com/linera-io/linera-protocol/actions/workflows/rust.yml)
* [near/nearcore](https://github.com/near/nearcore) - Децентрализованная платформа смарт-контрактов для мобильных устройств начального уровня.
* [Nervos CKB](https://github.com/nervosnetwork/ckb) - Nervos CKB — публичный блокчейн без разрешений, общий слой знаний сети Nervos.
* [nirvagold/rustywallet](https://github.com/nirvagold/rustywallet) [[rustywallet-keys](https://crates.io/crates/rustywallet-keys)] - Модульный набор инструментов для Bitcoin-кошелька (28 crate), CLI с 21 командой и некастодиальный MCP-сервер с поддержкой BIP39/HD, дескрипторов, сейфов Taproot, MuSig2, FROST, Silent Payments, PSBT v2, QR-кодов Coldcard BBQr, BOLT11/12 и Electrum. [![CI](https://github.com/nirvagold/rustywallet/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nirvagold/rustywallet/actions/workflows/ci.yml)
* [opensea-rs](https://github.com/gakonst/opensea-rs) - Привязки и CLI для API и контрактов Opensea.
* [Parity-Bitcoin](https://github.com/paritytech/parity-bitcoin) - Клиент Parity Bitcoin
* [Phala-Network/phala-blockchain](https://github.com/Phala-Network/phala-blockchain) - Конфиденциальный блокчейн смарт-контрактов на основе Intel SGX и Substrate
* [polkadot-sdk](https://github.com/paritytech/polkadot-sdk) - SDK блокчейна Parity Polkadot
* [pragma-org/amaru](https://github.com/pragma-org/amaru) - Клиент узла Cardano, написанный на Rust.
* [reth](https://github.com/paradigmxyz/reth) - Модульная, удобная для контрибьюторов и невероятно быстрая реализация протокола Ethereum.
* [revm](https://github.com/bluealloy/revm) - Revolutionary Machine (revm) — быстрая виртуальная машина Ethereum.
* [RsNano](https://github.com/rsnano-node/rsnano-node) - Реализация узла Nano (XNO) — цифровой валюты без комиссий — на Rust; порт nano-node.
* [rust-bitcoin](https://github.com/rust-bitcoin/rust-bitcoin) - Библиотека с поддержкой сериализации и десериализации, разбора и обработки структур данных и сетевых сообщений, связанных с Bitcoin.
* [rust-lightning](https://github.com/lightningdevkit/rust-lightning) [![Crate](https://img.shields.io/crates/v/lightning.svg?logo=rust)](https://crates.io/crates/lightning) - Библиотека Bitcoin Lightning. Основной crate,`lightning`, не занимается сетевыми операциями, сохранением состояния или любым другим I/O. Поэтому он не привязан к рантайму, но пользователи должны реализовать базовую сетевую логику, взаимодействие с цепочкой и дисковое хранилище.po on linking crate.
* [sigma-rust](https://github.com/ergoplatform/sigma-rust) - Интерпретатор ErgoTree и функции, связанные с кошельком.
* [starkware-libs/cairo-vm](https://github.com/starkware-libs/cairo-vm) - Реализация виртуальной машины Cairo [![rust](https://github.com/starkware-libs/cairo-vm/actions/workflows/rust.yml/badge.svg)](https://github.com/starkware-libs/cairo-vm/actions/workflows/rust.yml)
* [Subspace](https://github.com/autonomys/subspace) - Первый блокчейн уровня Layer-1, который полностью решает трилемму блокчейна, одновременно обеспечивая масштабируемость, безопасность и децентрализацию.
* [Sui](https://github.com/MystenLabs/sui) - Платформа смарт-контрактов нового поколения с высокой пропускной способностью, низкой задержкой и ориентированной на активы моделью программирования на языке Move.
* [svm-rs](https://github.com/alloy-rs/svm-rs) - Менеджер версий компилятора Solidity.
* [tempoxyz/tempo](https://github.com/tempoxyz/tempo) - Блокчейн для массовых платежей в стейблкоинах, с совместимостью с EVM, финализацией менее чем за секунду и нативными функциями смарт-аккаунтов, построенный на Reth SDK
* [tendermint-rs](https://github.com/cometbft/tendermint-rs) - Структуры данных и клиенты блокчейна Tendermint
* [wagyu](https://github.com/howardwu/wagyu) [[wagyu](https://crates.io/crates/wagyu)] - Библиотека для генерации криптовалютных кошельков

### Базы данных

* [aimdb-dev/aimdb](https://github.com/aimdb-dev/aimdb) [[aimdb-core](https://crates.io/crates/aimdb-core)] - Слой приёма данных для распределённых систем с типизированными контрактами, безопасной эволюцией схемы и единым местом для просмотра и управления всеми узлами — от микроконтроллера до облака. [![CI](https://github.com/aimdb-dev/aimdb/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/aimdb-dev/aimdb/actions/workflows/ci.yml)
* [apecloud/ape-dts](https://github.com/apecloud/ape-dts) - Набор для переноса данных (Data Transfer Suite). Обеспечивает репликацию данных между MySQL, PostgreSQL, Redis, MongoDB, Kafka, ClickHouse и другими.
* [Atomic-Server](https://github.com/ontola/atomic-server/) [[atomic-server](https://crates.io/crates/atomic_server)] - Графовая NoSQL база данных с обновлениями в реальном времени, динамической индексацией и удобным GUI для задач CMS. [![Release](https://github.com/ontola/atomic-server/actions/workflows/release_please.yml/badge.svg)](https://github.com/ontola/atomic-server/actions)
* [ayarotsky/redis-shield](https://github.com/ayarotsky/redis-shield) - Модуль Redis, реализующий алгоритм «token bucket» в виде нативной команды для высокопроизводительного ограничения частоты запросов
* [BackWrite/BackWriteOSS](https://github.com/BackWrite/BackWriteOSS) - Инфраструктура баз данных без Docker, безопасная для агентов: ветвление Copy-on-Write за 5–15 с, защитные ограничения на уровне SQL AST (<0,5 мс), маскирование PII на уровне протокола и 58 инструментов MCP для 8 движков. [![CI](https://github.com/BackWrite/BackWriteOSS/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/BackWrite/BackWriteOSS/actions/workflows/ci.yml)
* [Bare7a/BarSQL](https://github.com/Bare7a/BarSQL) - Нативный SQL-клиент с приоритетом локальной работы для PostgreSQL, MySQL/MariaDB, SQL Server, ClickHouse, SQLite и Turso на Windows, macOS и Linux, созданный на GPUI, с автодополнением с учётом схемы, планами запросов и ER-диаграммами. [![Tests](https://github.com/Bare7a/BarSQL/actions/workflows/test.yml/badge.svg?branch=master)](https://github.com/Bare7a/BarSQL/actions/workflows/test.yml)
* [CozoDB](https://github.com/cozodb/cozo) - Транзакционная реляционная база данных, использующая Datalog и ориентированная на графовые данные и алгоритмы. Поддерживает запросы во времени и работает быстро! [![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/cozodb/cozo/build.yml?branch=main)](https://github.com/cozodb/cozo/actions/workflows/build.yml)
* [Curvine](https://github.com/CurvineIO/curvine) - Curvine — высокопроизводительная конкурентная распределённая система кэширования на Rust, разработанная для нагрузок с низкой задержкой и высокой пропускной способностью в AI, Big Data и т. п.
* [darkbird](https://github.com/Rustixir/darkbird) [[darkbird](https://crates.io/crates/darkbird)] - Высококонкурентное хранилище реального времени в памяти, вдохновлённое erlang mnesia
* [Databend](https://github.com/databendlabs/databend) - Современная СУБД для обработки и анализа данных в реальном времени с облачной архитектурой [![Release](https://github.com/databendlabs/databend/actions/workflows/release.yml/badge.svg)](https://github.com/databendlabs/databend/actions)
* [DB3 Network](https://github.com/dbpunk-labs/db3) - DB3 — децентрализованная сеть баз данных на блокчейне уровня layer2, управляемая сообществом [![GitHub Workflow Status (with event)](https://github.com/dbpunk-labs/db3/actions/workflows/ci.yml/badge.svg)](https://github.com/dbpunk-labs/db3/actions/workflows/ci.yml)
* [dsplce-co/supabase-plus](https://github.com/dsplce-co/supabase-plus) [[supabase-plus](https://crates.io/crates/supabase-plus)] - Утилита командной строки «всё включено», расширяющая официальный Supabase CLI [![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/dsplce-co/supabase-plus/publish.yml)](https://github.com/dsplce-co/supabase-plus/actions/workflows/publish.yml)
* [erikgrinaker/toydb](https://github.com/erikgrinaker/toydb) - Распределённая SQL-база данных, написанная как обучающий проект.
* [Garage](https://github.com/deuxfleurs-org/garage) [[garage](https://crates.io/crates/garage)] - Распределённое объектное хранилище, совместимое с S3, предназначенное для самостоятельного размещения в малом и среднем масштабе. [![status-badge](https://woodpecker.deuxfleurs.fr/api/badges/1/status.svg)](https://woodpecker.deuxfleurs.fr/repos/1)
* [geek-fun/sqlkit](https://github.com/geek-fun/sqlkit) - Кроссплатформенный GUI для SQL-баз данных с поддержкой агентов, работающий с 70+ движками (PostgreSQL, MySQL, Oracle, ClickHouse, JDBC и др.), созданный на Tauri с подключением на Rust и агентным бэкендом. [![CI](https://github.com/geek-fun/sqlkit/actions/workflows/node.yml/badge.svg?branch=master)](https://github.com/geek-fun/sqlkit/actions/workflows/node.yml)
* [GlueSQL](https://github.com/gluesql/gluesql) - Библиотека Rust для SQL-баз данных, включающая парсер (sqlparser-rs), слой выполнения и различные варианты хранения — как постоянного, так и непостоянного, — всё в одном пакете. [![crates.io](https://img.shields.io/crates/v/gluesql.svg)](https://crates.io/crates/gluesql)
* [Goldziher/scythe](https://github.com/Goldziher/scythe) - Компилятор и линтер SQL для нескольких диалектов, генерирующий типобезопасный код из SQL с проверкой с учётом схемы.
* [GreptimeDB](https://github.com/grepTimeTeam/greptimedb/) - Открытая облачная распределённая база данных временных рядов с поддержкой PromQL, SQL и Python.[![CI](https://github.com/greptimeTeam/greptimedb/actions/workflows/develop.yml/badge.svg)](https://github.com/greptimeTeam/greptimedb/actions/workflows/develop.yml)
* [HasteHealth/HasteHealth](https://github.com/HasteHealth/HasteHealth) - Высокопроизводительное хранилище клинических данных FHIR R4 (сервер данных здравоохранения) на базе Postgres [![Tests](https://github.com/HasteHealth/HasteHealth/actions/workflows/test_units.yml/badge.svg?branch=main)](https://github.com/HasteHealth/HasteHealth/actions/workflows/test_units.yml)
* [HeliosDatabase/HeliosDB-Nano](https://github.com/HeliosDatabase/HeliosDB-Nano) [[heliosdb-nano](https://crates.io/crates/heliosdb-nano)] - Встраиваемая база данных с протоколами PostgreSQL и MySQL, ветвлением в стиле git, запросами во времени и векторным поиском HNSW [![Tests](https://github.com/HeliosDatabase/HeliosDB-Nano/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/HeliosDatabase/HeliosDB-Nano/actions/workflows/tests.yml)
* [HelixDB](https://github.com/HelixDB/helix-db) - Мощная графово-векторная база данных для интеллектуального хранения данных в RAG и AI
* [Hiqlite](https://github.com/sebadob/hiqlite) - высокодоступная встраиваемая SQLite + кэш на основе Raft
* [hydra-db/hydradb](https://github.com/hydra-db/hydradb) - Распределённая графовая база данных, ориентированная на объектное хранилище, с запросами OpenCypher, обходом на GraphBLAS и совместимым с Neo4j подключением Bolt.
* [igor-alexandrov/tabletist](https://github.com/igor-alexandrov/tabletist) - Быстрый нативный клиент баз данных для PostgreSQL, MySQL, MariaDB, SQLite, BigQuery, Redis и файлов CSV/Parquet/JSON/Excel, созданный на egui для Linux, macOS и Windows. [![CI](https://github.com/igor-alexandrov/tabletist/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/igor-alexandrov/tabletist/actions/workflows/ci.yml)
* [indradb](https://crates.io/crates/indradb) - Графовая база данных
* [JetSquirrel/DuckLocal](https://github.com/JetSquirrel/DuckLocal) - Нативное настольное рабочее пространство для запросов к файлам CSV, Parquet, JSON, Excel и DuckDB с помощью SQL, построенное на DuckDB и GPUI, с графиками, дашбордами и headless JSON CLI [![CI](https://github.com/JetSquirrel/DuckLocal/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/JetSquirrel/DuckLocal/actions/workflows/ci.yml)
* [KiteSQL](https://github.com/KipData/KiteSQL) - SQL как функция для Rust
* [kividbio/kividb](https://github.com/kividbio/kividb) - Совместимая с Redis база данных в памяти со встроенным полнотекстовым и векторным поиском [![CI](https://github.com/kividbio/kividb/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/kividbio/kividb/actions/workflows/ci.yml)
* [lancedb](https://github.com/lancedb/lancedb) [[vectordb](https://crates.io/crates/vectordb)] - Безсерверная векторная база данных с низкой задержкой для AI-приложений
* [Lucid](https://github.com/lucid-kv/lucid) - Высокопроизводительное распределённое KV-хранилище с доступом через HTTP API. [![Build Status](https://github.com/lucid-kv/lucid/workflows/Lucid/badge.svg?branch=master)](https://github.com/lucid-kv/lucid/actions?workflow=Lucid)
* [Materialize](https://github.com/MaterializeInc/materialize) - Стриминговая SQL-база данных на базе Timely Dataflow :heavy_dollar_sign:
* [microsoft/pg_durable](https://github.com/microsoft/pg_durable) - Долговечное выполнение внутри PostgreSQL. Долгоживущие отказоустойчивые SQL-функции с автоматическими контрольными точками, восстановлением после сбоев и параллельным выполнением. Нулевая инфраструктура — работает как расширение PostgreSQL, созданное на pgrx и Rust. [![License](https://img.shields.io/badge/license-PostgreSQL%20License-3d86c6.svg)](LICENSE.txt)
* [ModernRelay/omnigraph](https://github.com/ModernRelay/omnigraph) - Типизированная база данных свойственного графа, хранящая графы в формате Lance на объектном хранилище (совместимом с S3 или на локальном диске), с ветвлением и слиянием в стиле Git, схемами, применяемыми при каждой записи, и возможностью выполнять обход графа, векторный и полнотекстовый поиск одним запросом. [![CI](https://github.com/ModernRelay/omnigraph/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ModernRelay/omnigraph/actions/workflows/ci.yml)
* [monoscope-tech/timefusion](https://github.com/monoscope-tech/timefusion) - База данных временных рядов для данных наблюдаемости. Хранит логи, трассировки и метрики в виде таблиц Delta Lake на хранилище, совместимом с S3, и отдаёт их через протокол PostgreSQL. Построена на Apache DataFusion. [![CI](https://github.com/monoscope-tech/timefusion/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/monoscope-tech/timefusion/actions/workflows/ci.yml)
* [mosaico-labs/mosaico](https://github.com/mosaico-labs/mosaico) - Платформа данных для робототехники и физического AI, превращающая логи датчиков в типизированный архив с поддержкой запросов, доступа к отдельным сигналам без копирования и произвольного доступа. [![mosaicod](https://github.com/mosaico-labs/mosaico/actions/workflows/mosaicod-ci.yml/badge.svg?branch=main)](https://github.com/mosaico-labs/mosaico/actions/workflows/mosaicod-ci.yml)
* [native_db](https://github.com/vincent-herlemont/native_db) [[native_db](https://crates.io/crates/native_db)] - Встраиваемая база данных «drop-in» для мультиплатформенных приложений (сервер, десктоп, мобильные). Простая синхронизация типов Rust
* [Neon](https://github.com/neondatabase/neon) - Безсерверный Postgres. Мы разделили хранилище и вычисления, чтобы обеспечить автомасштабирование, ветвление и неограниченное хранилище.
* [NoKV-Lab/NoKV](https://github.com/NoKV-Lab/NoKV) - Распределённая файловая система, ориентированная на AI. [![Rust](https://github.com/NoKV-Lab/NoKV/workflows/Rust/badge.svg)](https://github.com/NoKV-Lab/NoKV/actions/workflows/rust.yml)
* [noria](https://github.com/mit-pdos/noria) [[noria](https://crates.io/crates/noria)] - Динамически изменяемый частично состоятельный поток данных для бэкендов веб-приложений
* [oxigraph/oxigraph](https://github.com/oxigraph/oxigraph) [[oxigraph](https://crates.io/crates/oxigraph)] - графовая база данных, реализующая стандарт [SPARQL](https://www.w3.org/TR/sparql11-overview/) ![Crates.io Version](https://img.shields.io/crates/v/oxigraph?logo=Rust)
* [ParadeDB](https://github.com/paradedb/paradedb/) - ParadeDB — альтернатива Elasticsearch на базе Postgres, предназначенная для поиска и аналитики в реальном времени.
* [ParityDB](https://github.com/paritytech/parity-db) - Быстрая и надёжная база данных, оптимизированная для операций чтения
* [PgCache/pgcache](https://github.com/PgCache/pgcache) - Кэширующий прокси, совместимый на уровне протокола с PostgreSQL, для повторяющихся запросов; актуальность поддерживается из потока логической репликации.
* [pgdogdev/pgdog](https://github.com/pgdogdev/pgdog) - Быстрый прокси для масштабирования PostgreSQL с пулом соединений, балансировкой нагрузки и шардированием.
* [Picodata](https://github.com/picodata/picodata) [[picodata-plugin](https://crates.io/crates/picodata-plugin)] - Распределённая база данных, совместимая с PostgreSQL, с моделью плагинов на Rust; совместимость на уровне протокола с Redis и Cassandra — через коммерческие плагины.
* [PRQL](https://github.com/PRQL/prql) [[prqlc](https://crates.io/crates/prqlc)] - Современный язык преобразования данных, компилирующийся в читаемый SQL. [![Tests](https://github.com/PRQL/prql/actions/workflows/tests.yml/badge.svg)](https://github.com/PRQL/prql/actions)
* [PumpkinDB](https://github.com/PumpkinDB/PumpkinDB) - движок баз данных на основе event sourcing
* [Qdrant](https://github.com/qdrant/qdrant) - Открытый поисковый движок для векторного сходства с расширенной поддержкой фильтрации [![Tests](https://github.com/qdrant/qdrant/actions/workflows/rust.yml/badge.svg)](https://github.com/qdrant/qdrant/actions)
* [Rana718/FyroDB](https://github.com/Rana718/FyroDB) - Совместимая с Redis (RESP2) база данных в памяти с прокси кэширования запросов PostgreSQL и архитектурой «поток на ядро» [![CI](https://github.com/Rana718/FyroDB/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Rana718/FyroDB/actions/workflows/ci.yml)
* [RisingWaveLabs/RisingWave](https://github.com/RisingWaveLabs/risingwave) - стриминговая база данных следующего поколения в облаке [![CI](https://github.com/risingwavelabs/risingwave/actions/workflows/labeler.yml/badge.svg)](https://github.com/risingwavelabs/risingwave/actions)
* [RustFS](https://github.com/rustfs/rustfs) [[RustFS](https://crates.io/crates/rustfs)] - 🚀 RustFS — это высокопроизводительная система объектного хранилища с открытым исходным кодом, совместимая с S3, с поддержкой миграции и сосуществования с другими платформами, совместимыми с S3, такими как MinIO и Ceph.  [![status-badge](https://github.com/rustfs/rustfs/actions/workflows/ci.yml/badge.svg)](https://github.com/rustfs/rustfs)
* [ruvnet/ruvector](https://github.com/ruvnet/ruvector) [[ruvector-core](https://crates.io/crates/ruvector-core)] - Самообучающаяся векторная база данных и когнитивный контейнер, запускающий LLM локально и масштабируемый по горизонтали.
* [RyanCodrai/turbovec](https://github.com/RyanCodrai/turbovec) [[turbovec](https://crates.io/crates/turbovec)] - Векторный индекс на базе TurboQuant, написанный на Rust с ускорением поиска SIMD и Python-биндингами
* [sabiql](https://github.com/riii111/sabiql) [[sabiql](https://crates.io/crates/sabiql)] - Быстрый TUI-клиент баз данных без драйверов, ориентированный на Vim, с безопасным редактированием и ER-диаграммами. [![CI](https://github.com/riii111/sabiql/actions/workflows/ci.yml/badge.svg)](https://github.com/riii111/sabiql/actions/workflows/ci.yml)
* [samyama-ai/samyama-graph](https://github.com/samyama-ai/samyama-graph) - Графово-векторная база данных на чистом Rust для GraphRAG, графов знаний, векторного поиска и графовой аналитики.
* [sao-coding/locus](https://github.com/sao-coding/locus) - Клиент баз данных с отрисовкой на GPU для Windows (MySQL, PostgreSQL, SQLite, Redis, Oracle, SQL Server) с потоковой выдачей результатов и режимом только для чтения в production. [![CI](https://github.com/sao-coding/locus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sao-coding/locus/actions/workflows/ci.yml)
* [seppo0010/rsedis](https://github.com/seppo0010/rsedis) - Повторная реализация Redis.
* [Skytable](https://github.com/skytable/skytable) - Многомодельная NoSQL база данных ![GitHub Workflow Status](https://img.shields.io/github/workflow/status/skytable/skytable/Tests?style=flat-square)
* [sled](https://crates.io/crates/sled) - Современная (бета) встраиваемая база данных [![Build Status](https://github.com/spacejam/sled/actions/workflows/test.yml/badge.svg)](https://github.com/spacejam/sled/actions?workflow=Rust)
* [SQLSync](https://github.com/orbitinghail/sqlsync) - Многопользовательская offline-first SQLite [![GitHub Workflow Status](https://github.com/orbitinghail/sqlsync/actions/workflows/actions.yaml/badge.svg?branch=main)](https://github.com/orbitinghail/sqlsync/actions?query=branch%3Amain)
* [SurrealDB](https://github.com/surrealdb/surrealdb) - Масштабируемая распределённая документно-графовая база данных [![Build Status](https://img.shields.io/github/workflow/status/surrealdb/surrealdb/Continuous%20integration/main)](https://github.com/surrealdb/surrealdb/actions)
* [tabularis](https://github.com/TabularisDB/tabularis) - Лёгкий инструмент управления базами данных для разработчиков, созданный на Tauri и React.
* [teaql/teaql-rs](https://github.com/teaql/teaql-rs) [[teaql-core](https://crates.io/crates/teaql-core)] - Среда выполнения, управляемая моделью, с типизированными запросами, контролируемыми мутациями и SQL-провайдерами [![CI](https://github.com/teaql/teaql-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/teaql/teaql-rs/actions/workflows/ci.yml)
* [TerminusDB](https://github.com/terminusdb/terminusdb-store) - графовая база данных и хранилище документов с открытым исходным кодом [![Build Status](https://github.com/terminusdb/terminusdb-store/actions/workflows/test.yml/badge.svg)](https://github.com/terminusdb/terminusdb-store/actions)
* [tikv](https://github.com/tikv/tikv) - Распределённая KV-база данных на Rust
* [tokio-rs/toasty](https://github.com/tokio-rs/toasty) [[toasty](https://crates.io/crates/toasty)] - Уютный и простой ORM для Rust с поддержкой SQL (SQLite, PostgreSQL, MySQL) и DynamoDB, derive-макросами, типобезопасными запросами и выбором функций под конкретную базу данных. [![Crates.io](https://img.shields.io/crates/v/toasty.svg)](https://crates.io/crates/toasty)
* [Tonbo](https://github.com/tonbo-io/tonbo) - Tonbo — встраиваемая постоянная база данных на базе Apache Arrow и Parquet [![crates.io](https://img.shields.io/crates/v/tonbo.svg)](https://crates.io/crates/tonbo)
* [TrailBase](https://github.com/trailbaseio/trailbase) - Быстрая лёгкая альтернатива FireBase в одном файле с типобезопасными API, встроенным движком V8 JS/ES6/TS, аутентификацией и админ-дашбордом [![GitHub Workflow Status](https://github.com/trailbaseio/trailbase/workflows/test/badge.svg)](https://github.com/trailbaseio/trailbase/actions?workflow=test)
* [tsink](https://github.com/cantrepro/tsink) - Встраиваемая база данных временных рядов для Rust [![crates.io](https://img.shields.io/crates/v/tsink.svg)](https://crates.io/crates/tsink)
* [Turso](https://github.com/tursodatabase/turso) - Turso Database — это SQL-база данных в рамках одного процесса, совместимая с SQLite.
* [USearch](https://github.com/unum-cloud/usearch) - Поисковый движок сходства для векторов и строк [![crates.io](https://img.shields.io/crates/v/usearch.svg)](https://crates.io/crates/usearch)
* [valentinus](https://github.com/kn0sys/valentinus) - Векторная база данных следующего поколения, построенная на биндингах LMDB [![Crates.io Version](https://img.shields.io/crates/v/valentinus)](https://crates.io/crates/valentinus)
* [VelesDB](https://github.com/cyberlife-coder/VelesDB) [[velesdb-core](https://crates.io/crates/velesdb-core)] - Встраиваемая база данных с приоритетом локальной работы, чей трёхдвижковый подход объединяет векторный поиск, свойственный граф и столбчатое хранилище за единым языком запросов (VelesQL) в одном бинарнике. Поставляется SDK агентной памяти в ядре — семантическая / эпизодическая / процедурная — с межсессионным воспоминанием `why()`, которое обходит граф, чтобы показать связанные факты, которые векторный поиск один не находит.
* [vorot93/libmdbx-rs](https://github.com/vorot93/libmdbx-rs) [[mdbx-sys](https://crates.io/crates/mdbx-sys)] - Биндинги для MDBX — «быстрой, компактной, мощной встраиваемой транзакционной базы данных ключ-значение с лицензией, допускающей свободное использование». Это форк mozilla/lmdb-rs с патчами для работы с libmdbx.
* [whispem/minikv](https://github.com/whispem/minikv) - Распределённое многопользовательское ключ-значение и объектное хранилище с консенсусом Raft, долговечностью WAL, API временных рядов, векторным поиском и эндпоинтами, совместимыми с S3. Ориентировано на production: Helm-чарт, дашборды Grafana и Python SDK. [![Build Status](https://img.shields.io/badge/build-passing-brightgreen.svg)](.github/workflows/ci.yml)
* [WooriDB](https://github.com/naomijub/wooridb) - Универсальная база данных временных рядов, вдохновлённая Crux и Datomic.
* [xerj-org/xerj](https://github.com/xerj-org/xerj) - Поисковый движок для AI-агентов в одном бинарнике: BM25, векторный и гибридный поиск через API, совместимый с Elasticsearch, со встроенным MCP-сервером

### Встроенные системы

* [embassy-rs/embassy](https://github.com/embassy-rs/embassy) [[embassy](https://crates.io/crates/embassy)] - Фреймворк следующего поколения async/await для встраиваемого Rust с HAL для STM32, nRF, RP, ESP32 и других. Включает embassy-time, embassy-net, embassy-usb и поддержку режимов пониженного энергопотребления. [![Build Status](https://github.com/embassy-rs/embassy/actions/workflows/ci.yml/badge.svg)](https://github.com/embassy-rs/embassy/actions)
* [infinition/waveshare-watch-rs](https://github.com/infinition/waveshare-watch-rs) - Прошивка умных часов на 100% Rust `no_std` для Waveshare ESP32-S3-Touch-AMOLED-2.06. Имеет дисплей QSPI 80 MHz DMA, асинхронный рантайм Embassy, событийное управление питанием с Always-On Display.
* [rmk](https://github.com/rmk-rs/rmk) - Функциональная прошивка клавиатуры.
* [rtic-rs/rtic](https://github.com/rtic-rs/rtic) [[rtic](https://crates.io/crates/rtic)] - Фреймворк конкурентности на прерываниях в реальном времени для создания встраиваемых реалтайм-систем.
* [uefi-rs](https://github.com/rust-osdev/uefi-rs) - Обёртка на Rust для Unified Extensible Firmware Interface. Этот crate упрощает разработку программного обеспечения на Rust с безопасными, удобными и быстрыми абстракциями над функциональностью UEFI.

### Эмуляторы

См. также [crate с ключевым словом 'emulator'](https://crates.io/keywords/emulator).

* CHIP-8
  * [ColinEberhardt/wasm-rust-chip8](https://github.com/ColinEberhardt/wasm-rust-chip8) - Эмулятор CHIP-8 на WebAssembly.
  * [starrhorne/chip8-rust](https://github.com/starrhorne/chip8-rust) - эмулятор chip8
* Commodore 64
  * [kondrak/rust64](https://github.com/kondrak/rust64) - Эмулятор Commodore 64
* Flash Player
  * [Ruffle](https://github.com/ruffle-rs/ruffle) - Ruffle — эмулятор Adobe Flash Player. Ruffle нацелен как на десктоп, так и на веб с использованием WebAssembly. [![CI](https://github.com/ruffle-rs/ruffle/actions/workflows/test_rust.yml/badge.svg)](https://github.com/ruffle-rs/ruffle/actions/workflows/test_rust.yml)[![CI](https://github.com/ruffle-rs/ruffle/actions/workflows/test_web.yml/badge.svg)](https://github.com/ruffle-rs/ruffle/actions/workflows/test_web.yml)
* Gameboy
  * [dquigles/terminal_gameboy](https://github.com/dquigles/terminal_gameboy) [[terminal_gameboy](https://crates.io/crates/terminal_gameboy)] - Эмулятор Game Boy и Game Boy Color, работающий в терминале, с отрисовкой в ASCII, блоками Unicode и звуком
  * [Gekkio/mooneye-gb](https://github.com/Gekkio/mooneye-gb) - Исследовательский проект и эмулятор Game Boy
  * [joamag/boytacean](https://github.com/joamag/boytacean) - Эмулятор GameBoy Color, работающий в вебе на WebAssembly.
  * [libraries/gameboy](https://github.com/libraries/gameboy) - Полнофункциональный кроссплатформенный эмулятор GameBoy. Мальчики навсегда!
  * [mvdnes/rboy](https://github.com/mvdnes/rboy) - Эмулятор Gameboy
* Gameboy Advance
  * [michelhe/rustboyadvance-ng](https://github.com/michelhe/rustboyadvance-ng) - RustboyAdvance-ng — эмулятор Gameboy Advance с поддержкой десктопа, Android и [WebAssembly](https://michelhe.github.io/rustboyadvance-ng/). [![build badge](https://github.com/michelhe/rustboyadvance-ng/actions/workflows/deploy.yml/badge.svg)](https://github.com/michelhe/rustboyadvance-ng/actions?query=workflow%3ADeploy)
* GameMaker
  * [OpenGMK](https://github.com/OpenGMK/OpenGMK) - OpenGMK — современная переработка проприетарных движков GameMaker Classic: полный sourceport раннера, декомпилятор, фреймворк TASing и библиотеки для самостоятельной работы с игровыми данными.
* IBM PC
  * [MartyPC](https://github.com/dbalsom/martypc) - Эмулятор IBM PC/XT на Rust.
* Intel 8080 CPU
  * [mohanson/i8080](https://github.com/mohanson/i8080) - Эмулятор процессора Intel 8080
* iOS
  * [touchHLE](https://github.com/touchHLE/touchHLE) - Высокоуровневый эмулятор приложений iPhone OS
* iPod
  * [clicky](https://github.com/daniel5151/clicky) - Эмулятор iPod с колёсиком clickwheel (в разработке)
* NES
  * [koute/pinky](https://github.com/koute/pinky) - Эмулятор NES
  * [pcwalton/sprocketnes](https://github.com/pcwalton/sprocketnes) - Эмулятор NES
* Nintendo 64
  * [gopher64](https://github.com/gopher64/gopher64) - Эмулятор N64 на Rust
* Nintendo DS
  * [dust](https://github.com/kelpsyberry/dust) - Эмулятор Nintendo DS
* PlayStation 4
  * [Obliteration](https://github.com/obhq/obliteration) - Экспериментальный эмулятор PS4 для Windows, macOS и Linux [![CI](https://github.com/obhq/obliteration/actions/workflows/main.yml/badge.svg)](https://github.com/obhq/obliteration/actions/workflows/main.yml)
* Shockwave Player
  * [DirPlayer](https://github.com/igorlira/dirplayer-rs) - Совместимый с вебом эмулятор Shockwave Player на Rust
* ZX Spectrum
  * [rustzx/rustzx](https://github.com/rustzx/rustzx) - [![RustZX CI](https://github.com/rustzx/rustzx/actions/workflows/ci.yml/badge.svg)](https://github.com/rustzx/rustzx/actions/workflows/ci.yml)

### Файловые менеджеры

* [broot](https://github.com/Canop/broot) - Новый способ просмотра и навигации по деревьям каталогов (получить обзор каталога, даже очень большого; найти каталог и перейти в него через `cd`; не терять из виду иерархию файлов во время поиска; работать с файлами, ...), подробнее: [dystroy.org/broot](https://dystroy.org/broot/) [![Latest Version](https://img.shields.io/crates/v/broot.svg)](https://crates.io/crates/broot)
* [elio-fm/elio](https://github.com/elio-fm/elio) [[elio](https://crates.io/crates/elio)] - Терминальный файловый менеджер «всё включено» с богатыми предпросмотрами, массовыми действиями и поддержкой корзины.
* [FileSSH](https://github.com/JayanAXHF/FileSSH) - Быстрый и удобный TUI для управления файлами на удалённом сервере: быстрое создание SSH-сессий, редактирование файлов на месте и многое другое! ![crates.io](https://img.shields.io/crates/v/filessh)
* [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) - Файловый менеджер для Windows, который никогда не подвисает, с отрисовкой на GPU через GPUI
* [joshuto](https://github.com/kamiyaa/joshuto) - Терминальный файловый менеджер в стиле ranger
* [Koimsurai/Arke](https://github.com/Koimsurai/Arke) - Проводник для Windows, который никогда не подвисает, с отрисовкой на GPU через GPUI [![CI](https://github.com/Koimsurai/Arke/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Koimsurai/Arke/actions/workflows/ci.yml)
* [moyangzhan/mango-finder](https://github.com/moyangzhan/mango-finder) - Поиск файлов с помощью естественного языка
* [pikeru](https://github.com/dvhar/pikeru) - Выбор файлов для Linux с хорошими миниатюрами и поиском
* [spacedriveapp/spacedrive](https://github.com/spacedriveapp/spacedrive) - Файловый менеджер, построенный на виртуальной распределённой файловой системе.
* [Squirreljetpack/fist](https://github.com/Squirreljetpack/fist) [[fist](https://crates.io/crates/fist)] - Универсальный TUI-файловый менеджер и фреймворк с продуманным модульным дизайном: композиционные представления, действия с областью видимости по условиям, очередь задач и умное распределение файлов.
* [WizenPainter/shuffle](https://github.com/WizenPainter/shuffle) - Файловый менеджер для macOS с вкладками, раздельными панелями и нечёткой палитрой команд, с отрисовкой на GPU через GPUI
* [xplr](https://github.com/sayanarijit/xplr) - Легко модифицируемый, минималистичный и быстрый TUI-проводник по файлам
* [yazi](https://github.com/sxyazi/yazi) - Очень быстрый терминальный файловый менеджер на основе асинхронного I/O.

### Финансы

См. также приложения для [платежей](#платежи).

* [Ashutosh0x/rust-finance](https://github.com/Ashutosh0x/rust-finance) - AI-терминал для торговли с приёмом данных с нескольких бирж, исполнением сделок, риск-моделями и TUI-дашбордом.
* [klirr](https://github.com/Sajjon/klirr) [[klirr](https://crates.io/crates/klirr)] - Умный FOSS без обслуживания, генерирующий красивые счета за услуги и расходы.
* [longbridge/longbridge-terminal](https://github.com/longbridge/longbridge-terminal) - CLI для Longbridge Securities, ориентированный на AI: котировки в реальном времени, портфель, торговля на рынках HK/US/A-share/SG.
* [makeev/alphai-tui](https://github.com/makeev/alphai-tui) [[alphai-tui](https://crates.io/crates/alphai-tui)] - Терминальный фондовый дашборд с котировками и графиками без API-ключей, настроением новостей, инсайдерскими сделками по SEC Form 4 и отчётами о прибылях. ![CI](https://github.com/makeev/alphai-tui/actions/workflows/ci.yml/badge.svg?branch=main)
* [nautechsystems/nautilus_trader](https://github.com/nautechsystems/nautilus_trader) - Высокопроизводительная платформа алгоритмической торговли уровня production, написанная на Rust и Python.
* [tackler](https://github.com/tackler-ng/tackler) [[tackler](https://crates.io/crates/tackler)] - Быстрый надёжный бухгалтерский движок с нативной поддержкой GIT SCM для учёта в виде обычного текста [![CI Badge](https://github.com/tackler-ng/tackler/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/tackler-ng/tackler/blob/main/.github/workflows/ci.yml)
* [tarkah/tickrs](https://github.com/tarkah/tickrs) - Данные биржевых тикеров в реальном времени в вашем терминале
* [tradoor-terminal/tradoor](https://github.com/tradoor-terminal/tradoor) - Торговый терминал для криптовалют в браузере: свечные графики, TPO и footprint-графики, DOM, ликвидации и торговый журнал — отрисовываются движком на Rust в WebAssembly ![CI](https://github.com/tradoor-terminal/tradoor/actions/workflows/ci.yml/badge.svg?branch=main)
* [wealthfolio/wealthfolio](https://github.com/wealthfolio/wealthfolio) - Красивый приватный персональный трекер финансов с приоритетом локальной работы: инвестиции, чистые активы, расходы и симуляции.

### Игры

См. также [Games Made With Piston](https://github.com/PistonDevelopers/piston/wiki/Games-Made-With-Piston).

* [1homsi/thehumanbox](https://github.com/1homsi/thehumanbox) - Браузерная цивилизационная песочница, в которой племена изобретают собственные языки, культуры и верования, скомпилированная в WebAssembly
* [arisqz/PS5-GameLauncher](https://github.com/arisqz/PS5-GameLauncher) - Игровой лаунчер в стиле PS5 с приоритетом геймпада, объединяющий Steam, Epic Games, Xbox, Ubisoft Connect и 9 эмуляторов, с трофеями и внутриигровым оверлеем
* [buxx/OpenCombat](https://github.com/buxx/OpenCombat) - Тактическая игра про Вторую мировую войну в реальном времени
* [chess-tui](https://github.com/thomas-mauran/chess-tui) - Реализация шахмат в TUI ♟️
* [citybound](https://github.com/citybound/citybound) - Городской симулятор, которого вы заслуживаете
* [cristicbz/rust-doom](https://github.com/cristicbz/rust-doom) - Рендерер для Doom, может со временем стать играбельной игрой
* [doukutsu-rs](https://github.com/doukutsu-rs/doukutsu-rs) - Повторная реализация движка Cave Story с некоторыми улучшениями.
* [garkimasera/gaia-maker](https://github.com/garkimasera/gaia-maker) - Игра-симулятор планеты и терраформинга
* [garkimasera/rusted-ruins](https://github.com/garkimasera/rusted-ruins) - Расширяемая игра-roguelike с открытым миром и пиксельной графикой
* [GitType](https://github.com/unhappychoice/gittype) - CLI-игра в набор кода, превращающая ваш исходный код в задания на печатание
* [gorilla-devs/ferium](https://github.com/gorilla-devs/ferium) - Ferium — быстрая и функциональная CLI-программа для загрузки и обновления модов Minecraft из Modrinth, CurseForge и GitHub Releases, а также модпаков из Modrinth и CurseForge ![ferium build](https://github.com/gorilla-devs/ferium/actions/workflows/build.yml/badge.svg?branch=main)
* [HactarCE/Hyperspeedcube](https://github.com/HactarCE/Hyperspeedcube) - Современный, удобный для новичков симулятор кубиков Рубика 3D и 4D с настраиваемым управлением мышью и клавиатурой и продвинутыми функциями для спидсолвинга
* [kent-tokyo/sekirei](https://github.com/kent-tokyo/sekirei) [[sekirei-core](https://crates.io/crates/sekirei-core)] - Движок сёги (японских шахмат) на безопасном Rust, с командным интерфейсом USI, оценкой NNUE и сборкой WebAssembly [![CI](https://github.com/kent-tokyo/sekirei/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/kent-tokyo/sekirei/actions/workflows/ci.yml)
* [lifthrasiir/angolmois-rust](https://github.com/lifthrasiir/angolmois-rust) - Минималистичная музыкальная видеоигра с поддержкой формата BMS
* [louis-e/arnis](https://github.com/louis-e/arnis) - Генерация миров Minecraft Java/Bedrock из реальной географии с использованием данных OpenStreetMap и высот [![CI](https://github.com/louis-e/arnis/actions/workflows/ci-build.yml/badge.svg)](https://github.com/louis-e/arnis/actions)
* [maras-archive/rsnake](https://github.com/maras-archive/rsnake) - Змейка.
* [mcthesw/game-save-manager](https://github.com/mcthesw/game-save-manager) - Удобный инструмент для управления сохранениями игр [![build badge](https://github.com/mcthesw/game-save-manager/actions/workflows/tauri.yml/badge.svg)](https://github.com/mcthesw/game-save-manager/actions/workflows/tauri.yml)
* [mtkennerly/ludusavi](https://github.com/mtkennerly/ludusavi) - Инструмент резервного копирования сохранений PC-игр [![build badge](https://img.shields.io/github/actions/workflow/status/mtkennerly/ludusavi/main.yaml?logo=github)](https://github.com/mtkennerly/ludusavi/actions/workflows/main.yaml) [![crate](https://img.shields.io/crates/v/ludusavi?logo=rust)](https://crates.io/crates/ludusavi)
* [ozkriff/zemeroth](https://github.com/ozkriff/zemeroth) - Небольшая пошаговая 2D-стратегия на гексагональном поле
* [RafaelGoulartB/Heronite](https://github.com/RafaelGoulartB/Heronite) - Нативный игровой лаунчер для Linux и Windows на GPUI: Steam, Epic Games, GOG, Amazon Games, эмуляторы и многое другое в одной библиотеке, со статистикой времени игры и режимом консоли [![build badge](https://github.com/RafaelGoulartB/Heronite/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/RafaelGoulartB/Heronite/actions/workflows/ci.yml)
* [rhex](https://github.com/dpc/rhex) - гексагональный ASCII roguelike
* [rsaarelm/magog](https://github.com/rsaarelm/magog) - Игра в жанре roguelike.
* [rustcraft-dev/rustcraft](https://github.com/rustcraft-dev/rustcraft) - Воксельная песочница на Bevy: выживание, космические путешествия, моды на WebAssembly и мультиплеер [![build badge](https://github.com/rustcraft-dev/rustcraft/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/rustcraft-dev/rustcraft/actions/workflows/check.yml)
* [SoftbearStudios/mk48](https://github.com/SoftbearStudios/mk48) - Mk48.io — это онлайн-мультиплеерная игра в морские бои
* [Strophox/tetro-tui](https://github.com/Strophox/tetro-tui) [[tetro-tui](https://crates.io/crates/tetro-tui)] - Кроссплатформенная терминальная игра, в которой тетромино падают и складываются.
* [swatteau/sokoban-rs](https://github.com/swatteau/sokoban-rs) - Реализация Сокобан
* [thetawavegame/thetawave-legacy](https://github.com/thetawavegame/thetawave-legacy) - Космический шутер, который стремится стать точкой входа для новых разработчиков игр, желающих внести свой первый вклад. ![build badge](https://github.com/thetawavegame/thetawave-legacy/actions/workflows/ci.yml/badge.svg?branch=master)
* [Thinkofname/rust-quake](https://github.com/Thinkofname/rust-quake) - Рендерер карт Quake.
* [topheman/snake-pipe-rust](https://github.com/topheman/snake-pipe-rust) - Змейка в терминале на основе stdin/stdout (+tcp и доменные сокеты unix) [![crates.io](https://img.shields.io/crates/v/snakepipe.svg)](https://crates.io/crates/snakepipe)
* [ttyperacer/terminal-typeracer](https://gitlab.com/ttyperacer/terminal-typeracer) - Одиночная игра-тест на скорость печати, написанная для терминала
* [usagi/cities_heightfield_from_gsi](https://github.com/usagi/cities_heightfield_from_gsi) [[cities_heightfield_from_gsi](https://crates.io/crates/cities_heightfield_from_gsi)] - Генерация карт высот рельефа для Cities: Skylines I & II из реальных данных высот GSI/GSJ JGD2024, с 3D-предпросмотром и батиметрией рек и озёр [![CI](https://github.com/usagi/cities_heightfield_from_gsi/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/usagi/cities_heightfield_from_gsi/actions/workflows/ci.yml)
* [Veloren](https://gitlab.com/veloren/veloren) - Открытая по миру мультиплеерная воксельная RPG с открытым исходным кодом, в настоящее время в стадии alpha-разработки [![build badge](https://gitlab.com/veloren/veloren/badges/master/pipeline.svg)](https://gitlab.com/veloren/veloren/-/pipelines)
* [zipxing/rust_pixel](https://github.com/zipxing/rust_pixel) [[rust_pixel](https://crates.io/crates/rust_pixel)] - Движок 2D-игр в пиксельной графике и инструменты быстрого прототипирования с поддержкой как текстового, так и графического режимов отрисовки.
* [Zone of Control](https://github.com/ozkriff/zoc) - Пошаговая стратегия на гексагональном поле

### Графика

* [aliumutidiz/frame-rust](https://github.com/aliumutidiz/frame-rust) - Движок живых обоев для Windows 10/11, написанный на Rust (wgpu/DX12), с поддержкой 2D/3D-сцен Wallpaper Engine, Live2D, видео, веб-страниц и приложений в качестве обоев. [![CI](https://github.com/aliumutidiz/frame-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/aliumutidiz/frame-rust/actions/workflows/ci.yml)
* [daugf2527/maiyulao-cad](https://github.com/daugf2527/maiyulao-cad) - MCP-сервер и CLI на чистом Rust, позволяющие AI-агентам читать, чертить, редактировать и измерять чертежи DWG/DXF без AutoCAD или ODA; подсчёт объёмов, аудит чертежей и экспорт в векторный PDF.
* [dps/rust-raytracer](https://github.com/dps/rust-raytracer) - Реализация очень простого трассировщика лучей на основе книги Ray Tracing in One Weekend Питера Ширли.
* [flxzt/rnote](https://github.com/flxzt/rnote) - Эскизы и рукописные заметки.
* [hridaya423/kelvin](https://github.com/hridaya423/kelvin) - Бесплатный набор инструментов для проектирования PCB с открытым исходным кодом (GPL-3.0), переписанный на Rust: открывает и сохраняет проекты KiCad 10 в одном окне wgpu, со встроенным нативным автороутером и опциональным MCP-сервером.
* [ivanceras/svgbob](https://github.com/ivanceras/svgbob) - преобразует ASCII-диаграммы в SVG-графику
* [jangtrinh/design-os-studio](https://github.com/jangtrinh/design-os-studio) - GPU-ускоренная студия дизайна интерфейсов, которая локально открывает и сохраняет файлы .fig и передает открытый файл программным агентам через MCP-сервер.
* [Limeth/euclider](https://github.com/Limeth/euclider) - Реалтайм-трассировщик лучей 4D на CPU
* [linebender/resvg](https://github.com/linebender/resvg) - Библиотека для отрисовки SVG.
* [monfa-red/lini](https://github.com/monfa-red/lini) [[lini](https://crates.io/crates/lini)] - Небольшой язык для любых фигур — диаграмм, графиков, последовательностей, схем, технических чертежей, — компилирующий обычный текст в SVG с настраиваемыми темами [![CI](https://github.com/monfa-red/lini/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/monfa-red/lini/actions/workflows/ci.yml)
* [museslabs/phonto](https://github.com/museslabs/phonto) - GPU-ускоренная программа живых обоев для Wayland и macOS, написанная на Rust.
* [rodrigorc/papercraft](https://github.com/rodrigorc/papercraft) - Инструмент для развертки 3D-моделей и изготовления их из бумаги ножницами и клеем.
* [rustq/vue-skia](https://github.com/rustq/vue-skia) - Библиотека рендеринга 2D-графики для Vue на базе Skia. Использует программную растеризацию на Rust для отрисовки.
* [storytold/artcraft](https://github.com/storytold/artcraft) - AI-IDE и платформа материальных вычислений для лепки сцен, видео и изображений, как из пластилина.
* [storytold/cadcraft](https://github.com/storytold/cadcraft) - Чистая реимплементация Autodesk AutoCAD с открытым исходным кодом, написанная на чистом Rust.
* [TobiasGrothmann/plottery](https://github.com/TobiasGrothmann/plottery) [[plottery_lib](https://crates.io/crates/plottery_lib)] - Генеративный художественный движок для ручных плоттеров с настольным редактором для живой настройки параметров.
* [turnage/valora](https://crates.io/crates/valora) - Библиотека генеративного искусства
* [Twinklebear/tray_rust](https://github.com/Twinklebear/tray_rust) - Трассировщик лучей
* [wahn/rs_pbrt](https://github.com/wahn/rs_pbrt) - Реализация, соответствующая C++-коду книги PBRT (3-е издание).

### Обработка изображений

* [Darkly](https://github.com/darkly-art/darkly) - Энтропический редактор для цифровых художников и живописцев.
* [Graphite](https://github.com/GraphiteEditor/Graphite) - Векторный графический редактор.
* [heydeer/slimdeer](https://github.com/heydeer/slimdeer) - Сжимающий PNG с потерями инструмент с автоматическим подбором перцептуального качества, доступный в виде CLI на Rust и приложения WebAssembly. [![CI](https://github.com/heydeer/slimdeer/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/heydeer/slimdeer/actions/workflows/ci.yml)
* [Hugo-Dz/spritefusion-sprite-normals](https://github.com/Hugo-Dz/spritefusion-sprite-normals) - CLI и инструмент на WebAssembly, генерирующий карты нормалей из пиксельных спрайтов и анимаций (MIT).
* [Imager](https://github.com/imager-io/imager) - Автоматическая оптимизация изображений.
* [oxipng](https://github.com/oxipng/oxipng) [[oxipng](https://crates.io/crates/oxipng)] - Многопоточный оптимизатор PNG, написанный на Rust. [![Build Status](https://github.com/oxipng/oxipng/workflows/oxipng/badge.svg)](https://github.com/oxipng/oxipng/actions?query=branch%3Amaster) [![Version](https://img.shields.io/crates/v/oxipng.svg)](https://crates.io/crates/oxipng)
* [skymanbp/autoshade](https://github.com/skymanbp/autoshade) - AI-ассистированная обработка RAW-фотографий: модель зрения предлагает рецепт обработки, а детерминированный движок рендерит его в XMP-сайдкар, совместимый с Lightroom. [![build](https://github.com/skymanbp/autoshade/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/skymanbp/autoshade/actions/workflows/build.yml)
* [sorairolake/favico](https://github.com/sorairolake/favico) [[favico](https://crates.io/crates/favico)] - Утилита для создания favicon [![CI](https://github.com/sorairolake/favico/actions/workflows/CI.yaml/badge.svg?branch=develop)](https://github.com/sorairolake/favico/actions/workflows/CI.yaml)
* [Sprite Fusion Pixel Snapper](https://github.com/Hugo-Dz/spritefusion-pixel-snapper) - CLI и инструмент на WebAssembly для очистки сгенерированного ИИ пиксель-арта до пиксельно точных спрайтов (MIT).
* [storytold/lightcraft](https://github.com/storytold/lightcraft) - Чистая реимплементация Adobe Lightroom на чистом Rust с открытым исходным кодом.
* [storytold/vectorcraft](https://github.com/storytold/vectorcraft) - Чистая реимплементация Adobe Illustrator на чистом Rust с открытым исходным кодом.
* [visioncortex/vtracer](https://github.com/visioncortex/vtracer) [[vtracer](https://crates.io/crates/vtracer)] - Конвертер растровой графики в векторную (jpg/png в svg).
* [yurijmikhalevich/rclip](https://github.com/yurijmikhalevich/rclip) - Поиск по папкам изображений по их содержимому — с помощью естественного языка или примера изображения, — локально из терминала. [![validate](https://github.com/yurijmikhalevich/rclip/actions/workflows/validate.yaml/badge.svg?branch=main)](https://github.com/yurijmikhalevich/rclip/actions/workflows/validate.yaml)

### Промышленная автоматизация

* [cerulion-inc/cerulion](https://github.com/cerulion-inc/cerulion) [[cerulion_cli](https://crates.io/crates/cerulion_cli)] - Среда выполнения роботов с разделяемой памятью без копирования (zero-copy) и планировщиком, учитывающим графы. Записывает запуск и повторно выполняет поддерживаемые нативные записи на новом коде, возвращая код выхода для CI. [![CI](https://github.com/cerulion-inc/cerulion/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/cerulion-inc/cerulion/actions/workflows/ci.yml)
* [dora-rs/dora](https://github.com/dora-rs/dora) [[dora-cli](https://crates.io/crates/dora-cli)] - Быстрый и простой dataflow-ориентированный фреймворк для создания робототехнических и multi-AI приложений с API на Python, Rust и C/C++ [![CI](https://github.com/dora-rs/dora/workflows/CI/badge.svg)](https://github.com/dora-rs/dora/actions)
* [locka99/opcua](https://github.com/locka99/opcua) - Библиотека [OPC UA](https://opcfoundation.org/about/opc-technologies/opc-ua/).
* [nilres/OpenECraft](https://github.com/nilres/OpenECraft) - Электрический CAE-редактор: ориентированные на устройства схемы, живые отчёты и раскладка панели в 3D, с командной строкой и MCP-сервером; нативная и WebAssembly-версии на egui
* [slowtec/tokio-modbus](https://github.com/slowtec/tokio-modbus) - Библиотека [modbus](https://www.modbus.org) на основе [tokio](https://tokio.rs).

### Очереди сообщений

* [Rmqtt](https://github.com/rmqtt/rmqtt) - MQTT-сервер/брокер MQTT — масштабируемый распределённый MQTT-брокер сообщений для IoT в эпоху 5G.
* [RobustMQ](https://github.com/robustmq/robustmq) - Облачная конвергентная очередь сообщений нового поколения.
* [Rocketmq-Rust](https://github.com/mxsm/rocketmq-rust) - 🚀Apache RocketMQ, собранная на Rust🦀. Быстрее, безопаснее и с меньшим потреблением памяти.

### MLOps

* [api7/aisix](https://github.com/api7/aisix) - Открытый AI-шлюз для LLM и AI-агентов: одно OpenAI-совместимое API и нативный Anthropic Messages API перед OpenAI, Anthropic, Gemini, Bedrock, Azure OpenAI и другими OpenAI-совместимыми эндпоинтами, с MCP- и A2A-шлюзами, семантической маршрутизацией, guardrails и семантическим кэшированием. [![CI](https://github.com/api7/aisix/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/api7/aisix/actions/workflows/ci.yml)
* [BerriAI/litellm](https://github.com/BerriAI/litellm) - AI-шлюз с открытым исходным кодом (MIT) на Rust-ядре и Python SDK, объединяющий 140+ LLM-провайдеров с маршрутизацией, failover, бюджетами виртуальных ключей, guardrails и MCP-шлюзом.
* [cocoindex](https://github.com/cocoindex-io/cocoindex) - ETL-фреймворк для построения свежего контекста для AI-агентов с инкрементальной обработкой
* [dfbustosus/llmrace](https://github.com/dfbustosus/llmrace) [[llmrace](https://crates.io/crates/llmrace)] - Сравнение 26+ облачных и локальных LLM-провайдеров напрямую по латентности, TTFT, goodput и $/проходу с CI-гейтами регрессии по t-критерию Уэлша, живым TUI, локальной веб-студией и MCP stdio-сервером. [![CI](https://github.com/dfbustosus/llmrace/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/dfbustosus/llmrace/actions/workflows/ci.yml)
* [logicplanes/kaeso](https://github.com/logicplanes/kaeso) [[kaeso-kpp](https://crates.io/crates/kaeso-kpp)] - Самостоятельно размещаемый AI-шлюз с API, совместимыми с OpenAI и Anthropic, SSO, бюджетами и журналами запросов [![CI](https://github.com/logicplanes/kaeso/actions/workflows/ci.yml/badge.svg?branch=dev)](https://github.com/logicplanes/kaeso/actions/workflows/ci.yml)
* [respanai/respan-gateway](https://github.com/respanai/respan-gateway) [[respan-gateway](https://crates.io/crates/respan-gateway)] - LLM-шлюз, позволяющий SDK OpenAI, Anthropic и Gemini вызывать любую модель за счёт преобразования между их API (чат, инструменты, медиа, голос в реальном времени), с маршрутизацией, failover, MCP-циклом инструментов и агрегатором, а также веб-интерфейсом. [![CI](https://github.com/respanai/respan-gateway/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/respanai/respan-gateway/actions/workflows/ci.yml)
* [Uteke](https://github.com/codecoradev/uteke) - Движок семантической памяти для AI-агентов с приоритетом локальной работы. Один бинарник, нулевые зависимости, нативная поддержка MCP. [![CI](https://img.shields.io/github/actions/workflow/status/codecoradev/uteke/ci.yml?branch=develop)](https://github.com/codecoradev/uteke/actions/workflows/ci.yml)
* [vayungodara/cliproxy-rs](https://github.com/vayungodara/cliproxy-rs) [[cliproxy](https://crates.io/crates/cliproxy)] - Локальный прокси, объединяющий DeepSeek, GLM, Kimi, OpenRouter и другие OpenAI-совместимые провайдеры под одним эндпоинтом для Codex CLI и Claude Code, с преобразованием между API Responses, Chat Completions и Anthropic Messages и failover по ключам. Порт CLIProxyAPI на Rust. [![CI](https://github.com/vayungodara/cliproxy-rs/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/vayungodara/cliproxy-rs/actions/workflows/ci.yml)

### Наблюдаемость

* [avito-tech/bioyino](https://github.com/avito-tech/bioyino) - Высокопроизводительный масштабируемый сервер, совместимый со StatsD.
* [esrlabs/chipmunk](https://github.com/esrlabs/chipmunk) - Нативное настольное приложение на egui для анализа огромных лог-файлов и потоков. Имеет систему плагинов на WebAssembly и поддержку автомобильных форматов. [![Chipmunk CI](https://github.com/esrlabs/chipmunk/actions/workflows/lint_master.yml/badge.svg)](https://github.com/esrlabs/chipmunk/actions/workflows/lint_master.yml)
* [madesroches/micromegas](https://github.com/madesroches/micromegas) [[micromegas](https://crates.io/crates/micromegas)] - Бэкенд наблюдаемости для логов, метрик и трассировок с инструментарием Rust с низкими накладными расходами. Хранит телеметрию в Parquet на объектном хранилище и запрашивает её с помощью SQL. [![Rust](https://github.com/madesroches/micromegas/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/madesroches/micromegas/actions/workflows/rust.yml)
* [MegaAntiCheat/client-backend](https://github.com/MegaAntiCheat/client-backend) - Клиентское приложение для [MAC](https://github.com/MegaAntiCheat).
* [openobserve](https://github.com/openobserve/openobserve) - В 10 раз проще, в 140 раз дешевле по хранению, высокая производительность, масштаб в петабайты — альтернатива Elasticsearch/Splunk/Datadog.
* [OpenTelemetry](https://crates.io/crates/opentelemetry) - OpenTelemetry предоставляет единый набор API, библиотек, агентов и сервисов-коллекторов для сбора распределённых трассировок и метрик из вашего приложения. Анализируйте их с помощью Prometheus, Jaeger и других инструментов наблюдаемости. [![GitHub Actions CI](https://github.com/open-telemetry/opentelemetry-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/open-telemetry/opentelemetry-rust/actions/workflows/ci.yml)
* [parseablehq/parseable](https://github.com/parseablehq/parseable) - Единая платформа наблюдаемости, ориентированная на AI, для сбора и анализа логов, метрик, трассировок и событий.
* [Quickwit-oss/quickwit](https://github.com/quickwit-oss/quickwit) - Облачный и очень экономичный поисковый движок для управления логами. [![CI](https://github.com/quickwit-oss/quickwit/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/quickwit-oss/quickwit/actions?query=workflow%3ACI)
* [rustrak/rustrak](https://github.com/rustrak/rustrak) - Ультралёгкий сервер отслеживания ошибок, совместимый с SDK Sentry.
* [Scaphandre](https://github.com/hubblo-org/scaphandre) - Агент мониторинга энергопотребления для отслеживания потребления хоста и каждого сервиса и проектирования более экологичных систем и приложений. Разработан для работы с любым набором инструментов мониторинга (уже поддерживает prometheus, warp10, riemann...).
* [uptimepage/uptimepage](https://github.com/uptimepage/uptimepage) - Мониторинг доступности с публичными страницами состояния и автоматическими инцидентами, с REST API и провайдером Terraform. [![CI](https://github.com/uptimepage/uptimepage/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/uptimepage/uptimepage/actions/workflows/ci.yml)
* [vectordotdev/vector](https://github.com/vectordotdev/vector) - Высокопроизводительный маршрутизатор журналов, метрик и событий.

### Операционные системы

См. также [сравнение операционных систем, написанных на Rust](https://github.com/flosse/rust-os-comparison).

* [0x59616e/SteinsOS](https://github.com/0x59616e/SteinsOS) - ОС для архитектуры armv8-a.
* [Andy-Python-Programmer/aero](https://github.com/Andy-Python-Programmer/aero) - Современная unix-подобная операционная система с монолитным ядром.
* [asterinas/asterinas](https://github.com/asterinas/asterinas) - Безопасное, быстрое и универсальное ядро ОС, предоставляющее ABI, совместимое с Linux.
* [DragonOS-Community/DragonOS](https://github.com/DragonOS-Community/DragonOS) - Операционная система с собственным ядром, написанным с нуля, и совместимостью с Linux.
* [hexagonal-sun/moss-kernel](https://github.com/hexagonal-sun/moss-kernel) - Unix-подобное ядро, совместимое с Linux, написанное на Rust и ассемблере Aarch64.
* [koibtw/highlightos](https://github.com/koibtw/highlightos) - Ядро ОС для x86_64, написанное на Rust и ассемблере.
* [NON-OS/microkernel](https://github.com/NON-OS/microkernel) - Микроядро на основе возможностей (capability), размещаемое в RAM, где каждая программа — подписанный капсула, который должен доказать себя, прежде чем ядро его запустит, а драйверы работают в пользовательском пространстве.
* [redox-os/redox](https://gitlab.redox-os.org/redox-os/redox) - Unix-подобная универсальная операционная система на основе микроядра с упором на безопасность, стабильность, производительность, корректность, простоту и прагматизм, претендующая на полноценную альтернативу Linux и BSD.
* [thepowersgang/rust_os](https://github.com/thepowersgang/rust_os) - Ядро ОС, написанное на rust. Не POSIX
* [theseus-os/Theseus](https://github.com/theseus-os/Theseus) - ОС, написанная с нуля на безопасном языке, с единым адресным пространством и одним уровнем привилегий - [![build badge](https://img.shields.io/github/workflow/status/theseus-os/Theseus/Documentation?label=docs%20build)](https://www.theseus-os.com/Theseus/book/index.html)
* [tock/tock](https://github.com/tock/tock) - Безопасная встраиваемая операционная система для микроконтроллеров на базе Cortex-M
* [vinc/moros](https://github.com/vinc/moros) - Хобби-операционная система с текстовым интерфейсом для компьютеров с архитектурой x86-64 и BIOS.

### Менеджеры пакетов

* [helsing-ai/buffrs](https://github.com/helsing-ai/buffrs) [[buffrs](https://crates.io/crates/buffrs)] - Современный менеджер пакетов для protocol buffers и архитектур gRPC.
* [pkgforge/soar](https://github.com/pkgforge/soar) [[soar-cli](https://crates.io/crates/soar-cli)] - Менеджер пакетов, не привязанный к дистрибутиву, для портативных пакетов, AppImages и статических бинарников [![CI](https://github.com/pkgforge/soar/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/pkgforge/soar/actions/workflows/ci.yaml)
* [pkgx](https://github.com/pkgxdev/pkgx) - Запускайте что угодно. Композируемый менеджер пакетов, делающий всю экосистему open source доступной вашим скриптам.
* [rebos](https://crates.io/crates/rebos) - Декларативный способ автоматизации управления пакетами на любом linux-дистрибутиве [![crate](https://img.shields.io/crates/v/rebos?logo=rust)](https://crates.io/crates/rebos)
* [rustyardorg/rustyard](https://github.com/rustyardorg/rustyard) - Магазин приложений и менеджер пакетов для приложений на Rust на Windows, macOS и Linux. Находит альтернативы на Rust для уже используемых вами программ и устанавливает их с проверкой контрольных сумм — из настольного приложения, CLI или MCP-сервера [![CI](https://github.com/rustyardorg/rustyard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rustyardorg/rustyard/actions/workflows/ci.yml)

### Платежи

* [hyperswitch](https://github.com/juspay/hyperswitch) - Оркестратор платежей с открытым исходным кодом, позволяющий подключаться к нескольким платёжным процессорам и легко маршрутизировать платёжный трафик — всё через одну интеграцию API ![GitHub last commit](https://img.shields.io/github/last-commit/juspay/hyperswitch?style=flat-square)

### Продуктивность

* [0xdea/jiggy](https://github.com/0xdea/jiggy) [[jiggy](https://crates.io/crates/jiggy)] - Минималистичный кроссплатформенный mouse jiggler, написанный на Rust [![build](https://github.com/0xdea/jiggy/actions/workflows/build.yml/badge.svg)](https://github.com/0xdea/jiggy/actions/workflows/build.yml)
* [0xTaoZ/onebrain-rooms](https://github.com/0xTaoZ/onebrain-rooms) - Нативное рабочее пространство для macOS (Tauri + Rust), где Claude Code, Codex и Gemini CLI работают вместе в одном групповом чате с общей памятью Markdown на git, курсорами чтения для каждого агента и откатом файлов через git для каждого запуска.
* [aannoo/hcom](https://github.com/aannoo/hcom) - Позволяет AI-агентам обмениваться сообщениями, следить друг за другом и запускать друг друга через терминалы (Claude Code, Gemini CLI, Codex, OpenCode). Обёртка PTY на Rust с отслеживанием экрана, TUI (ratatui) и бинарником демона-клиента; Python-хуки и API [![CI](https://github.com/aannoo/hcom/actions/workflows/ci.yml/badge.svg)](https://github.com/aannoo/hcom/actions/workflows/ci.yml)
* [agent-of-empires](https://github.com/agent-of-empires/agent-of-empires) - TUI/CLI для управления несколькими сессиями AI-агентов для программирования с помощью tmux, git worktrees и изоляции в Docker [![CI](https://github.com/agent-of-empires/agent-of-empires/actions/workflows/ci.yml/badge.svg)](https://github.com/agent-of-empires/agent-of-empires/actions)
* [aichat](https://github.com/sigoden/aichat) - Универсальный CLI-инструмент для LLM с Shell Assistant, Chat-REPL, RAG, AI-инструментами и агентами, с доступом к OpenAI, Claude, Gemini, Ollama, Groq и другим.
* [akitaonrails/ai-memory](https://github.com/akitaonrails/ai-memory) - Долговременная память для AI-агентов для программирования: wiki на Markdown, хранимая в git, с автоматическим сохранением контекста, передачей данных между агентами и самостоятельно размещаемым MCP-сервером. [![CI](https://github.com/akitaonrails/ai-memory/actions/workflows/ci.yml/badge.svg)](https://github.com/akitaonrails/ai-memory/actions/workflows/ci.yml)
* [akitaonrails/ai-usagebar](https://github.com/akitaonrails/ai-usagebar) [[ai-usagebar](https://crates.io/crates/ai-usagebar)] - Виджет Waybar, нативная панель Omarchy Quattro и TUI с вкладками для отслеживания расхода лимитов AI-планов в Claude, Codex/ChatGPT, GitHub Copilot, Z.AI (GLM), OpenRouter и других. [![CI](https://github.com/akitaonrails/ai-usagebar/actions/workflows/ci.yml/badge.svg)](https://github.com/akitaonrails/ai-usagebar/actions/workflows/ci.yml)
* [alex09x/kyb](https://github.com/alex09x/kyb) [[knowyourbusiness](https://crates.io/crates/knowyourbusiness)] - Общая память для парка AI-агентов для программирования: база знаний на Git с задачами, инцидентами и гибридным поиском через CLI, HTTP API и MCP [![CI](https://github.com/alex09x/kyb/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alex09x/kyb/actions/workflows/ci.yml)
* [AlexsJones/llmfit](https://github.com/AlexsJones/llmfit) [[llmfit](https://crates.io/crates/llmfit)] - Терминальный инструмент, подбирающий LLM-модели под ОЗУ, CPU и GPU вашей системы. Интерактивный TUI с определением оборудования, многомерной оценкой (качество/скорость/подгонка/контекст), лидербордом сообщества и поддержкой Ollama, llama.cpp, MLX, vLLM и других. [![CI](https://github.com/AlexsJones/llmfit/actions/workflows/ci.yml/badge.svg)](https://github.com/AlexsJones/llmfit/actions/workflows/ci.yml)
* [AlexsJones/llmserve](https://github.com/AlexsJones/llmserve) [[llmserve](https://crates.io/crates/llmserve)] - Интерактивный TUI для раздачи локальных LLM-моделей с автоматически определяемыми бэкендами (llama-server, KoboldCpp, LocalAI, MLX, Ollama, vLLM, LM Studio). Навигация по дереву исходников, пресеты для каждого бэкенда, живые логи и поддержка vision-моделей. [![CI](https://github.com/AlexsJones/llmserve/actions/workflows/ci.yml/badge.svg)](https://github.com/AlexsJones/llmserve/actions/workflows/ci.yml)
* [alphaXiv/OpenResearch](https://github.com/alphaXiv/OpenResearch) - Рабочее пространство с приоритетом локальной работы для параллельного запуска research-агентов с Claude Code, Codex, OpenCode или Cursor, с воспроизводимым отслеживанием экспериментов. [![CI](https://github.com/alphaXiv/OpenResearch/actions/workflows/ci.yml/badge.svg)](https://github.com/alphaXiv/OpenResearch/actions/workflows/ci.yml)
* [anomalyco/darkline](https://github.com/anomalyco/darkline) - Локальный PDF-просмотрщик, редактор, CLI и MCP-сервер для настольных систем и WebAssembly, с аннотациями, формами, OCR, необратимым редактированием и подписью PAdES. [![CI](https://github.com/anomalyco/darkline/actions/workflows/ci.yml/badge.svg?branch=dev)](https://github.com/anomalyco/darkline/actions/workflows/ci.yml)
* [antiburn/antiburn](https://github.com/antiburn/antiburn) - Локальное настольное приложение (Tauri), проверяющее сессии AI-агентов для программирования на типичные причины сжигания токенов: слишком глубокие сессии, избыточно мощные подагенты, сломанное кэширование и неиспользуемые MCP-серверы, навыки и инструменты. Поддерживает Claude Code, Codex, Cursor, Copilot, Pi и другие [![CI](https://github.com/antiburn/antiburn/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/antiburn/antiburn/actions/workflows/ci.yml)
* [ast-grep](https://github.com/ast-grep/ast-grep) - CLI-инструмент для структурного поиска по коду, линтинга и переписывания.
* [Bartib](https://github.com/nikolassv/bartib) [[Bartib](https://crates.io/crates/bartib)] - Простой трекер времени для командной строки [![Tests](https://github.com/nikolassv/bartib/actions/workflows/test.yml/badge.svg?branch=master)](https://github.com/nikolassv/bartib/actions/workflows/test.yml)
* [Beetroot](https://github.com/mnardit/beetroot-releases) - Менеджер буфера обмена для Windows с AI-преобразованиями, OCR и нечётким поиском.
* [bitrouter/bitrouter](https://github.com/bitrouter/bitrouter) [[bitrouter](https://crates.io/crates/bitrouter)] - LLM-роутер, ориентированный на агентов: оптимизирует вашего агента при каждом запуске без изменений в harness, делая каждый вызов модели надёжным, отслеживаемым, безопасным и экономичным. Маршрутизирует через OpenAI, Anthropic, Google, OpenRouter, Bedrock, GitHub Copilot и другие по одному локальному эндпоинту, с MCP-шлюзом, интеграцией ACP, guardrails, наблюдаемостью и failover между несколькими аккаунтами.
* [burakdede/aisw](https://github.com/burakdede/aisw) [[aisw](https://crates.io/crates/aisw)] - Переключайте аккаунты Claude Code, Codex CLI, Gemini CLI и Antigravity CLI с именованными профилями, общим контекстом между инструментами и защитой аккаунта для каждого репозитория [![CI](https://github.com/burakdede/aisw/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/burakdede/aisw/actions/workflows/ci.yml)
* [ChrisVip001/Jeeves](https://github.com/ChrisVip001/Jeeves) - Движок агентов с открытым исходным кодом для передовых LLM: два продукта на одном движке на Rust — Studio для проектов и документов и Jeeves Personal для предпочтений и обязательств. Движок обрабатывает согласования, паузу/возобновление, квитанции о доставке и проверку. [![CI](https://github.com/ChrisVip001/Jeeves/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ChrisVip001/Jeeves/actions/workflows/ci.yml)
* [codewhale-hq/Codewhale](https://github.com/codewhale-hq/Codewhale) [[deepseek-tui-cli](https://crates.io/crates/deepseek-tui-cli)] - Терминальный агент для программирования для DeepSeek V4 с потоковыми блоками рассуждений, локальным редактированием рабочей области, автоматическим выбором модели, поддержкой MCP и TUI на ratatui. [![CI](https://github.com/codewhale-hq/Codewhale/actions/workflows/ci.yml/badge.svg)](https://github.com/codewhale-hq/Codewhale/actions/workflows/ci.yml)
* [CookCLI](https://github.com/cooklang/CookCLI) - Менеджер рецептов для командной строки с веб-сервером, списками покупок и планированием меню.
* [emanuele-em/kanzo](https://github.com/emanuele-em/kanzo) [[kanzo](https://crates.io/crates/kanzo)] - Самостоятельно размещаемая канбан-доска для людей и агентов для программирования: веб-доска и MCP-сервер в одном бинарнике, данные в локальной папке SQLite [![CI](https://github.com/emanuele-em/kanzo/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/emanuele-em/kanzo/actions/workflows/ci.yml)
* [espanso](https://github.com/espanso/espanso) - Кроссплатформенный расширитель текста (Text Expander). [![CI](https://github.com/espanso/espanso/actions/workflows/ci.yml/badge.svg?branch=dev&event=push)](https://github.com/espanso/espanso/actions/workflows/ci.yml)
* [eureka](https://crates.io/crates/eureka) - CLI-инструмент для ввода и хранения ваших идей, не выходя из терминала
* [farion1231/cc-switch](https://github.com/farion1231/cc-switch) - Всё в одном: GUI-помощник и менеджер профилей для Claude Code, Codex и Gemini CLI.
* [fkiene/llmtrim](https://github.com/fkiene/llmtrim) [[llmtrim](https://crates.io/crates/llmtrim)] - Локальный прокси, сжимающий запросы к LLM API, чтобы сократить количество входных и выходных токенов без изменения ответов. Располагается между AI-инструментами и провайдером через HTTPS_PROXY; работает с Claude Code, Codex и другими. [![CI](https://github.com/fkiene/llmtrim/actions/workflows/ci.yml/badge.svg)](https://github.com/fkiene/llmtrim/actions/workflows/ci.yml)
* [flusterIO/fluster](https://github.com/flusterIO/fluster) - Универсальное приложение для заметок, созданное для студентов и специалистов в STEM. [![publish](https://github.com/flusterIO/fluster/actions/workflows/release_rust.yml/badge.svg)](https://github.com/flusterIO/fluster/actions/workflows/release_rust.yml)
* [Furtherance](https://github.com/unobserved-io/Furtherance) - Приложение для учёта времени, созданное на GTK4
* [futuregene/future-os](https://github.com/futuregene/future-os) - Один AI-агент везде: единый бэкенд на Rust gRPC управляет терминальным UI, настольным и мобильными приложениями, CLI и IM-ботами с одинаковыми сессиями, памятью и навыками. Инструменты с подтверждением и доверительным подходом, 3800+ моделей и цикл control plane для запусков длиной 24+ часа. [![build](https://github.com/futuregene/future-os/actions/workflows/ci.yml/badge.svg)](https://github.com/futuregene/future-os/actions/workflows/ci.yml)
* [glimpse-hq/Glimpse](https://github.com/glimpse-hq/Glimpse) - Локальная голосовая диктовка и расшифровка встреч для macOS и Windows, созданная на Tauri. Распознавание речи и разметка спикеров выполняются на вашем компьютере.
* [graves/awful_aj](https://github.com/graves/awful_aj) [[awful_aj](https://crates.io/crates/awful_aj)] - CLI для работы с API, совместимыми с OpenAI, YAML-шаблоны для промпт-инжиниринга и встроенная векторная база данных для долговременной памяти.
* [graykode/abtop](https://github.com/graykode/abtop) [[abtop](https://crates.io/crates/abtop)] - Терминальный TUI для мониторинга сессий AI-агентов для программирования (Claude Code, Codex CLI, OpenCode). Отслеживает использование токенов, % окна контекста, лимиты частоты, дочерние процессы и осиротевшие порты. Имеет интеграцию с tmux, 12 тем, включая варианты для дальтоников, и кроссплатформенную поддержку. [![CI](https://github.com/graykode/abtop/actions/workflows/ci.yml/badge.svg)](https://github.com/graykode/abtop/actions/workflows/ci.yml)
* [hAcKlyc/MyAgents](https://github.com/hAcKlyc/MyAgents) - Локальный AI-помощник и настольный верстак для нескольких harness (Tauri 2 + Rust, Apache-2.0) для macOS и Windows с Claude Agent SDK, Codex, DeepSeek Harness, инструментами MCP, планированием Command Detector без токенов и объединёнными каналами десктопа и IM. [![Test](https://github.com/hAcKlyc/MyAgents/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/hAcKlyc/MyAgents/actions/workflows/test.yml)
* [herdrdev/herdr](https://github.com/herdrdev/herdr) - Мультиплексор терминала, разработанный для AI-агентов для программирования. Запускайте нескольких агентов в одном терминале с реальными терминальными представлениями, определением состояния агента (заблокирован/работает/готово), рабочими областями, вкладками и постоянными сессиями. Один бинарник на Rust с поддержкой отключения и переподключения.
* [iBz-04/gloamy](https://github.com/iBz-04/gloamy) [[gloamy](https://crates.io/crates/gloamy)] - Среда выполнения автономных агентов с приоритетом Rust для сценариев CLI, каналов, шлюза и работы с оборудованием.
* [illacloud/illa](https://github.com/illacloud/illa) - Конструктор внутренних инструментов с низким кодом.
* [iwe-org/iwe](https://github.com/iwe-org/iwe) [[iwe](https://crates.io/crates/iwe)] - Инструмент управления знаниями на основе markdown с LSP-сервером и CLI [![Build Status](https://github.com/iwe-org/iwe/actions/workflows/rust.yml/badge.svg)](https://github.com/iwe-org/iwe/actions/workflows/rust.yml)
* [jchultarsky/mirador](https://github.com/jchultarsky/mirador) [[mirador](https://crates.io/crates/mirador)] - Спокойная персональная панель для терминала: часы, календарь и расписание, погода, задачи, заметки, рынки и системные метрики в реальном времени в настраиваемой сетке [![CI](https://github.com/jchultarsky/mirador/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/jchultarsky/mirador/actions/workflows/ci.yml)
* [kanban-rs/kanban](https://github.com/kanban-rs/kanban) [[kanban-tui](https://crates.io/crates/kanban-tui)] - Инструмент управления проектами в терминале, вдохновлённый lazygit [![CI](https://github.com/kanban-rs/kanban/actions/workflows/ci.yml/badge.svg)](https://github.com/kanban-rs/kanban/actions/workflows/ci.yml)
* [koruworks/mono](https://github.com/koruworks/mono) - Koru — бесплатное рабочее пространство с открытым исходным кодом для заметок, документов и AI. Нативное настольное приложение для Windows, macOS и Linux, построенное на Loro CRDT и iroh, с бесплатной синхронизацией peer-to-peer со сквозным шифрованием [![CI](https://github.com/koruworks/mono/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/koruworks/mono/actions/workflows/ci.yml)
* [kruseio/hygg](https://github.com/kruseio/hygg) [[hygg](https://crates.io/crates/hygg)] - 📚 Упрощаем чтение. Минималистичный документ-ридер в TUI в стиле Vim.
* [leepokai/Codync](https://github.com/leepokai/Codync) - Хост, запускающий Claude Code, Codex, Gemini и другие ACP-агенты для программирования в виде постоянных ботов, которым вы пишете с iPhone, настольного приложения или терминального UI (ratatui) [![build badge](https://github.com/leepokai/Codync/actions/workflows/host.yml/badge.svg?branch=main)](https://github.com/leepokai/Codync/actions/workflows/host.yml)
* [LLAP](https://github.com/lldap/lldap) - Упрощённый интерфейс LDAP для аутентификации.
* [lockbook/lockbook](https://github.com/lockbook/lockbook) [[lb-rs](https://crates.io/crates/lb-rs)] - Совместные сквозно-шифруемые заметки, документы и рисунки с нативными кроссплатформенными клиентами на общем ядре на Rust и сервером, который можно размещать самостоятельно. [![Integration](https://github.com/lockbook/lockbook/actions/workflows/integration.yml/badge.svg?branch=master)](https://github.com/lockbook/lockbook/actions/workflows/integration.yml)
* [madebyzan/knovum](https://github.com/madebyzan/knovum) - Локальное AI-рабочее пространство для знаний, превращающее разрозненные заметки, PDF и записи в связанные знания, ответы со ссылками и готовые работы. Построено на ядре на Rust с настольной оболочкой Tauri 2.
* [mag123c/toktrack](https://github.com/mag123c/toktrack) - Быстрый TUI/CLI для отслеживания использования и стоимости токенов в AI-CLI для программирования (Claude Code, Codex, Gemini CLI и другие) с постоянным кэшем, переживающим удаление данных CLI. [![CI](https://github.com/mag123c/toktrack/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mag123c/toktrack/actions/workflows/ci.yml)
* [max-sixty/worktrunk](https://github.com/max-sixty/worktrunk) [[worktrunk](https://crates.io/crates/worktrunk)] - CLI для управления git worktree, разработанный для параллельного запуска AI-агентов, с хуками, сообщениями коммитов от LLM и сценариями слияния [![CI](https://img.shields.io/github/actions/workflow/status/max-sixty/worktrunk/ci.yaml?branch=main&logo=github)](https://github.com/max-sixty/worktrunk/actions?query=branch%3Amain+workflow%3Aci)
* [mioclip/mioclip](https://github.com/mioclip/mioclip) - Нативная панель выделения для Windows, переносящая рабочий процесс PopClip: интерфейс на Direct2D (без Electron), расширения, совместимые с PopClip, встроенный QuickJS и декларативные правила захвата. [![CI](https://github.com/mioclip/mioclip/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mioclip/mioclip/actions/workflows/ci.yml)
* [morganlinton/Albatross](https://github.com/morganlinton/Albatross) [[albatross-cli](https://crates.io/crates/albatross-cli)] - Терминальный AI-агент для программирования с прозрачной маршрутизацией по нескольким моделям между локальными (Ollama, LM Studio, MLX, llama.cpp) и облачными бэкендами, отображением стоимости каждого хода, настоящим undo и проверяемыми квитанциями маршрутизации. [![CI](https://github.com/morganlinton/Albatross/actions/workflows/ci.yml/badge.svg)](https://github.com/morganlinton/Albatross/actions/workflows/ci.yml)
* [murray17/rovai-ai](https://github.com/murray17/rovai-ai) - Настольное и веб-рабочее пространство для команд агентов для программирования с ядром на Rust для координации задач, отслеживания выполнения и совместной памяти. [![Full check](https://github.com/murray17/rovai-ai/actions/workflows/full-check.yml/badge.svg?branch=main)](https://github.com/murray17/rovai-ai/actions/workflows/full-check.yml)
* [muvon/octomind](https://github.com/muvon/octomind) - CLI среды выполнения AI-агентов с открытым исходным кодом: 48+ специализированных агентов, MCP-хост с динамической регистрацией серверов, поддержка нескольких провайдеров (13+ LLM) и адаптивное сжатие контекста для сессий длиной 4+ часа.
* [naxhq/NexQ](https://github.com/naxhq/NexQ) - Живая расшифровка обеих сторон звонка с ответами из ваших заметок, для Windows, macOS и Linux. [![CI](https://github.com/naxhq/NexQ/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/naxhq/NexQ/actions/workflows/ci.yml)
* [NeuralNomadsAI/CodeNomad](https://github.com/NeuralNomadsAI/CodeNomad) - Нативный клиент на Rust для OpenCode V2, созданный с помощью Rune. Запускайте параллельные сессии программирования в git worktree, просматривайте диффы и управляйте сессиями с телефона. [![Develop Pre-Release](https://github.com/NeuralNomadsAI/CodeNomad/actions/workflows/dev-release.yml/badge.svg?branch=dev)](https://github.com/NeuralNomadsAI/CodeNomad/actions/workflows/dev-release.yml)
* [nxtg-ai/forge-orchestrator](https://github.com/nxtg-ai/forge-orchestrator) [[forge-orchestrator](https://crates.io/crates/forge-orchestrator)] - Доска задач, блокировки файлов и база знаний с поиском для Claude Code на общих репозиториях, с Codex CLI и Antigravity CLI в качестве исполнителей задач; один бинарник со stdio MCP-сервером [![CI](https://github.com/nxtg-ai/forge-orchestrator/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nxtg-ai/forge-orchestrator/actions/workflows/ci.yml)
* [ParthJadhav/Verve](https://github.com/ParthJadhav/Verve) - Лаунчер для macOS для поиска приложений, файлов и папок и вычисления выражений.
* [pier-cli/pier](https://github.com/pier-cli/pier) - Центральный репозиторий для управления всеми вашими однострочниками, скриптами, инструментами и CLI (добавление, поиск метаданных и т. п.)
* [raine/aven](https://github.com/raine/aven) [[aven](https://crates.io/crates/aven)] - Локальный менеджер задач для продвинутых пользователей и агентов, с управляемым с клавиатуры TUI и CLI, ориентированным на агентов [![CI](https://github.com/raine/aven/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/raine/aven/actions/workflows/ci.yml)
* [raine/workmux](https://github.com/raine/workmux) [[workmux](https://crates.io/crates/workmux)] - git worktrees + окна tmux для бесшовной параллельной разработки [![CI](https://github.com/raine/workmux/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/raine/workmux/actions/workflows/ci.yml)
* [rtk-ai/rtk](https://github.com/rtk-ai/rtk) - Высокопроизводительный CLI-прокси, сокращающий потребление токенов в LLM на 60–90% для AI-ассистентов для программирования. Фильтрует и сжимает вывод команд для Claude Code, Copilot, Cursor, Gemini CLI, Codex и других. [![CI](https://github.com/rtk-ai/rtk/workflows/Security%20Check/badge.svg)](https://github.com/rtk-ai/rtk/actions)
* [runxhq/runx](https://github.com/runxhq/runx) - Локальная среда выполнения навыков агентов с явными полномочиями, доступом через CLI и MCP и проверяемыми квитанциями выполнения. [![CI](https://github.com/runxhq/runx/actions/workflows/ci.yml/badge.svg)](https://github.com/runxhq/runx/actions/workflows/ci.yml)
* [screenpipe](https://github.com/screenpipe/screenpipe) - Круглосуточная локальная запись экрана и микрофона с AI. Создавайте AI-приложения с полным контекстом. Работает с Ollama.
* [ShadoySV/work-break](https://github.com/ShadoySV/work-break) [[work-break](https://crates.io/crates/work-break)] - Балансировщик времени работы и отдыха с учётом текущей и дневной нагрузки [![Build](https://github.com/ShadoySV/work-break/actions/workflows/release.yml/badge.svg)](https://github.com/ShadoySV/work-break/actions/workflows/release.yml)
* [Skykeep](https://github.com/YashwanthKamireddi/Skykeep) - iCloud Notes, Reminders, Calendar, Contacts, Drive и Photos в виде настольных приложений для Linux и Windows, хранимые в локальной библиотеке, работающей офлайн [![CI](https://github.com/YashwanthKamireddi/Skykeep/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/YashwanthKamireddi/Skykeep/actions/workflows/ci.yml)
* [socai-io/socai](https://github.com/socai-io/socai) - Социальный исследовательский агент, переиспользующий авторизованный Chrome для поиска и чтения постов, комментариев, профилей и поддерживаемых медиа в Instagram, TikTok, LinkedIn, X, Xiaohongshu и Douyin.
* [stevyhacker/LokalBot](https://github.com/stevyhacker/LokalBot) - Приватные локальные заметки о встречах (без бота), диктовка, автодополнение, вспоминание экрана и read-only MCP-сервер — в нативном настольном приложении на Rust + GPUI для Linux и Windows. [![Linux & Windows](https://github.com/stevyhacker/LokalBot/actions/workflows/linux-windows.yml/badge.svg?branch=master)](https://github.com/stevyhacker/LokalBot/actions/workflows/linux-windows.yml)
* [sunerpy/voltip](https://github.com/sunerpy/voltip) - Голосовая диктовка по нажатию для Windows, macOS, Linux и Android с распознаванием речи на устройстве (Qwen3-ASR, SenseVoice) или у облачных провайдеров, созданная на Tauri [![CI](https://github.com/sunerpy/voltip/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sunerpy/voltip/actions/workflows/ci.yml)
* [tambourine-voice](https://github.com/kstonekuan/tambourine-voice) - персональный голосовой AI-интерфейс для любого приложения — настраиваемая диктовка, позволяющая выбирать собственные модели и промпты, созданная на Rust.
* [tassiovirginio/try-rs](https://github.com/tassiovirginio/try-rs) [[try-rs](https://crates.io/crates/try-rs)] - CLI-менеджер рабочих пространств с TUI для организации и навигации по временным экспериментам.
* [thClaws/thClaws](https://github.com/thClaws/thClaws) - Нативное рабочее пространство AI-агентов на Rust с поддержкой нескольких LLM-провайдеров, системой навыков, MCP-серверами, базами знаний и оркестрацией агентов. Имеет настольный GUI, CLI REPL и неинтерактивные режимы. [![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/thClaws/thClaws)
* [ThinkWatchProject/ThinkWatch-Lite](https://github.com/ThinkWatchProject/ThinkWatch-Lite) - Настольное приложение (Tauri), запускающее локальный шлюз для Claude Code, Codex и других AI-клиентов для программирования: переключение апстримов без изменения конфигурации клиента, преобразование между API Anthropic, OpenAI и Gemini, запись стоимости каждого запроса и сокрытие API-ключей до отправки запросов. [![CI](https://github.com/ThinkWatchProject/ThinkWatch-Lite/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ThinkWatchProject/ThinkWatch-Lite/actions/workflows/ci.yml)
* [tinyhumansai/opencompany](https://github.com/tinyhumansai/opencompany) - Среда выполнения с открытым исходным кодом, собирающая AI-агентов в работающую компанию: общая доска задач, передачи между агентами, человеческие согласования, запланированные и DAG-сценарии. Работает на любой модели, которую вы привносите, самостоятельно размещается с Docker. [![License](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](https://github.com/tinyhumansai/opencompany)
* [tinyhumansai/openhuman](https://github.com/tinyhumansai/openhuman) - Агентный помощник с открытым исходным кодом, с настольным UI, 118+ интеграциями OAuth, локальным деревом памяти, wiki, совместимым с Obsidian, нативным голосом и сжатием TokenJuice. Создан на Tauri и Rust для персонального AI с упором на конфиденциальность.
* [tover0314-w/opentypeless](https://github.com/tover0314-w/opentypeless) - Кроссплатформенное приложение голосового ввода с помощью AI, созданное на Tauri и Rust.
* [Tuxedo](https://github.com/webstonehq/tuxedo) - Быстрый терминальный интерфейс для todo.txt, управляемый с клавиатуры.
* [tw93/Pake](https://github.com/tw93/Pake) - Превращайте любую веб-страницу в настольное приложение одной командой с помощью Rust и Tauri. Лёгкое, быстрое, поддерживает macOS, Windows и Linux.
* [VisiGrid/VisiGrid](https://github.com/VisiGrid/VisiGrid) - Нативная электронная таблица, оформленная как редактор кода, построенная на GPUI, WASM и безголовом CLI-движке.
* [xingkongliang/skills-manager](https://github.com/xingkongliang/skills-manager) - Лёгкое настольное приложение для управления, синхронизации и организации навыков AI-агентов в 15+ инструментах для программирования (Cursor, Claude Code, Codex, Copilot и др.) на Tauri 2 с бэкендом на Rust и поддержкой резервного копирования в Git.
* [Xoshbin/asyar](https://github.com/Xoshbin/asyar) - Сила Raycast. Скорость Alfred. Конфиденциальность по замыслу. [![CodeQL](https://github.com/Xoshbin/asyar/actions/workflows/github-code-scanning/codeql/badge.svg?branch=main)](https://github.com/Xoshbin/asyar/actions/workflows/github-code-scanning/codeql)
* [y0sif/whisrs](https://github.com/y0sif/whisrs) [[whisrs](https://crates.io/crates/whisrs)] - Голосовая диктовка для настольного Linux: говорите — и текст появляется у курсора в любом приложении на Wayland или X11, плюс чтение вслух и голосовые команды к LLM. Работает на облачных бэкендах или полностью офлайн через whisper.cpp [![CI](https://github.com/y0sif/whisrs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/y0sif/whisrs/actions/workflows/ci.yml)
* [yashs662/rust_kanban](https://github.com/yashs662/rust_kanban) [[rust-kanban](https://crates.io/crates/rust-kanban)] [![Build](https://github.com/yashs662/rust_kanban/actions/workflows/build.yml/badge.svg)](https://github.com/yashs662/rust_kanban/releases) - Приложение Kanban для терминала
* [yicheng47/runner](https://github.com/yicheng47/runner) - Нативное настольное приложение на GPUI для macOS и Windows, где CLI-агенты для программирования, такие как Claude Code, Codex, Copilot CLI и pi, совместно работают над одной задачей как экипаж, и каждый сохраняет свой TUI в реальном терминале. [![CI](https://github.com/yicheng47/runner/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/yicheng47/runner/actions/workflows/ci.yaml)
* [Zackriya-Solutions/meetily](https://github.com/Zackriya-Solutions/meetily) - Приватный AI-помощник для встреч, который полностью на вашем локальном компьютере записывает, расшифровывает и суммирует встречи. Живая расшифровка моделями Whisper/Parakeet, саммари на основе AI и поддержка нескольких AI-провайдеров (Ollama, Claude, Groq, OpenAI)
* [zhixuli0406/DuDuClaw](https://github.com/zhixuli0406/DuDuClaw) - Самостоятельно размещаемая платформа, запускающая AI-CLI для программирования (Claude Code, Codex, Antigravity) в качестве AI-сотрудников в LINE, Telegram, Discord, Slack и ещё 7 чат-приложениях, с проверкой результатов, журналом расходов, локальной памятью и отдельным MCP-сервером памяти [![CI](https://github.com/zhixuli0406/DuDuClaw/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/zhixuli0406/DuDuClaw/actions/workflows/ci.yml)

### Маршрутизирующие протоколы

* [Holo](https://github.com/holo-routing/holo) - Holo — набор маршрутизирующих протоколов, рассчитанный на поддержку сетей большого масштаба и сценариев автоматизации
* [RustyBGP](https://github.com/osrg/rustybgp) - BGP

### Средства безопасности

* [0xdea/augur](https://github.com/0xdea/augur) [[augur](https://crates.io/crates/augur)] - Ассистент по обратному инжинирингу, извлекающий строки и связанный псевдокод из бинарного файла [![build](https://github.com/0xdea/augur/actions/workflows/build.yml/badge.svg)](https://github.com/0xdea/augur/actions/workflows/build.yml)
* [0xdea/haruspex](https://github.com/0xdea/haruspex) [[haruspex](https://crates.io/crates/haruspex)] - Ассистент по исследованию уязвимостей, извлекающий псевдокод из декомпилятора IDA Hex-Rays [![build](https://github.com/0xdea/haruspex/actions/workflows/build.yml/badge.svg)](https://github.com/0xdea/haruspex/actions/workflows/build.yml)
* [0xdea/oneiromancer](https://github.com/0xdea/oneiromancer) [[oneiromancer](https://crates.io/crates/oneiromancer)] - Ассистент по обратному инжинирингу, использующий локально запущенную LLM для помощи в анализе исходного кода [![build](https://github.com/0xdea/oneiromancer/actions/workflows/build.yml/badge.svg)](https://github.com/0xdea/oneiromancer/actions/workflows/build.yml)
* [0xdea/rhabdomancer](https://github.com/0xdea/rhabdomancer) [[rhabdomancer](https://crates.io/crates/rhabdomancer)] - Ассистент по исследованию уязвимостей, находящий все вызовы потенциально небезопасных API-функций в бинарном файле [![build](https://github.com/0xdea/rhabdomancer/actions/workflows/build.yml/badge.svg)](https://github.com/0xdea/rhabdomancer/actions/workflows/build.yml)
* [AdGuardian-Term](https://github.com/Lissy93/AdGuardian-Term) [[adguardian](https://crates.io/crates/adguardian)] - Мониторинг трафика и статистика в реальном времени в терминале для вашего экземпляра AdGuard Home
* [AFLplusplus/LibAFL](https://github.com/AFLplusplus/LibAFL) - Продвинутая библиотека для фаззинга — собирайте свой фаззер из блоков в Rust! Масштабируется на ядра и машины. Для Windows, Android, MacOS, Linux, no_std и т.д. [![build and test](https://github.com/AFLplusplus/LibAFL/actions/workflows/build_and_test.yml/badge.svg)](https://github.com/AFLplusplus/LibAFL/actions/workflows/build_and_test.yml)
* [arp-scan-rs](https://github.com/kongbytes/arp-scan-rs) - Минималистичный инструмент ARP-сканирования для быстрой проверки локальной сети
* [biandratti/huginn-net](https://github.com/biandratti/huginn-net) - Многопротокольное пассивное определение сетевых отпечатков, сочетающее анализ p0f TCP и JA4 TLS для идентификации ОС и приложений [![CI](https://github.com/biandratti/huginn-net/actions/workflows/ci.yml/badge.svg)](https://github.com/biandratti/huginn-net/actions/workflows/ci.yml)
* [cargo-audit](https://crates.io/crates/cargo-audit) - Аудит Cargo.lock на наличие crate с уязвимостями безопасности
* [cargo-auditable](https://crates.io/crates/cargo-auditable) - Делает продакшн-бинарники Rust пригодными для аудита
* [cargo-crev](https://crates.io/crates/cargo-crev) - Криптографически проверяемая система ревью кода для менеджера пакетов cargo.
* [cargo-deny](https://crates.io/crates/cargo-deny) - Плагин Cargo, помогающий управлять большими графами зависимостей
* [Cherrybomb](https://github.com/blst-security/cherrybomb) - Покончите с недоделанными спецификациями API с помощью CLI-инструмента, который помогает избежать неопределённого поведения пользователя, проверяя ваши спецификации API.
* [clickswave/crossfyre-toolchain](https://github.com/clickswave/crossfyre-toolchain) - Движки разведки и сканирования уязвимостей для поддоменов, портов, обнаружения контента, отпечатков и шаблонов, совместимых с nuclei [![CI](https://github.com/clickswave/crossfyre-toolchain/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/clickswave/crossfyre-toolchain/actions/workflows/ci.yml)
* [Corgea/Sighthound](https://github.com/Corgea/Sighthound) - Статический сканер уязвимостей на основе tree-sitter с сопоставлением шаблонов и анализом потока заражения для Python, JavaScript, TypeScript, Java, PHP, C#, Go и Ruby [![CI](https://github.com/Corgea/Sighthound/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Corgea/Sighthound/actions/workflows/ci.yml)
* [cotp](https://github.com/replydev/cotp) - Надёжное шифрованное консольное приложение-аутентификатор TOTP/HOTP с функцией импорта.
* [domcyrus/rustnet](https://github.com/domcyrus/rustnet) - Кроссплатформенный TUI для сетевого мониторинга с идентификацией процессов через eBPF/PKTAP и глубокой инспекцией пакетов [![build badge](https://img.shields.io/github/actions/workflow/status/domcyrus/rustnet/rust.yml?logo=github)](https://github.com/domcyrus/rustnet/actions/workflows/rust.yml) [![crate](https://img.shields.io/crates/v/rustnet-monitor?logo=rust)](https://crates.io/crates/rustnet-monitor)
* [EFForg/rayhunter](https://github.com/EFForg/rayhunter) - Инструмент обнаружения IMSI-перехватчиков, рассчитанный на работу на оборудовании мобильного хотспота и помогающий выявить возможную слежку в сотовой сети (Stingray/имитаторы вышек) [![Tests](https://github.com/EFForg/rayhunter/actions/workflows/main.yml/badge.svg)](https://github.com/EFForg/rayhunter/actions/workflows/main.yml)
* [endoze/nysm](https://github.com/endoze/nysm) [[nysm](https://crates.io/crates/nysm)] - Консольный инструмент для управления секретами в AWS Secrets Manager, Google Cloud Secret Manager, Doppler и GitHub Actions с редактированием их в вашем редакторе в виде JSON, YAML или обычного текста [![CI](https://github.com/endoze/nysm/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/endoze/nysm/actions/workflows/ci.yml)
* [endoze/street-cred](https://github.com/endoze/street-cred) [[street-cred](https://crates.io/crates/street-cred)] - Консольный инструмент и библиотека для управления зашифрованными файлами секретов ваших приложений [![CI](https://github.com/endoze/street-cred/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/endoze/street-cred/actions/workflows/ci.yml)
* [entropic-security/xgadget](https://github.com/entropic-security/xgadget) [[xgadget](https://crates.io/crates/xgadget)] - Быстрый параллельный поиск ROP/JOP-гаджетов для разных вариантов бинарников [![GitHub Actions](https://github.com/entropic-security/xgadget/workflows/test/badge.svg)](https://github.com/entropic-security/xgadget/actions)
* [epi052/feroxbuster](https://github.com/epi052/feroxbuster) - Простой, быстрый рекурсивный инструмент обнаружения контента.
* [erkamyaman/safe-anything](https://github.com/erkamyaman/safe-anything) [[safe-anything](https://crates.io/crates/safe-anything)] - Сканер безопасности для кода, утёкших секретов, конфигурации и зафиксированных зависимостей на девяти языках, с MCP-сервером для агентов-программистов. [![build badge](https://github.com/erkamyaman/safe-anything/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/erkamyaman/safe-anything/actions/workflows/ci.yml)
* [getprovenant/provenant](https://github.com/getprovenant/provenant) [[provenant-cli](https://crates.io/crates/provenant-cli)] - Быстрый сканер лицензий, авторских прав, пакетов и SBOM, формирующий CycloneDX и SPDX с полным замкнутым инвентарём зависимостей; статический и офлайновый. [![CI](https://github.com/getprovenant/provenant/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/getprovenant/provenant/actions/workflows/check.yml)
* [greekr4/rever-browser](https://github.com/greekr4/rever-browser) - Настольный браузер на Servo и GPUI, который записывает и отображает API, вызываемые веб-сайтом, с агентами, проверяющими ваш собственный сайт на дыры в безопасности [![CI](https://github.com/greekr4/rever-browser/actions/workflows/rust-ci.yml/badge.svg?branch=main)](https://github.com/greekr4/rever-browser/actions/workflows/rust-ci.yml)
* [icedracon/adhammer](https://github.com/icedracon/adhammer) [[adhammer](https://crates.io/crates/adhammer)] - Оценка безопасности Active Directory: сбор данных по LDAP, анализ путей атак Tier-0 и отчёты с доказательствами; построено на собственных протокольных crate [![CI](https://github.com/icedracon/adhammer/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/icedracon/adhammer/actions/workflows/ci.yml)
* [InnerWarden/inner-warden](https://github.com/InnerWarden/inner-warden) - Средство ограничения во время выполнения для AI-агентов-программистов: проверяет команды оболочки и вызовы MCP/инструментов, которые пытается запустить агент, и отвечает «разрешить», «на проверку» или «запретить» через хуки Claude Code, Codex, Gemini CLI, OpenClaw и Hermes и локальный MCP-прокси [![CI](https://github.com/InnerWarden/inner-warden/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/InnerWarden/inner-warden/actions/workflows/ci.yml)
* [Inspektor](https://github.com/inspektor-dev/inspektor) - Прокси, понимающий протоколы баз данных, для принудительного применения политик доступа 👮
* [jupyterj0nes/masstin](https://github.com/jupyterj0nes/masstin) [[masstin](https://crates.io/crates/masstin)] - Трекер горизонтального перемещения для чего угодно: любые улики на входе — одна хронология всех входов в систему, интерактивный граф для исследования, статистический поиск того, чего сеть раньше никогда не делала, и вторжение в виде MP4 или GIF [![CI](https://github.com/jupyterj0nes/masstin/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/jupyterj0nes/masstin/actions/workflows/ci.yml)
* [jzbz/rpgp](https://github.com/jzbz/rpgp) - Менеджер сертификатов и ключей OpenPGP на Sequoia PGP и Slint с поддержкой смарт-карт [![CI](https://github.com/jzbz/rpgp/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/jzbz/rpgp/actions/workflows/ci.yml)
* [kpcyrd/authoscope](https://github.com/kpcyrd/authoscope) - Скриптуемый взломщик сетевой аутентификации
* [kpcyrd/rshijack](https://github.com/kpcyrd/rshijack) - Перехватчик TCP-соединений; переписанная версия shijack
* [kpcyrd/sn0int](https://github.com/kpcyrd/sn0int) - Полуавтоматический OSINT-фреймворк и менеджер пакетов
* [kpcyrd/sniffglue](https://github.com/kpcyrd/sniffglue) - Безопасный многопоточный сниффер пакетов
* [LeChatP/RootAsRole](https://github.com/LeChatP/RootAsRole) - Лучшая альтернатива sudo(-rs)/su • ⚡ Сверхбыстрый • 🛡️ Безопасен по памяти • 🔐 Ориентирован на безопасность ![Build](https://img.shields.io/github/actions/workflow/status/LeChatP/RootAsRole/build.yml?logo=githubactions&label=Build&logoColor=white) ![Coverage](https://img.shields.io/codecov/c/github/lechatp/rootasrole?color=green&link=https%3A%2F%2Fapp.codecov.io%2Fgh%2FLeChatP%2FRootAsRole&label=Test%20Coverage) ![crates.io](https://img.shields.io/crates/v/rootasrole.svg?label=Version&color=e37602&logo=rust)
* [liusheng22/wxkit](https://github.com/liusheng22/wxkit) [[wxkit](https://crates.io/crates/wxkit)] - Локальный просмотрщик и аудитор данных настольного WeChat 4.x в режиме только чтения: чаты, контакты, вложения, Moments, использование диска и обратимая очистка; CLI + MCP-сервер [![CI](https://github.com/liusheng22/wxkit/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/liusheng22/wxkit/actions/workflows/ci.yml)
* [microsoft/mxc](https://github.com/microsoft/mxc) - Система изолированного выполнения кода для запуска недоверенного кода (вывод моделей, плагины, инструменты) в Windows, Linux и macOS. Предоставляет несколько механизмов изоляции (ProcessContainer, Windows Sandbox, LXC, Bubblewrap, Seatbelt, MicroVM, Hyperlight, IsolationSession, WSLC) с изоляцией на основе JSON и управлением политиками, а также TypeScript SDK. [![CI](https://github.com/microsoft/mxc/actions/workflows/ci.yml/badge.svg)](https://github.com/microsoft/mxc/actions)
* [mongodb/kingfisher](https://github.com/mongodb/kingfisher) - Сверхбыстрый инструмент обнаружения секретов и проверки в реальном времени среди файлов, Git-репозиториев, S3, Jira и Confluence
* [mullvad/mullvadvpn-app](https://github.com/mullvad/mullvadvpn-app) - Кроссплатформенное VPN-приложение для сервиса Mullvad VPN с поддержкой WireGuard, квантово-устойчивых туннелей и функций, ориентированных на приватность. [![CI](https://github.com/mullvad/mullvadvpn-app/actions/workflows/verify.yml/badge.svg)](https://github.com/mullvad/mullvadvpn-app/actions)
* [nestho/impacket-rs](https://github.com/nestho/impacket-rs) - Безопасная по памяти реализация корпоративных сетевых протоколов (SMB, MSRPC, Kerberos, LDAP, NTLM) и инструментов аудита Active Directory на чистом Rust. [![CI](https://github.com/nestho/impacket-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/nestho/impacket-rs/actions)
* [observer_ward](https://github.com/emo-crab/observer_ward) - Инструмент идентификации отпечатков веб-приложений и сервисов
* [offseq/threat-finder](https://github.com/offseq/threat-finder) [[threat-finder](https://crates.io/crates/threat-finder)] - Сканер уязвимостей во время работы, находящий CVE в реально запущенных на хосте сервисах и ранжирующий их по сетевой доступности [![CI](https://github.com/offseq/threat-finder/actions/workflows/ci.yml/badge.svg)](https://github.com/offseq/threat-finder/actions/workflows/ci.yml)
* [Raspirus](https://github.com/Raspirus/Raspirus) - Сканер вредоносного ПО на основе правил, дружелюбный к пользователю и ресурсам [![status](https://github.com/Raspirus/Raspirus/actions/workflows/testproject.yml/badge.svg)](https://github.com/Raspirus/Raspirus/actions/workflows/testproject.yml)
* [rbenaley/Vauban](https://github.com/rbenaley/Vauban) - Бастион привилегированного доступа для SSH, RDP, промышленных протоколов и вызовов инструментов AI-агентов.
* [reaction](https://framagit.org/ppom/reaction) - Сканирует журналы и принимает меры: альтернатива fail2ban
* [ripasso](https://github.com/cortex/ripasso/) - Менеджер паролей, совместимый с pass на уровне файловой системы
* [rustscan](https://github.com/bee-san/RustScan) - Ускорьте Nmap этим инструментом сканирования портов [![build badge](https://github.com/bee-san/RustScan/actions/workflows/test.yml/badge.svg)](https://github.com/bee-san/RustScan/actions)
* [secluso](https://github.com/secluso/core) - Приватная домашняя камера безопасности на Raspberry Pi со сквозным шифрованием
* [sherlock](https://github.com/jonaylor89/sherlock-rs) [[sherlock](https://crates.io/crates/sherlock)] - Поиск аккаунтов в социальных сетях по имени пользователя [![status](https://github.com/jonaylor89/sherlock-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/jonaylor89/sherlock-rs/actions/workflows/rust.yml)
* [ssh-vault](https://github.com/ssh-vault/ssh-vault) - Простой инструмент для управления секретами с использованием SSH-ключей для шифрования и расшифровки.
* [timescale/rsigma](https://github.com/timescale/rsigma) [[rsigma](https://crates.io/crates/rsigma)] - Полный набор инструментов инженерии обнаружения для стандарта Sigma: парсер, движок оценки, преобразование правил, потоковый рантайм, линтер, CLI, MCP и LSP [![CI](https://github.com/timescale/rsigma/actions/workflows/ci.yml/badge.svg)](https://github.com/timescale/rsigma/actions/workflows/ci.yml)

### Социальные сети

* Discord
  * [concord](https://github.com/chojs23/concord) - Функциональный TUI-клиент для Discord.
  * [Dorion](https://github.com/SpikeHD/Dorion) - Компактный альтернативный клиент Discord с меньшим следом в памяти, более быстрым запуском, темами, плагинами и многим другим! ![build](https://img.shields.io/github/actions/workflow/status/SpikeHD/Dorion/build.yml)
  * [Nanda070/phoecord](https://github.com/Nanda070/phoecord) - Загрузчик модов для нативного Rust-клиента Discord (GPUI) со встроенными плагинами, темами и WASM-плагинами [![CI](https://github.com/Nanda070/phoecord/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Nanda070/phoecord/actions/workflows/ci.yml)
* Mastodon
  * [Rustodon](https://github.com/rustodon/rustodon) - Сервер, совместимый с Mastodon и работающий по ActivityPub.
* Matrix
  * [poljar/weechat-matrix-rs](https://github.com/poljar/weechat-matrix-rs) - Переписанная на Rust версия Python-скрипта weechat-matrix.
* Signal
  * [harababurel/faro](https://github.com/harababurel/faro) - Терминальный клиент для Signal, созданный для работы через SSH и tmux. [![CI](https://github.com/harababurel/faro/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/harababurel/faro/actions/workflows/ci.yml)
* Telegram
  * [shinycake/quill](https://github.com/shinycake/quill) - Неофициальный настольный клиент Telegram для macOS, Windows и Linux на GPUI и TDLib [![ci](https://github.com/shinycake/quill/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/shinycake/quill/actions/workflows/ci.yml)
  * [tgt](https://github.com/FedericoBruzzone/tgt) - Кроссплатформенный TUI для Telegram [![ci-linux](https://github.com/FedericoBruzzone/tgt/actions/workflows/ci-linux.yml/badge.svg)](https://github.com/FedericoBruzzone/tgt/actions/workflows/ci-linux.yml) [![ci-macos](https://github.com/FedericoBruzzone/tgt/actions/workflows/ci-macos.yml/badge.svg)](https://github.com/FedericoBruzzone/tgt/actions/workflows/ci-macos.yml) [![ci-windows](https://github.com/FedericoBruzzone/tgt/actions/workflows/ci-windows.yml/badge.svg)](https://github.com/FedericoBruzzone/tgt/actions/workflows/ci-windows.yml)
* WhatsApp
  * [imtaqin/waxum](https://github.com/imtaqin/waxum) - Шлюз WhatsApp собственного размещения с REST API, вебхуками, поддержкой нескольких сессий и голосовыми звонками в одном статическом бинарнике. [![CI](https://github.com/imtaqin/waxum/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/imtaqin/waxum/actions/workflows/ci.yml)
  * [karem505/whatRust](https://github.com/karem505/whatRust) - Лёгкий неофициальный настольный клиент WhatsApp Web для Linux, Windows и macOS на Tauri v2 с поддержкой нескольких аккаунтов и системным лотком
* XMPP
  * [lonewolf-im/lonewolf](https://github.com/lonewolf-im/lonewolf) - Автономный XMPP-сервер [![CI](https://github.com/lonewolf-im/lonewolf/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/lonewolf-im/lonewolf/actions/workflows/ci.yml)

### Системные инструменты

* [adileo/squirreldisk](https://github.com/adileo/squirreldisk) - GUI-анализатор использования диска (egui) для macOS, Windows и Linux с представлениями sunburst и treemap; умеет также сканировать SSH-серверы и облачные хранилища через rclone [![CI](https://github.com/adileo/squirreldisk/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/adileo/squirreldisk/actions/workflows/ci.yml)
* [aduverger/lumiere](https://github.com/aduverger/lumiere) [[lumiere-cli](https://crates.io/crates/lumiere-cli)] - Просматривайте diff в терминале, комментируйте любую строку и обсуждайте изменения со своим агентом-программистом прямо внутри diff. [![CI](https://github.com/aduverger/lumiere/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/aduverger/lumiere/actions/workflows/ci.yml)
* [ajeetdsouza/zoxide](https://github.com/ajeetdsouza/zoxide/) - Быстрая альтернатива `cd`, которая запоминает ваши привычки [![release](https://github.com/ajeetdsouza/zoxide/actions/workflows/release.yml/badge.svg)](https://github.com/ajeetdsouza/zoxide/actions)
* [AlexSergey/fresher](https://github.com/AlexSergey/fresher) - Очистка диска для macOS (Tauri), которая объясняет каждую категорию простыми словами с указанием уровня опасности, перемещает удаляемое в Корзину и не выполняет сетевых запросов [![CI](https://github.com/AlexSergey/fresher/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AlexSergey/fresher/actions/workflows/ci.yml)
* [anylinuxfs](https://github.com/nohajc/anylinuxfs) - CLI-инструмент для монтирования любой поддерживаемой Linux файловой системы на Mac — с использованием NFS и microVM
* [anylinuxfs-gui](https://github.com/fenio/anylinuxfs-gui) - GUI-приложение для anylinuxfs
* [AppachiTech/suvadu](https://github.com/AppachiTech/suvadu) [[suvadu](https://crates.io/crates/suvadu)] - История Zsh и Bash в локальной базе SQLite с кодами выхода, каталогами и командами, которые выполняют AI-агенты-программисты, плюс MCP-сервер только для чтения [![CI](https://github.com/AppachiTech/suvadu/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AppachiTech/suvadu/actions/workflows/ci.yml)
* [ataraxy-labs/sem](https://github.com/ataraxy-labs/sem) - CLI семантического контроля версий на уровне сущностей. Diff, blame, граф и анализ влияния на уровне функций/классов для 32 языков через tree-sitter. [![Release](https://github.com/ataraxy-labs/sem/actions/workflows/release.yml/badge.svg)](https://github.com/ataraxy-labs/sem/actions/workflows/release.yml)
* [ataraxy-labs/weave](https://github.com/ataraxy-labs/weave) - Драйвер слияния для Git на уровне сущностей. Разрешает конфликты слияния, понимая структуру кода через tree-sitter. Подключается к git как пользовательский драйвер слияния через .gitattributes. [![Release](https://github.com/ataraxy-labs/weave/actions/workflows/release.yml/badge.svg)](https://github.com/ataraxy-labs/weave/actions/workflows/release.yml)
* [atuin](https://github.com/atuinsh/atuin) [[atuin](https://crates.io/crates/atuin)] - Atuin заменяет существующую историю команд базой SQLite и записывает дополнительный контекст для ваших команд. Кроме того, он обеспечивает необязательную и полностью шифруемую синхронизацию истории между машинами через сервер Atuin.
* [bandwhich](https://github.com/imsnif/bandwhich) - Терминальный инструмент мониторинга использования пропускной способности
* [bottom](https://github.com/ClementTsang/bottom) - Ещё один кроссплатформенный графический монитор процессов и системы. [![GitHub Workflow Status (branch)](https://img.shields.io/github/workflow/status/ClementTsang/bottom/ci/master)](https://github.com/ClementTsang/bottom/actions?query=branch%3Amaster)
* [brocode/fblog](https://github.com/brocode/fblog) - Небольшой консольный просмотрщик логов JSON
* [brush-shell](https://github.com/reubeno/brush) - Оболочка, совместимая с bash/POSIX [![CICD](https://github.com/reubeno/brush/actions/workflows/ci.yaml/badge.svg)](https://github.com/reubeno/brush/actions/workflows/ci.yaml)[![Crate](https://img.shields.io/crates/v/brush-shell.svg?logo=rust)](https://crates.io/crates/brush-shell)
* [bustd](https://github.com/vrmiguel/bustd) - Лёгкий демон-убийца процессов для обработки ситуаций нехватки памяти в Linux. [![GitHub Workflow Status (branch)](https://img.shields.io/github/workflow/status/vrmiguel/bustd/build-and-test)](https://github.com/vrmiguel/bustd/actions?query=branch%3Amaster)
* [buster/rrun](https://github.com/buster/rrun) - Лаунчер команд для Linux, подобный gmrun
* [cantino/mcfly](https://github.com/cantino/mcfly) - Пролетайте по истории своих команд. Great Scott!
* [ChurchTao/clipboard-rs](https://github.com/ChurchTao/clipboard-rs) [[clipboard-rs](https://crates.io/crates/clipboard-rs)] - Кроссплатформенная библиотека на Rust для получения, установки и отслеживания изменений содержимого системного буфера обмена.
* [Cocoa-Way](https://github.com/J-x-Z/cocoa-way) [[homebrew](https://github.com/J-x-Z/homebrew-tap)] - Нативный Wayland-композитор для macOS, позволяющий запускать GUI-приложения Linux без накладных расходов виртуальной машины. Построен на Smithay. [![build badge](https://github.com/J-x-Z/cocoa-way/actions/workflows/release.yml/badge.svg)](https://github.com/J-x-Z/cocoa-way/actions)
* [crabz](https://github.com/sstadick/crabz) - Многопоточный CLI-инструмент сжатия и распаковки [![Build Status](https://github.com/sstadick/crabz/workflows/Check/badge.svg)](https://github.com/sstadick/crabz/actions?query=workflow%3ACheck)
* [cristianoliveira/funzzy](https://github.com/cristianoliveira/funzzy) - Настраиваемый наблюдатель за файловой системой, вдохновлённый [entr](http://eradman.com/entrproject/)
* [dalance/procs](https://github.com/dalance/procs) - Современная замена 'ps' [![Regression](https://github.com/dalance/procs/actions/workflows/regression.yml/badge.svg)](https://github.com/dalance/procs/actions/workflows/regression.yml)
* [ddh](https://github.com/darakian/ddh) - Быстрый поиск дубликатов файлов
* [deshaw/procfd](https://github.com/deshaw/procfd) [[procfd](https://crates.io/crates/procfd)] - Замена lsof для Linux: список открытых файловых дескрипторов процессов
* [diskonaut](https://github.com/imsnif/diskonaut) - Визуальный терминальный навигатор по дисковому пространству
* [DuskXi/SpaceKnife](https://github.com/DuskXi/SpaceKnife) - Кроссплатформенный анализатор использования диска с живыми представлениями treemap и flame graph, быстрым сканированием NTFS MFT, ограничением нагрузки сканирования и сравнением снимков; построен на Tauri [![CI](https://github.com/DuskXi/SpaceKnife/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/DuskXi/SpaceKnife/actions/workflows/ci.yml)
* [dust](https://github.com/bootandy/dust) - Более интуитивная версия du
* [elgar328/nfd2nfc](https://github.com/elgar328/nfd2nfc) - Служба macOS, отслеживающая каталоги и преобразующая имена файлов из NFD в NFC по мере их появления, с TUI и CLI [![CI](https://github.com/elgar328/nfd2nfc/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/elgar328/nfd2nfc/actions/workflows/ci.yml)
* [erickochen/purple](https://github.com/erickochen/purple) [[purple-ssh](https://crates.io/crates/purple-ssh)] - SSH-клиент на Ratatui с облачной синхронизацией, управлением контейнерами, передачей файлов, туннелями, сниппетами и менеджером паролей [![CI](https://github.com/erickochen/purple/actions/workflows/ci.yml/badge.svg)](https://github.com/erickochen/purple/actions/workflows/ci.yml)
* [eza-community/eza](https://github.com/eza-community/eza) - Замена 'ls'
* [fish-shell/fish-shell](https://github.com/fish-shell/fish-shell) - Дружелюбная к пользователю командная оболочка
* [fork](https://github.com/immortal/fork) - Библиотека для создания нового процесса, отсоединённого от управляющего терминала (демон)
* [fselect](https://crates.io/crates/fselect) - Поиск файлов запросами, похожими на SQL
* [git-ai-project/git-ai](https://github.com/git-ai-project/git-ai) - Расширение git, отслеживающее код, созданный AI, в ваших репозиториях и связывающее строки с агентом, моделью и стенограммами.
* [gitbutlerapp/gitbutler](https://github.com/gitbutlerapp/gitbutler) - Современный интерфейс управления версиями на основе Git с GUI и CLI, созданный с нуля для рабочих процессов на основе AI.
* [gitui](https://github.com/gitui-org/gitui) - Сверхбыстрый терминальный клиент для git. [![build](https://github.com/gitui-org/gitui/actions/workflows/ci.yml/badge.svg)](https://github.com/gitui-org/gitui/actions)
* [GQL](https://github.com/amrdeveloper/gql) - Язык запросов, похожий на SQL, для работы с файлами .git.
* [harry0703/MangoDisk](https://github.com/harry0703/MangoDisk) - Кроссплатформенное приложение для очистки диска и анализа пространства с глубокой очисткой, визуализацией treemap, обнаружением дубликатов, удалением приложений и очисткой артефактов разработчика. [![Cross-platform Check](https://github.com/harry0703/MangoDisk/actions/workflows/cross-platform-check.yml/badge.svg)](https://github.com/harry0703/MangoDisk/actions/workflows/cross-platform-check.yml)
* [httm](https://github.com/kimono-koans/httm) - Интерактивный инструмент уровня файлов, подобный Time Machine, для ZFS/btrfs/nilfs2 (и даже для настоящих резервных копий Time Machine!)
* [huangy7/lokii](https://github.com/huangy7/lokii) - Инструмент мгновенного поиска файлов с субмиллисекундным откликом для macOS на основе индексного движка в памяти на Rust и интерфейса Swift AppKit [![CI](https://github.com/huangy7/lokii/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/huangy7/lokii/actions/workflows/ci.yml)
* [hyperb1iss/unifly](https://github.com/hyperb1iss/unifly) [[unifly](https://crates.io/crates/unifly)] - CLI и TUI для управления сетевыми контроллерами Ubiquiti UniFi с поддержкой двух API и дашбордом Ratatui из 10 экранов [![CI](https://github.com/hyperb1iss/unifly/actions/workflows/cicd.yml/badge.svg)](https://github.com/hyperb1iss/unifly/actions/workflows/cicd.yml)
* [j0ru/kickoff](https://github.com/j0ru/kickoff) - Быстрый и отзывчивый лаунчер программ для Wayland [![build](https://github.com/j0ru/kickoff/actions/workflows/ci.yml/badge.svg)](https://github.com/j0ru/kickoff/actions)
* [jacek-kurlit/pik](https://github.com/jacek-kurlit/pik) [[pik](https://crates.io/crates/pik)] - Консольный TUI-инструмент для поиска и завершения процессов
* [Kondo](https://github.com/tbillington/kondo) - CLI и GUI-инструмент для удаления артефактов программных проектов и освобождения дискового пространства
* [lacs-project/sysknife](https://github.com/lacs-project/sysknife) [[sysknife-cli](https://crates.io/crates/sysknife-cli)] - MCP-сервер и CLI, позволяющие AI-агенту администрировать Linux через типизированные действия с обязательным подтверждением; демон с принудительной политикой формирует каждую команду и ведёт журнал аудита, подписанный Ed25519 [![CI](https://github.com/lacs-project/sysknife/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/lacs-project/sysknife/actions/workflows/ci.yml)
* [LACT](https://github.com/ilya-zlobintsev/LACT) - Контроллер AMDGPU для Linux
* [LambdaBytes/sping](https://github.com/LambdaBytes/sping) [[sping](https://crates.io/crates/sping)] - Кроссплатформенная диагностика связности ICMP/TCP с сетевым контекстом, мониторингом нескольких целей и структурированным выводом JSON. [![CI](https://github.com/LambdaBytes/sping/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/LambdaBytes/sping/actions/workflows/ci.yml)
* [lodosgroup/lpm](https://github.com/lodosgroup/lpm) - Экспериментальный системный менеджер пакетов
* [lotabout/rargs](https://github.com/lotabout/rargs) [[rargs](https://crates.io/crates/rargs)] - xargs + awk с поддержкой сопоставления шаблонов
* [lsd](https://github.com/lsd-rs/lsd) - ls с множеством красивых цветов и отличными иконками [![build](https://github.com/lsd-rs/lsd/actions/workflows/CICD.yml/badge.svg)](https://github.com/lsd-rs/lsd/actions)
* [ltspace/dowse](https://github.com/ltspace/dowse) - Офлайновый настольный инструмент поиска по тексту, файлам Office, отсканированным PDF и скриншотам (OCR) для Windows на Tantivy и Tauri 2, с CLI и MCP-сервером только для чтения [![CI](https://github.com/ltspace/dowse/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ltspace/dowse/actions/workflows/ci.yml)
* [Luminarys/synapse](https://github.com/Luminarys/synapse) - Гибкий и быстрый демон BitTorrent.
* [m4b/bingrep](https://github.com/m4b/bingrep) - Ищет по бинарникам разных ОС и архитектур, как grep, и подсвечивает результаты.
* [macpow](https://github.com/k06a/macpow) - TUI-монитор потребления энергии в реальном времени для Mac на Apple Silicon (M1–M5+). Читает IOReport, SMC, IORegistry — без sudo. [![CI](https://github.com/k06a/macpow/actions/workflows/ci.yml/badge.svg)](https://github.com/k06a/macpow/actions/workflows/ci.yml)[![crates.io](https://img.shields.io/crates/v/macpow.svg?logo=rust)](https://crates.io/crates/macpow)
* [Mapika/portview](https://github.com/Mapika/portview) [[portview](https://crates.io/crates/portview)] - Узнайте, что слушает ваши порты: процесс за каждым плюс диагностика конфликтов, раскрытия wildcard и утечек соединений. Заодно работает MCP-сервером. [![CI](https://github.com/Mapika/portview/actions/workflows/ci.yml/badge.svg)](https://github.com/Mapika/portview/actions)
* [matheus-git/systemd-manager-tui](https://github.com/matheus-git/systemd-manager-tui) [[systemd-manager-tui](https://crates.io/crates/systemd-manager-tui)] - Программа для управления службами systemd через TUI (терминальные пользовательские интерфейсы).
* [matthart1983/diskwatch](https://github.com/matthart1983/diskwatch) - TUI дисковой диагностики одного узла: восемь вкладок — устройства, тома, файловые системы, ввод-вывод, SMART, горячие файлы и аналитика.
* [matthart1983/netwatch](https://github.com/matthart1983/netwatch) [[netwatch-tui](https://crates.io/crates/netwatch-tui)] - TUI сетевой диагностики в реальном времени: глубокая инспекция пакетов в 13 протоколах (TLS, QUIC, HTTP, DNS, SSH, MQTT, SNMP, …), привязка к процессам через eBPF / PKTAP, аналитика повторных передач TCP, отпечатки JA4, необязательная песочница Landlock и пакеты инцидентов Flight Recorder.
* [matthart1983/syswatch](https://github.com/matthart1983/syswatch) [[syswatch](https://crates.io/crates/syswatch)] - TUI системной диагностики одного узла: двенадцать вкладок — процессор, память, диски, процессы, GPU, питание, службы и сеть, плюс ползунок Timeline и движок аномалий Insights.
* [mdgaziur/findex](https://github.com/mdgaziur/findex) - Findex — высоконастраиваемый поиск приложений на GTK3
* [MenkeTechnologies/fusevm](https://crates.io/crates/fusevm) - Полиглотная виртуальная машина и JIT
* [MenkeTechnologies/temprs](https://crates.io/crates/temprs) - Менеджер временных файлов со стековым механизмом
* [MenkeTechnologies/zshrs](https://crates.io/crates/zshrs) - Надмножество zsh с JIT-оболочкой UNIX
* [MertBak/battray](https://github.com/MertBak/battray) - Лёгкий (~1 МБ) виджет батареи в панели задач Windows на чистом Rust + Win32 для беспроводных мышек, клавиатур, гарнитур, контроллеров и Bluetooth-устройств [![CI & Release](https://github.com/MertBak/battray/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/MertBak/battray/actions/workflows/ci.yml)
* [mitnk/cicada](https://github.com/mitnk/cicada) - Unix-оболочка, подобная bash
* [mmstick/fontfinder](https://github.com/mmstick/fontfinder) - Приложение на GTK3 для просмотра и установки шрифтов Google
* [mmstick/tv-renamer](https://github.com/mmstick/tv-renamer) - Приложение для переименования сериалов с необязательным интерфейсом на GTK3.
* [mxseev/logram](https://github.com/mxseev/logram) - Отправка обновлений файлов логов в Telegram
* [netscanner](https://github.com/Chleba/netscanner) - Сетевой сканер в TUI
* [nickgerace/gfold](https://github.com/nickgerace/gfold) [[gfold](https://crates.io/crates/gfold)] - CLI-инструмент для отслеживания нескольких Git-репозиториев [![build](https://img.shields.io/github/workflow/status/nickgerace/gfold/merge/main)](https://github.com/nickgerace/gfold/actions?query=workflow%3Amerge+branch%3Amain)
* [nivekuil/rip](https://github.com/nivekuil/rip) - Безопасная и удобная альтернатива `rm`
* [nushell/nushell](https://github.com/nushell/nushell) - Оболочка нового типа
* [nwiizo/tfmcp](https://github.com/nwiizo/tfmcp) - Terraform MCP Tool — CLI для AI-ассистентов, управляющих окружениями Terraform через Model Context Protocol.
* [nwiizo/tfocus](https://github.com/nwiizo/tfocus) - Интерактивный инструмент для выбора и выполнения операций plan/apply в Terraform
* [o2sh/onefetch](https://github.com/o2sh/onefetch) [[onefetch](https://crates.io/crates/onefetch)] - Консольный инструмент для получения информации о Git [![build badge](https://github.com/o2sh/onefetch/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/o2sh/onefetch/actions/workflows/ci.yml)
* [ops0-ai/oxid](https://github.com/ops0-ai/oxid) - Движок infrastructure-as-code, выполняющий конфигурации Terraform и OpenTofu с состоянием в SQLite или PostgreSQL, блокируемым по ресурсу и доступным для запросов через SQL [![CI](https://github.com/ops0-ai/oxid/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ops0-ai/oxid/actions/workflows/ci.yml)
* [orbit-tui](https://github.com/ziuus/orbit-tui) - Управляемый с клавиатуры терминальный системный дашборд (~3 МБ, 0,5% ЦП) с мониторингом процессора, памяти, диска, сети, GPU, процессов, часов, календаря и визуализатора звука
* [orhun/kmon](https://github.com/orhun/kmon) - Менеджер ядра Linux и монитор активности ![https://github.com/orhun/kmon/actions](https://img.shields.io/github/actions/workflow/status/orhun/kmon/ci.yml?branch=master&label=build)
* [orhun/systeroid](https://github.com/orhun/systeroid) - Более мощная альтернатива sysctl(8) с терминальным пользовательским интерфейсом ![https://github.com/orhun/systeroid/actions](https://img.shields.io/github/actions/workflow/status/orhun/systeroid/ci.yml?branch=main&label=build)
* [ouch](https://github.com/ouch-org/ouch) - Безболезненное сжатие и распаковка в командной строке [![GitHub Workflow Status (branch)](https://img.shields.io/github/workflow/status/ouch-org/ouch/build-and-test)](https://github.com/ouch-org/ouch/actions?query=branch%3Amaster)
* [picogeeks/blip](https://github.com/picogeeks/blip) [[blip-speedtest](https://crates.io/crates/blip-speedtest)] - Автономный терминальный тест скорости и мониторинг пропускной способности (TUI/CLI) с живым дашбордом Ratatui, тестами bufferbloat, локальной историей в SQLite и скриптуемым выводом JSON/CSV/Markdown [![CI](https://github.com/picogeeks/blip/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/picogeeks/blip/actions/workflows/ci.yml)
* [pkolaczk/fclones](https://github.com/pkolaczk/fclones) - Эффективный поиск и удаление дубликатов файлов
* [pop-os/popsicle](https://github.com/pop-os/popsicle) - Утилита на GTK3 и CLI для параллельной прошивки нескольких USB-устройств
* [pop-os/system76-power](https://github.com/pop-os/system76-power/) - Демон управления питанием в Linux (интерфейс DBus) с CLI-инструментом.
* [pueue](https://github.com/nukesor/pueue) - Управляйте долго выполняемыми командами оболочки. [![GitHub Actions Workflow](https://github.com/Nukesor/pueue/actions/workflows/test.yml/badge.svg)](https://github.com/Nukesor/pueue/actions)
* [qarmin/czkawka](https://github.com/qarmin/czkawka) - Многофункциональное приложение для поиска дубликатов, пустых каталогов, похожих изображений и т.д. [![GitHub Actions Workflow](https://github.com/qarmin/czkawka/actions/workflows/pages/pages-build-deployment/badge.svg?branch=master)](https://github.com/qarmin/czkawka/actions)
* [RandyNorthrup/WinAppMigrator](https://github.com/RandyNorthrup/WinAppMigrator) - Пересобирает программу, установленную на одном ПК с Windows, в единый установщик для другого — даже с диска неработающего ПК или старой машины с Windows 7, если оригинальный установщик утерян [![CI](https://github.com/RandyNorthrup/WinAppMigrator/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/RandyNorthrup/WinAppMigrator/actions/workflows/ci.yml)
* [Ray-lea/Argus](https://github.com/Ray-lea/Argus) - Нативный диспетчер задач Windows на GPUI Kit с мониторингом процессора, памяти, диска, сети и GPU в реальном времени, управлением процессами и службами, проверкой блокировок файлов и историей использования ресурсов. [![Check](https://github.com/Ray-lea/Argus/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/Ray-lea/Argus/actions/workflows/check.yml)
* [redox-os/ion](https://github.com/redox-os/ion) - Системная оболочка нового поколения
* [Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) - Dynamic Island и стеклянный док, заменяющие панель задач Windows 11
* [sao-coding/zerorgb](https://github.com/sao-coding/zerorgb) - Лёгкий контроллер RGB, вентиляторов и ЖК-дисплеев для Windows и Linux с изолированными плагинами Luau, подписанным магазином плагинов и фоновой службой; для устройств USB/HID/GPU права администратора не нужны [![CI](https://github.com/sao-coding/zerorgb/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sao-coding/zerorgb/actions/workflows/ci.yml)
* [sharkdp/bat](https://github.com/sharkdp/bat) - Клон cat(1) с крыльями. [![CICD](https://github.com/sharkdp/bat/actions/workflows/CICD.yml/badge.svg?branch=master)](https://github.com/sharkdp/bat/actions/workflows/CICD.yml)
* [sharkdp/fd](https://github.com/sharkdp/fd) - Простая, быстрая и удобная альтернатива find. [![CICD](https://github.com/sharkdp/fd/actions/workflows/CICD.yml/badge.svg)](https://github.com/sharkdp/fd/actions/workflows/CICD.yml)
* [sharkdp/hexyl](https://github.com/sharkdp/hexyl) [[hexyl](https://crates.io/crates/hexyl)] - Консольный hex-просмотрщик с цветным выводом для разных категорий байтов [![CICD](https://github.com/sharkdp/hexyl/actions/workflows/CICD.yml/badge.svg)](https://github.com/sharkdp/hexyl/actions/workflows/CICD.yml)
* [sitkevij/hex](https://github.com/sitkevij/hex) - Цветовая утилита hexdump для терминала.
* [Skardyy/mcat](https://github.com/Skardyy/mcat) [[mcat](https://crates.io/crates/mcat)] - Просмотр изображений, видео, Markdown и других документов в терминале.
* [skim](https://github.com/skim-rs/skim) - Инструмент нечёткого поиска (fuzzy finder)
* [sorairolake/hf](https://github.com/sorairolake/hf) [[hf](https://crates.io/crates/hf)] - Кроссплатформенная библиотека и утилита для работы со скрытыми файлами [![CI](https://github.com/sorairolake/hf/actions/workflows/CI.yaml/badge.svg?branch=develop)](https://github.com/sorairolake/hf/actions/workflows/CI.yaml)
* [sorairolake/ngrv](https://github.com/sorairolake/ngrv) [[ngrv](https://crates.io/crates/ngrv)] - Терминальный просмотрщик конвейеров, подобный `pv(1)` [![CI](https://github.com/sorairolake/ngrv/actions/workflows/CI.yaml/badge.svg?branch=develop)](https://github.com/sorairolake/ngrv/actions/workflows/CI.yaml)
* [sorairolake/rzopfli](https://github.com/sorairolake/rzopfli) [[rzopfli](https://crates.io/crates/rzopfli)] - Инструмент безпотерьного сжатия данных на основе Zopfli [![CI](https://github.com/sorairolake/rzopfli/actions/workflows/CI.yaml/badge.svg?branch=develop)](https://github.com/sorairolake/rzopfli/actions/workflows/CI.yaml)
* [supercilex/fuc](https://github.com/supercilex/fuc) - Быстрые команды `cp` и `rm`
* [theBGuy/GitDesktop](https://github.com/theBGuy/GitDesktop) - Настольный Git-клиент, ориентированный на клавиатуру, с управлением PR, задачами, обсуждениями, CI и уведомлениями в GitHub, GitLab и Bitbucket, плюс связывание с Jira и интеграция AI-агентов; бэкенд на Tauri + Rust [![Release](https://github.com/theBGuy/GitDesktop/actions/workflows/release.yml/badge.svg)](https://github.com/theBGuy/GitDesktop/actions/workflows/release.yml)
* [timhartmann7/omnyssh](https://github.com/timhartmann7/omnyssh) - Быстрый управляемый с клавиатуры TUI для управления SSH-соединениями [![CI](https://github.com/timhartmann7/omnyssh/actions/workflows/ci.yml/badge.svg)](https://github.com/timhartmann7/omnyssh/actions/workflows/ci.yml)
* [topheman/webassembly-component-model-experiments](https://github.com/topheman/webassembly-component-model-experiments) - REPL на базе WebAssembly Component Model с изолированной многоязычной системой плагинов [![Crates.io](https://img.shields.io/crates/v/pluginlab.svg)](https://crates.io/crates/pluginlab)
* [trippy](https://github.com/fujiapple852/trippy) - Инструмент сетевой диагностики [![build badge](https://github.com/fujiapple852/trippy/workflows/CI/badge.svg)](https://github.com/fujiapple852/trippy/actions/workflows/ci.yml)
* [tw93/Kaku](https://github.com/tw93/Kaku) - Быстрый терминальный эмулятор «из коробки», созданный для AI-программирования: настройки по умолчанию без конфигурации, интеграция AI-ассистента и конфигурация Lua, совместимая с WezTerm. Только macOS.
* [uutils/coreutils](https://github.com/uutils/coreutils) - Кроссплатформенная переписанная реализация GNU coreutils [![CICD](https://github.com/uutils/coreutils/actions/workflows/CICD.yml/badge.svg)](https://github.com/uutils/coreutils/actions/workflows/CICD.yml)
* [vyrti/cleaner](https://github.com/vyrti/cleaner) - Самый быстрый анализатор и очистка дискового пространства для Windows, macOS, Linux и FreeBSD. [![CI](https://github.com/vyrti/cleaner/actions/workflows/ci.yml/badge.svg)](https://github.com/vyrti/cleaner/actions)
* [watchexec](https://github.com/watchexec/watchexec) - Выполняет команды в ответ на изменения файлов
* [Whilo-Labs/whilo-trace](https://github.com/Whilo-Labs/whilo-trace) - Монитор сетевых путей (Tauri): потеря пакетов и задержка по каждому переходу для нескольких хостов сразу на одной шкале времени, маршрут на карте мира и отчёт для вашего провайдера. Открытая альтернатива PingPlotter и WinMTR [![CI](https://github.com/Whilo-Labs/whilo-trace/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Whilo-Labs/whilo-trace/actions/workflows/ci.yml)
* [XAMPPRocky/tokei](https://github.com/XAMPPRocky/tokei) - подсчитывает строки кода
* [yazeed/proc-cli](https://github.com/yazeed/proc-cli) [[proc-cli](https://crates.io/crates/proc-cli)] - Семантический CLI-инструмент для управления процессами. Выбор по порту, PID, имени или пути. [![CI](https://github.com/yazeed/proc-cli/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yazeed/proc-cli/actions/workflows/ci.yml)
* [ynqa/jnv](https://github.com/ynqa/jnv) - Интерактивный JSON-фильтр на jq [![ci](https://github.com/ynqa/jnv/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ynqa/jnv/actions/workflows/ci.yml)
* [ynqa/logu](https://github.com/ynqa/logu) - Извлечение шаблонов из (потоковых) неструктурированных сообщений логов [![ci](https://github.com/ynqa/logu/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ynqa/logu/actions/workflows/ci.yml)
* [ynqa/sig](https://github.com/ynqa/sig) - Интерактивный grep (для потоков) [![ci](https://github.com/ynqa/sig/actions/workflows/ci.yml/badge.svg)](https://github.com/ynqa/sig/actions/workflows/ci.yml)
* [yuefdev/ssd-sentinel](https://github.com/yuefdev/ssd-sentinel) - Настольное приложение для Windows: мониторинг состояния SSD и HDD, диагностика SMART, бенчмарк дисков, сканирование поверхности LBA и восстановление файлов NTFS в режиме только чтения [![CI](https://github.com/yuefdev/ssd-sentinel/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yuefdev/ssd-sentinel/actions/workflows/ci.yml)
* [ziuus/orbit-tui](https://github.com/ziuus/orbit-tui) - Высокопроизводительное терминальное рабочее пространство и монитор системы с WASM-плагинами [![ci](https://github.com/ziuus/orbit-tui/actions/workflows/ci.yml/badge.svg)](https://github.com/ziuus/orbit-tui/actions/workflows/ci.yml)

### Планирование задач

* [tasklet](https://github.com/stav121/tasklet) [[tasklet](https://crates.io/crates/tasklet)] - Библиотека планирования задач, написанная на Rust ![Build Status](https://img.shields.io/github/actions/workflow/status/stav121/tasklet/rust.yml)

### Текстовые редакторы

* [amp](https://github.com/jmacdonald/amp) - Вдохновлён редакторами Vi/Vim.
* [CatVinci-Studio/Textus](https://github.com/CatVinci-Studio/Textus) - WYSIWYG-редактор Markdown для macOS, Windows и Linux, созданный на Tauri 2, с математикой, Mermaid и необязательным AI-ассистентом для написания текстов. [![CI](https://github.com/CatVinci-Studio/Textus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/CatVinci-Studio/Textus/actions/workflows/ci.yml)
* [cresohq/cresoedit](https://github.com/cresohq/cresoedit) - Нативный редактор кода для Linux, macOS и Windows на базе GPUI, с Git, терминалом и параллельными чатами для кодинг-агентов вроде Claude Code и Codex. [![CI](https://github.com/cresohq/cresoedit/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/cresohq/cresoedit/actions/workflows/ci.yml)
* [devot-notes/devot](https://github.com/devot-notes/devot) - Локально-ориентированное приложение для заметок в Markdown для macOS и iOS, созданное на Tauri и Rust: живой предпросмотр, синхронизация со сквозным шифрованием, плагины, темы и встроенный MCP-мост для AI-инструментов. [![CI](https://github.com/devot-notes/devot/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/devot-notes/devot/actions/workflows/ci.yml)
* [Erkinbek/bigtext](https://github.com/Erkinbek/bigtext) [[bigtext](https://crates.io/crates/bigtext)] - Настольный редактор текстовых, логовых и CSV-файлов, а также дампов SQL объёмом в несколько гигабайт для Windows, Linux и macOS. Он никогда не загружает файл целиком в память: разреженный индекс строк и потоковые поиск, замена и сохранение удерживают потребление памяти в ограниченных пределах. [![build](https://github.com/Erkinbek/bigtext/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/Erkinbek/bigtext/actions/workflows/build.yml)
* [Ferrite](https://github.com/OlaProeis/Ferrite) - Кроссплатформенный редактор Markdown, созданный на egui, с живым предпросмотром, подсветкой синтаксиса и диаграммами Mermaid.
* [FluxCode](https://github.com/MuaraAI/FluxCode) - Лёгкий нативный редактор кода для Windows, macOS и Linux на базе GPUI (~50 мс запуска, 1,4 МБ памяти в простое) с интегрированной рабочей средой AI-агентов (ACP), Git и терминалом Python. [![Build](https://github.com/MuaraAI/FluxCode/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/MuaraAI/FluxCode/actions/workflows/build.yml)
* [Fresh](https://github.com/sinelaw/fresh) - Простой в использовании, мощный и быстрый терминальный текстовый редактор и IDE с поддержкой плагинов на TypeScript.
* [gchp/iota](https://github.com/gchp/iota) - Простой текстовый редактор
* [helix](https://github.com/helix-editor/helix) - Постмодернистский модальный текстовый редактор, вдохновлённый Neovim/Kakoune. [![build badge](https://github.com/helix-editor/helix/actions/workflows/build.yml/badge.svg)](https://github.com/helix-editor/helix/actions)
* [ilai-deutel/kibi](https://github.com/ilai-deutel/kibi) - Крошечный (≤1024 строк кода) текстовый редактор с подсветкой синтаксиса, инкрементальным поиском и многим другим. [![build badge](https://github.com/ilai-deutel/kibi/actions/workflows/ci.yml/badge.svg)](https://github.com/ilai-deutel/kibi/actions?query=branch%3Amaster)
* [Inkwell](https://github.com/4worlds4w-svg/inkwell) - Переносимый локально-ориентированный редактор Markdown, созданный на Tauri v2. Один исполняемый файл, нулевая телеметрия.
* [jamii/focus](https://github.com/jamii/focus) - Минималистичный текстовый редактор со встроенной интеграцией системы контроля версий jj (Jujutsu).
* [ki-editor/ki-editor](https://github.com/ki-editor/ki-editor) - Модальный редактор с поддержкой множественного курсора и комбинаторной логики
* [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea) - Нативная IDE с раскладкой клавиш, окнами инструментов и поиском «везде» как в IntelliJ IDEA: редактор, анализ кода, отладчик, Git, терминал, клиенты баз данных и HTTP для 60+ языков. Создана на Tauri 2. [![CI](https://github.com/l0ng-ai/openidea/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/l0ng-ai/openidea/actions/workflows/ci.yml)
* [Lapce](https://github.com/lapce/lapce) - Современный редактор с бэкендом. Заимствует идеи из прекратившего разработку [xi-editor](https://github.com/xi-editor/xi-editor).
* [manyougz/velotype](https://github.com/manyougz/velotype) - Блочный нативный редактор Markdown с режимами WYSIWYG-рендеринга и редактирования исходников, построенный на GPUI без оболочки WebView.
* [MasihMoafi/rustidian](https://github.com/MasihMoafi/rustidian) - Нативный редактор Markdown для локальных папок с вики-ссылками, обратными ссылками, поиском по псевдонимам и графом связанных заметок. [![Rust checks](https://github.com/MasihMoafi/rustidian/actions/workflows/native.yml/badge.svg?branch=main)](https://github.com/MasihMoafi/rustidian/actions/workflows/native.yml)
* [mathall/rim](https://github.com/mathall/rim) - Текстовый редактор в духе Vim.
* [nomo-md/nomo](https://github.com/nomo-md/nomo) - Бесплатная альтернатива Typora с открытым исходным кодом, у которой система разметки и движок рендера Markdown переписаны на Rust. [![Native CI](https://github.com/nomo-md/nomo/actions/workflows/ci.yml/badge.svg?branch=master&event=push)](https://github.com/nomo-md/nomo/actions/workflows/ci.yml)
* [Oleafly/Oleafly](https://github.com/Oleafly/Oleafly) - Настольный редактор для написания статей и дипломных работ на LaTeX, Typst и Markdown со встроенным движком Tectonic и живым предпросмотром PDF. Создан на Tauri. [![CI](https://github.com/Oleafly/Oleafly/actions/workflows/ci.yml/badge.svg?branch=main&event=push)](https://github.com/Oleafly/Oleafly/actions/workflows/ci.yml)
* [ox](https://github.com/curlpipe/ox) - Самостоятельный текстовый редактор на Rust, работающий в вашем терминале!
* [SoloMD](https://github.com/zhitongblog/solomd) - Лёгкий кроссплатформенный редактор Markdown с живым предпросмотром, созданный на Tauri 2.
* [sventmueller/splat](https://github.com/sventmueller/splat) - Ультрабыстрый нативный редактор Markdown для macOS на AppKit, без Electron. Правки в предпросмотре оставляют неизменённые строки побайтово идентичными, поэтому диффы в Git остаются чистыми. LaTeX и Mermaid офлайн, 35 языков. [![build badge](https://github.com/sventmueller/splat/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sventmueller/splat/actions/workflows/ci.yml)
* [thejacedev/Noteriv](https://github.com/thejacedev/Noteriv) - Приложение для заметок в Markdown с вики-ссылками, представлением-графом, плагинами и синхронизацией через Git, созданное на Tauri 2.
* [vamolessa/pepper](https://git.sr.ht/~lessa/pepper) [[pepper](https://crates.io/crates/pepper)] - Модальный редактор с чёткой философией, упрощающий редактирование кода из терминала
* [zed](https://github.com/zed-industries/zed) - Высокопроизводительный многопользовательский редактор кода от создателей Atom и Tree-sitter.

### Обработка текста

* [artob/readmer](https://github.com/artob/readmer) [[readmer](https://crates.io/crates/readmer)] - Readmer собирает файлы `README.md` из шаблонов Liquid или Jinja2. [![Build Status](https://github.com/artob/readmer/actions/workflows/rust.yaml/badge.svg)](https://github.com/artob/readmer/blob/master/.github/workflows/rust.yaml)
* [ashvardanian/stringzilla](https://github.com/ashvardanian/StringZilla) - Поиск и сортировка строк, расстояния редактирования, выравнивания и генераторы с ускорением SIMD для x86 AVX2 и AVX-512, а также Arm NEON [![crates.io](https://img.shields.io/crates/v/stringzilla.svg)](https://crates.io/crates/stringzilla)
* [bensadeh/tailspin](https://github.com/bensadeh/tailspin) [[tailspin](https://crates.io/crates/tailspin)] - Подсветка файлов логов: числа, даты, IP-адреса, UUID и уровни логирования. [![Run Tests](https://github.com/bensadeh/tailspin/workflows/Run%20Tests/badge.svg)](https://github.com/bensadeh/tailspin/actions)
* [brevity1swos/rgx](https://github.com/brevity1swos/rgx) [[rgx-cli](https://crates.io/crates/rgx-cli)] - Терминальный отладчик регулярных выражений с сопоставлением в реальном времени, пошаговой отладкой, 3 движками, генерацией кода и фильтрацией потока данных вживую. [![CI](https://github.com/brevity1swos/rgx/actions/workflows/ci.yml/badge.svg)](https://github.com/brevity1swos/rgx/actions/workflows/ci.yml)
* [dathere/qsv](https://github.com/dathere/qsv) [[qsv](https://crates.io/crates/qsv)] - Набор инструментов для обработки CSV-данных с высокой производительностью. Форк xsv с 34+ дополнительными командами и многим другим. [![Linux build status](https://github.com/dathere/qsv/actions/workflows/rust.yml/badge.svg)](https://github.com/dathere/qsv/actions/workflows/rust.yml) [![Windows build status](https://github.com/dathere/qsv/actions/workflows/rust-windows.yml/badge.svg)](https://github.com/dathere/qsv/actions/workflows/rust-windows.yml) [![macOS build status](https://github.com/dathere/qsv/actions/workflows/rust-macos.yml/badge.svg)](https://github.com/dathere/qsv/actions/workflows/rust-macos.yml)
* [dominikwilkowski/cfonts](https://github.com/dominikwilkowski/cfonts) [[cfonts](https://crates.io/crates/cfonts)] - Стильные ANSI-шрифты для консоли ![build badge](https://github.com/dominikwilkowski/cfonts/actions/workflows/testing.yml/badge.svg)
* [grex](https://github.com/pemistahl/grex) - Инструмент командной строки и библиотека для генерации регулярных выражений из тестовых примеров, предоставленных пользователем
* [harehare/mq](https://github.com/harehare/mq) - Инструмент командной строки и библиотека для обработки Markdown с синтаксисом, подобным jq [![build badge](https://github.com/harehare/mq/actions/workflows/ci.yml/badge.svg)](https://github.com/harehare/mq/actions/workflows/ci.yml)
* [Lisprez/so_stupid_search](https://github.com/Lisprez/so_stupid_search) - Простой и быстрый инструмент поиска по строкам для людей
* [loki_text](https://github.com/roquess/loki_text) [[loki_text](https://crates.io/crates/loki_text)] - Библиотека работы со строками с поиском по шаблонам, преобразованием текста и множеством алгоритмов поиска по строкам (KMP, Boyer-Moore, Aho-Corasick и др.)
* [Melody](https://github.com/yoav-lavi/melody) - Язык, компилирующийся в регулярные выражения, который проще читать и сопровождать [![build badge](https://github.com/yoav-lavi/melody/actions/workflows/rust.yml/badge.svg)](https://github.com/yoav-lavi/melody/actions/workflows/rust.yml) [![crates.io](https://img.shields.io/crates/v/melody_compiler?label=compiler)](https://crates.io/crates/melody_compiler)
* [micahkepe/jsongrep](https://github.com/micahkepe/jsongrep) [[jsongrep](https://crates.io/crates/jsongrep)] - Быстрый инструмент поиска по JSON, YAML, TOML и другим форматам сериализации с интуитивным синтаксисом запросов по путям.
* [nullbadger/complate](https://github.com/nullbadger/complate) - Инструмент текстовых шаблонов в терминале, призванный унифицировать сообщения (например, для коммитов Git). [![crates.io](https://img.shields.io/crates/v/complate.svg)](https://crates.io/crates/complate) [![crates.io](https://img.shields.io/crates/d/complate?label=crates.io%20downloads)](https://crates.io/crates/complate) [![build badge](https://github.com/nullbadger/complate/actions/workflows/release.yml/badge.svg)](https://github.com/nullbadger/complate/actions)
* [phiresky/ripgrep-all](https://github.com/phiresky/ripgrep-all) - ripgrep, но с поиском также в PDF, электронных книгах, документах Office, zip, tar.gz и т. д.
* [polylint/uncomment](https://github.com/polylint/uncomment) [[uncomment](https://crates.io/crates/uncomment)] - Сверхбыстрый CLI для удаления комментариев из кода с помощью грамматик tree-sitter.
* [ripgrep](https://crates.io/crates/ripgrep) - сочетает удобство The Silver Searcher со скоростью grep
* [scooter](https://github.com/thomasschafer/scooter) - Интерактивный поиск и замена в терминале.
* [sd](https://crates.io/crates/sd) - Интуитивный CLI для поиска и замены
* [sstadick/hck](https://github.com/sstadick/hck) - Более быстрая и функциональная drop-in замена для `cut` [![build badge](https://github.com/sstadick/hck/workflows/Check/badge.svg?branch=master)](https://github.com/sstadick/hck)
* [SylphxAI/anymd](https://github.com/SylphxAI/anymd) - Преобразует любой файл (PDF, DOCX, PPTX, XLSX, EPUB, HTML/URL, изображения, аудио/видео) в чистый Markdown для AI-агентов; CLI и MCP-сервер [![build badge](https://github.com/SylphxAI/anymd/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SylphxAI/anymd/actions/workflows/ci.yml)
* [vishaltelangre/ff](https://github.com/vishaltelangre/ff) - Поиск файлов (ff) по имени!
* [whitfin/bytelines](https://github.com/whitfin/bytelines) [[bytelines](https://crates.io/crates/bytelines)] - Чтение входных строк в виде срезов байтов для высокой эффективности.
* [whitfin/runiq](https://github.com/whitfin/runiq) - эффективный способ отфильтровать повторяющиеся строки из неотсортированного ввода.
* [xsv](https://crates.io/crates/xsv) - Быстрый командный инструмент для CSV (нарезка, индексирование, выборка, поиск, сэмплирование и т. д.)

### Утилиты

* [1History](https://github.com/localfirstapp/1History) - Интерфейс командной строки для резервного копирования истории Firefox/Chrome/Safari в один файл SQLite [![Build Status](https://github.com/localfirstapp/1History/actions/workflows/CI.yml/badge.svg)](https://github.com/localfirstapp/1History/actions/workflows/CI.yml)
* [aravpanwar/decayfmt](https://github.com/aravpanwar/decayfmt) [[decayfmt](https://crates.io/crates/decayfmt)] - Формат файлов, которые при каждом открытии немного и необратимо портятся, причём восстановить их только по одному файлу невозможно. [![CI](https://github.com/aravpanwar/decayfmt/actions/workflows/ci.yml/badge.svg)](https://github.com/aravpanwar/decayfmt/actions/workflows/ci.yml)
* [artob/edky](https://github.com/artob/edky) [[edky](https://crates.io/crates/edky)] - Утилита командной строки для преобразования открытых ключей Ed25519 между различными форматами кодирования (Base58, Base64, IPFS, iroh, libp2p, OpenSSH и др.). [![Build Status](https://github.com/artob/edky/actions/workflows/rust.yaml/badge.svg)](https://github.com/artob/edky/blob/master/.github/workflows/rust.yaml)
* [bloznelis/kbt](https://github.com/bloznelis/kbt) [[kbt](https://crates.io/crates/kbt)] - Простой TUI-инструмент для тестирования клавиатуры.
* [brycx/checkpwn](https://github.com/brycx/checkpwn) - Утилита командной строки для Have I Been Pwned (HIBP), позволяющая легко проверить, не скомпрометированы ли учётные записи и пароли.
* [cartesiancs/vessel](https://github.com/cartesiancs/vessel) - ПО для C2 (Command & Control) — оркестрации физических устройств.
* [dcapal](https://github.com/dcapal/dcapal) - DcaPal — бесплатный онлайн-инструмент без регистрации, помогающий поддерживать сбалансированность портфеля с помощью инвестирования с усреднением цены (dollar cost averaging).
* [dekit](https://github.com/pvolok/dekit) - TUI для запуска нескольких процессов
* [endoze/valheim-mod-manager](https://github.com/endoze/valheim-mod-manager) [[valheim-mod-manager](https://crates.io/crates/valheim-mod-manager)] - Менеджер модов для Valheim в командной строке, устанавливающий моды и их зависимости из Thunderstore [![CI](https://github.com/endoze/valheim-mod-manager/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/endoze/valheim-mod-manager/actions/workflows/ci.yml)
* [Eoin-McMahon/Blindfold](https://github.com/Eoin-McMahon/Blindfold) [[Blindfold](https://crates.io/crates/blindfold)] - Простой CLI-инструмент для быстрого и лёгкого создания файлов `.gitignore`. [![build-badge](https://github.com/Eoin-McMahon/blindfold/actions/workflows/rust.yml/badge.svg)]([https://github.com/nix-community/nurl/actions/workflows/ci.yml](https://github.com/Eoin-McMahon/blindfold/actions/workflows/rust.yml))
* [Epic Asset Manager](https://github.com/AchetaGames/Epic-Asset-Manager) - Неофициальный клиент для установки Unreal Engine, загрузки и управления купленными ассетами, проектами, плагинами и играми из Epic Games Store.
* [evansmurithi/cloak](https://github.com/evansmurithi/cloak) - Приложение-аутентификатор одноразовых паролей (OTP) для командной строки. ![CI](https://github.com/evansmurithi/cloak/workflows/CI/badge.svg) [![build badge](https://ci.appveyor.com/api/projects/status/9mlfpfru3ng4c689/branch/master?svg=true)](https://ci.appveyor.com/project/evansmurithi/cloak)
* [fcsonline/tmux-thumbs](https://github.com/fcsonline/tmux-thumbs) - Молниеносно быстрая версия tmux-fingers: копирование и вставка в tmux, как в vimium/vimperator.
* [FortoGraphy/prism-download-manager](https://github.com/FortoGraphy/prism-download-manager) - Кроссплатформенный менеджер загрузок, созданный на Tauri, разбивающий файлы до на 32 параллельных соединения, с интеграцией с браузером, загрузкой видео, BitTorrent и безопасным возобновлением после сбоя. [![CI](https://github.com/FortoGraphy/prism-download-manager/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/FortoGraphy/prism-download-manager/actions/workflows/ci.yml)
* [fosk/emplace](https://codeberg.org/fosk/emplace) [[emplace](https://crates.io/crates/emplace)] - Синхронизация установленных пакетов на нескольких машинах
* [gitlogue](https://github.com/unhappychoice/gitlogue) - TUI-заставка, визуализирующая историю коммитов Git в терминале
* [guoxbin/dtool](https://github.com/guoxbin/dtool) - Полезная коллекция инструментов командной строки для разработки: преобразование, кодеки, хеширование, шифрование и т. д.
* [hoptodesk/hoptodesk](https://gitlab.com/hoptodesk/hoptodesk) - Приложение удалённого рабочего стола и удалённой поддержки для Windows, macOS, Linux, Android и iOS с саморазмещаемым сервером.
* [lamco-admin/lamco-rdp-server](https://github.com/lamco-admin/lamco-rdp-server) - Нативный для Wayland RDP-сервер на базе IronRDP, дающий доступ к удалённому рабочему столу на Wayland-рабочих столах Linux (GNOME, KDE, COSMIC, композиторы wlroots и др.) без X11.
* [Linus-Mussmaecher/rucola](https://github.com/Linus-Mussmaecher/rucola) - Терминальный менеджер заметок в Markdown. [![Crate](https://img.shields.io/crates/v/rucola-notes.svg?logo=rust)](https://crates.io/crates/rucola-notes) [![Build Status](https://github.com/Linus-Mussmaecher/rucola/actions/workflows/continuous-testing.yml/badge.svg)](https://github.com/Linus-Mussmaecher/rucola/actions/workflows/continuous-testing.yml)
* [matugen](https://github.com/InioX/matugen) - Генерирует палитру цветов из изображения или цвета с помощью шаблонов.
* [Mobslide](https://github.com/thewh1teagle/mobslide) - Настольное приложение, превращающее смартфон в пульт управления презентацией.
* [MoonProxyHQ/moonproxy-desktop](https://github.com/MoonProxyHQ/moonproxy-desktop) - Кроссплатформенный GUI-настольный клиент для FRP (frpc), позволяющий неспециалистам вывести локальные службы в публичный интернет в один клик. [![CI](https://github.com/MoonProxyHQ/moonproxy-desktop/actions/workflows/ci.yml/badge.svg)](https://github.com/MoonProxyHQ/moonproxy-desktop/actions/workflows/ci.yml)
* [mrjackwills/oxker](https://github.com/mrjackwills/oxker) [[oxker](https://crates.io/crates/oxker)] - Простой TUI для просмотра и управления контейнерами Docker.
* [Multron-Community/Multron-Download-Manager](https://github.com/Multron-Community/Multron-Download-Manager) - Кроссплатформенный менеджер загрузок, созданный на Tauri, разбивающий файлы на параллельные соединения, с интеграцией с браузером и поддержкой yt-dlp, FFmpeg и BitTorrent.
* [nix-community/nix-init](https://github.com/nix-community/nix-init) - Генерация пакетов Nix из URL с предзагрузкой хэшей, выводом зависимостей, определением лицензий и многим другым [![build-badge](https://github.com/nix-community/nix-init/actions/workflows/ci.yml/badge.svg)](https://github.com/nix-community/nix-init/actions/workflows/ci.yml)
* [nix-community/nix-melt](https://github.com/nix-community/nix-melt) - Просмотрщик flake.lock в духе ranger [![build-badge](https://github.com/nix-community/nix-melt/actions/workflows/ci.yml/badge.svg)](https://github.com/nix-community/nix-melt/actions/workflows/ci.yml)
* [nix-community/nurl](https://github.com/nix-community/nurl) [[nurl](https://crates.io/crates/nurl)] - Генерация вызовов Nix fetcher из URL репозиториев [![build-badge](https://github.com/nix-community/nurl/actions/workflows/ci.yml/badge.svg)](https://github.com/nix-community/nurl/actions/workflows/ci.yml)
* [nomino](https://github.com/yaa110/nomino) - Утилита пакетного переименования для разработчиков
* [Ntarasiuk/glass](https://github.com/Ntarasiuk/glass) - Удалённый рабочий стол с низкой задержкой для macOS, Windows и Linux, используемый из любого браузера через WebTransport и WebCodecs. [![CI](https://github.com/Ntarasiuk/glass/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Ntarasiuk/glass/actions/workflows/ci.yml)
* [PaperPilot](https://github.com/KrushnaVardhanReddy/PaperPilot) - Локальный набор инструментов для работы с документами с приоритетом конфиденциальности, движок WebAssembly и сервер Model Context Protocol (MCP), написанные на чистом Rust. [![CI](https://github.com/KrushnaVardhanReddy/PaperPilot/actions/workflows/rust.yml/badge.svg)](https://github.com/KrushnaVardhanReddy/PaperPilot/actions)
* [ParthJadhav/Tmuxer](https://github.com/ParthJadhav/Tmuxer) - Лаунчер для macOS, созданный на Rust и Tauri, для поиска и подключения к сеансам tmux.
* [pastel](https://github.com/sharkdp/pastel) - Помогает работать с цветами: генерация, смешивание, случайный цвет.
* [Peteroooooooo/remote-control](https://github.com/Peteroooooooo/remote-control) - Кроссплатформенный удалённый рабочий стол, терминал, передача файлов и управление рабочим столом через AI-агентов по QUIC (iroh) без аккаунта и с приоритетом P2P, для Windows, macOS, Linux, Android и iOS.
* [pixtuoid/pixtuoid](https://github.com/pixtuoid/pixtuoid) [[pixtuoid](https://crates.io/crates/pixtuoid)] - Терминальный пиксель-арт офис, визуализирующий сеансы Claude Code в виде анимированных коллег в реальном времени. [![CI](https://img.shields.io/github/actions/workflow/status/IvanWng97/pixtuoid/ci.yml?branch=main)](https://github.com/pixtuoid/pixtuoid/actions/workflows/ci.yml)
* [Przemotar/hubdeck](https://github.com/Przemotar/hubdeck) - Настольное приложение для модульной панели Cooler Master MasterHUB: LCD-клавиши, диск, ручки, фейдеры и роллеры, с плагинами Stream Deck. [![CI](https://github.com/Przemotar/hubdeck/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Przemotar/hubdeck/actions/workflows/ci.yml)
* [qianyiai/KuroCat](https://github.com/qianyiai/KuroCat) - Кроссплатформенный прозрачный печатающий кот на рабочем столе (3D/2D) и AI-компаньон, созданный на Tauri v2, с защитой паролей на уровне ОС, альфа-оверлеем OBS и встроенным MCP-сервером.
* [race604/clock-tui](https://github.com/race604/clock-tui) [[clock-tui](https://crates.io/crates/clock-tui)] - Терминальное приложение «часы» с локальными часами, таймером и секундомером. [![Rust](https://github.com/race604/clock-tui/actions/workflows/rust.yml/badge.svg)](https://github.com/race604/clock-tui/actions/workflows/rust.yml)
* [raftario/licensor](https://github.com/raftario/licensor) - вывод лицензий в stdout [![GitHub Actions](https://github.com/raftario/licensor/actions/workflows/build.yml/badge.svg?branch=master)](https://github.com/raftario/licensor/actions/workflows/build.yml)
* [restsend/rustpbx](https://github.com/restsend/rustpbx) - Программно-определяемый SIP-прокси с регистрацией, присутствием (presence) и b2bua. Альтернатива Freeswitch/FreePBX.
* [rleeon/hoard](https://github.com/rleeon/hoard) - Система резервного копирования и синхронизации сохранений игр с автоопределением, версионированными снимками и саморазмещаемым хранилищем. [![CI](https://github.com/rleeon/hoard/actions/workflows/ci.yml/badge.svg)](https://github.com/rleeon/hoard/actions/workflows/ci.yml)
* [rust-parallel](https://github.com/aaronriekenberg/rust-parallel) - Быстрое приложение командной строки, использующее Tokio для параллельного выполнения команд. Интерфейс похож на GNU Parallel или xargs. [![Crate](https://img.shields.io/crates/v/rust-parallel.svg?logo=rust)](https://crates.io/crates/rust-parallel) [![Build Status](https://github.com/aaronriekenberg/rust-parallel/actions/workflows/CI.yml/badge.svg)](https://github.com/aaronriekenberg/rust-parallel/actions/workflows/CI.yml)
* [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk) - Программа удалённого рабочего стола, отличная альтернатива TeamViewer и AnyDesk.
* [rustic-rs/rustic](https://github.com/rustic-rs/rustic) [[rustic-rs](https://crates.io/crates/rustic-rs)] - Быстрые шифрованные резервные копии с дедупликацией на основе Rust. [![Version](https://img.shields.io/crates/v/rustic-rs.svg)](https://crates.io/crates/rustic-rs)
* [ruvnet/RuView](https://github.com/ruvnet/RuView) - Система оценки поз человека с сохранением конфиденциальности, использующая информацию о состоянии канала WiFi (CSI) и машинное обучение.
* [second-light/sidelight](https://github.com/second-light/sidelight) - Установка приложений на ваши устройства Apple с Mac, Windows или Linux (sideload) и их автоматическое продление, даже когда вы не дома. Создано на iced.
* [sorairolake/qrtool](https://github.com/sorairolake/qrtool) [[qrtool](https://crates.io/crates/qrtool)] - Утилита для кодирования и декодирования изображений QR-кодов. [![CI](https://github.com/sorairolake/qrtool/workflows/CI/badge.svg?branch=develop)](https://github.com/sorairolake/qrtool/actions?query=workflow%3ACI)
* [sorairolake/randgen](https://github.com/sorairolake/randgen) [[randgen](https://crates.io/crates/randgen)] - Генерация псевдослучайных байтов [![CI](https://github.com/sorairolake/randgen/actions/workflows/CI.yaml/badge.svg?branch=develop)](https://github.com/sorairolake/randgen/actions/workflows/CI.yaml)
* [splashboard](https://github.com/unhappychoice/splashboard) [[splashboard](https://crates.io/crates/splashboard)] - Настраиваемая терминальная заставка, отображаемая при запуске shell и смене каталога, с панелями для каждого каталога [![CI](https://github.com/unhappychoice/splashboard/actions/workflows/ci.yml/badge.svg)](https://github.com/unhappychoice/splashboard/actions/workflows/ci.yml)
* [Squirreljetpack/matchmaker](https://github.com/Squirreljetpack/matchmaker) [[matchmaker-cli](https://crates.io/crates/matchmaker-cli)] - Быстрый настраиваемый нечёткий поиск по спискам и табличным данным с SIMD и терпимым к опечаткам сопоставлением, многостолбцовой фильтрацией и сортировкой, предпросмотром текста и изображений, конфигурацией TOML и пресетами.
* [str4d/rage](https://github.com/str4d/rage) [[rage](https://crates.io/crates/rage)] - Реализация [age](https://github.com/FiloSottile/age) на Rust.
* [suckit](https://github.com/Skallwar/suckit) - Рекурсивно обходит сайт и загружает его содержимое на ваш диск. [![Crate](https://img.shields.io/crates/v/suckit.svg?logo=rust)](https://crates.io/crates/suckit) [![Build Status](https://github.com/Skallwar/suckit/workflows/Build%20and%20test/badge.svg)](https://github.com/Skallwar/suckit/blob/master/.github/workflows/build_and_test.yml)
* [Tabiew](https://github.com/shshemi/tabiew) - Лёгкое TUI-приложение для просмотра и запросов к файлам CSV.
* [Tail Tales](https://github.com/davidmoreno/tailtales) - TUI-просмотрщик логов с поддержкой logfmt. [![Crate](https://img.shields.io/crates/v/tailtales.svg?logo=rust)](https://crates.io/crates/tailtales)
* [tareqmy/gitwig](https://github.com/tareqmy/gitwig) [[CRATE](https://crates.io/crates/gitwig)] - Git TUI, управляемый мышью, и панель для нескольких репозиториев.
* [television](https://github.com/alexpasmantier/television) - Сверхбыстрый универсальный нечёткий поиск в TUI ![GitHub branch check runs](https://img.shields.io/github/check-runs/alexpasmantier/television/main)
* [Thoth](https://github.com/anitnilay20/thoth) - Высокопроизводительное насыщенное функциями настольное приложение для просмотра и исследования файлов JSON и NDJSON с поддержкой плагинов на базе WASM. [![CI](https://github.com/anitnilay20/thoth/workflows/CI/badge.svg)](https://github.com/anitnilay20/thoth/actions/workflows/ci.yml)
* [vamolessa/verco](https://git.sr.ht/~lessa/verco) [[verco](https://crates.io/crates/verco)] - Простой TUI-клиент Git/Hg с упором на горячие клавиши
* [vaultwarden](https://github.com/dani-garcia/vaultwarden#readme) [![Build](https://github.com/dani-garcia/vaultwarden/actions/workflows/build.yml/badge.svg)](https://github.com/dani-garcia/vaultwarden/actions/workflows/build.yml) - Альтернативная реализация серверного API Bitwarden, написанная на Rust
* [veirt/weathr](https://github.com/Veirt/weathr) [[weathr](https://crates.io/crates/weathr)] - Терминальное приложение о погоде с ASCII-анимацией. [![Release](https://github.com/Veirt/weathr/actions/workflows/release.yml/badge.svg)](https://github.com/Veirt/weathr/actions/workflows/release.yml)
* [Vibe](https://github.com/thewh1teagle/vibe) - Транскрибация аудио или видео на любом языке на любой платформе.
* [warpdotdev/Warp](https://github.com/warpdotdev/Warp) - :heavy_dollar_sign: Warp — сверхбыстрый современный терминал с ускорением на GPU, созданный, чтобы повысить продуктивность вас и вашей команды.
* [wrestic](https://github.com/badwatt/wrestic) - Обёртка над restic.
* [wthrr](https://github.com/ttytm/wthrr-the-weathercrab) - Погодный помощник для терминала. [![crates.io](https://img.shields.io/crates/v/wthrr?logo=rust)](https://crates.io/crates/wthrr)
* [YAKC](https://github.com/iammodev/YAKC) - Кроссплатформенный визуализатор нажатий клавиш и щелчков мыши для скринкастов, трансляций и презентаций. Работает в Windows, macOS и Linux (X11 и Wayland). [![CI](https://github.com/iammodev/YAKC/actions/workflows/ci.yml/badge.svg)](https://github.com/iammodev/YAKC/actions/workflows/ci.yml)
* [YueMiyuki/Risuko](https://github.com/YueMiyuki/Risuko) - Функциональный менеджер загрузок. [![Release-Badge](https://github.com/YueMiyuki/Risuko/actions/workflows/release.yml/badge.svg)](https://github.com/YueMiyuki/Risuko/actions/workflows/release.yml)
* [zerx-lab/FluxDown](https://github.com/zerx-lab/FluxDown) - Многопротокольный менеджер загрузок с движком на Rust/Tokio, поддерживающий HTTP/FTP, BitTorrent, eD2K, HLS и DASH, с динамической сегментацией в стиле IDM, расширениями браузера и точкой входа JSON-RPC, совместимой с aria2.
* [zheznanohana/nekodrop](https://github.com/zheznanohana/nekodrop) - Нативные Apple AirDrop (AWDL), Android Quick Share, Xiaomi Interconnectivity и LocalSend в Windows через встроенную Wi-Fi карту ноутбука, не теряя сетевое соединение. [![Build](https://github.com/zheznanohana/nekodrop/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/zheznanohana/nekodrop/actions/workflows/build.yml)

### Видео

* [0xS4N4TG/kinetograph](https://github.com/0xS4N4TG/kinetograph) - Программный видеодвижок: композитор на Skia и wgpu, вызываемый из Node, который рендерит TypeScript и HTML в стиле Remotion в видео без браузера. [![build badge](https://github.com/0xS4N4TG/kinetograph/actions/workflows/native.yml/badge.svg?branch=main)](https://github.com/0xS4N4TG/kinetograph/actions/workflows/native.yml)
* [dertuxmalwieder/yaydl](https://github.com/dertuxmalwieder/yaydl) [[yaydl](https://crates.io/crates/yaydl)] - Простой загрузчик видео
* [dmtrKovalenko/fframes](https://github.com/dmtrKovalenko/fframes) [[fframes](https://crates.io/crates/fframes)] - Рендеринг видео из Rust и SVG с живым предпросмотром и необязательным ускорением на GPU. [![CI](https://github.com/dmtrKovalenko/fframes/actions/workflows/main.yml/badge.svg?branch=main)](https://github.com/dmtrKovalenko/fframes/actions/workflows/main.yml)
* [gyroflow/gyroflow](https://github.com/gyroflow/gyroflow) - Приложение для стабилизации видео на основе данных гироскопа
* [harlanc/xiu](https://github.com/harlanc/xiu) - Мощный и безопасный live-сервер (rtmp/httpflv/hls/relay). [![crates.io](https://img.shields.io/crates/v/xiu.svg)](https://crates.io/crates/xiu)
* [Jorji49/streamtop](https://github.com/Jorji49/streamtop) [[streamtop](https://crates.io/crates/streamtop)] - Терминальный монитор потоков HLS, DASH и IPTV с зондированием трафика и метриками TR 101 290 и SCTE-35.
* [jzbz/patina](https://github.com/jzbz/patina) - Настольный медиаплеер на mpv и Slint со встроенными клиентами Jellyfin и YouTube [![CI](https://github.com/jzbz/patina/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/jzbz/patina/actions/workflows/ci.yml)
* [lefinehq/nakkash](https://github.com/lefinehq/nakkash) [[nakkash](https://crates.io/crates/nakkash)] - Движок моушн-графики для AI-агентов: рендерит JSON-сцены в видео без браузера и проверяет их на проблемы макета, контраста и тайминга текста. [![CI](https://github.com/lefinehq/nakkash/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/lefinehq/nakkash/actions/workflows/ci.yml)
* [Michael-A-Kuykendall/muxide](https://github.com/Michael-A-Kuykendall/muxide) [[muxide](https://crates.io/crates/muxide)] - Мультиплексор MP4 на чистом Rust без внешних зависимостей, записывающий стандарт-совместимый MP4 из закодированных кадров.
* [mlm-games/Miniter](https://github.com/mlm-games/Miniter) - Нелинейный видеоредактор (обрезка, склейка, маски, ключевые кадры, экспорт) для Linux, Android и веба; крейты бэкенда можно использовать с crates.io
* [open-subs/opensubs](https://github.com/open-subs/opensubs) - Генератор субтитров, работающий в браузере: транскрибация Whisper на устройстве и движок на Rust, скомпилированный в WebAssembly, для сегментации субтитров, переноса строк и оформления
* [pedronalis/rpv](https://github.com/pedronalis/rpv) - Локальный видеоплеер для фильмов, сериалов и аниме в Windows и Linux с собственными демуксерами, декодерами и compute-шейдерами Vulkan 1.3 (без FFmpeg): сохраняет зернистость плёнки, восстановление аниме с усилением 2x, интерполяцию панорам камеры и субтитры ASS. [![CI](https://github.com/pedronalis/rpv/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/pedronalis/rpv/actions/workflows/ci.yml)
* [polblancoo/tubetui](https://github.com/polblancoo/tubetui) [[tubetui](https://crates.io/crates/tubetui)] - YouTube и локальные видео и музыка в терминале, создано на ratatui и mpv [![release](https://github.com/polblancoo/tubetui/actions/workflows/release.yml/badge.svg)](https://github.com/polblancoo/tubetui/actions/workflows/release.yml)
* [storytold/effectcraft](https://github.com/storytold/effectcraft) - Открытая реализация Adobe After Effects с нуля (clean-room) для моушн-графики и визуальных эффектов, написанная на чистом Rust.
* [vidmerger](https://github.com/TGotwig/vidmerger) - Объединение видео- и аудиофайлов через CLI
* [vuiodev/vuio](https://github.com/vuiodev/vuio) - Медиасервер DLNA с поддержкой Linux, macOS, Windows и Docker
* [xiph/rav1e](https://github.com/xiph/rav1e) - Самый быстрый и безопасный кодировщик AV1.
* [yuxino/mimi](https://github.com/yuxino/mimi) - Живой двуязычный оверлей субтитров для видео и трансляций, созданный на Rust и Tauri. [![CI](https://github.com/yuxino/mimi/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yuxino/mimi/actions/workflows/ci.yml)

### Виртуализация

* [anclav-dev/anclav](https://github.com/anclav-dev/anclav) - Изолированный менеджер рабочих сред на Linux microVM для AI-кодинг-агентов со связанным libkrun, сетевой стек smoltcp в пользовательском пространстве и встроенным браузером. [anclav](https://anclav.sh) [![GitHub release](https://img.shields.io/github/v/release/anclav-dev/anclav)](https://github.com/anclav-dev/anclav/releases)
* [boxd-sh/virtax](https://github.com/boxd-sh/virtax) - Платформа виртуализации с открытым исходным кодом, включающая собственный гипервизор microVM, оркестрацию, хранилище и сеть под единым API [![GitHub release](https://img.shields.io/github/v/release/boxd-sh/virtax)](https://github.com/boxd-sh/virtax/releases)
* [firecracker-microvm/firecracker](https://github.com/firecracker-microvm/firecracker) - Лёгкая виртуальная машина для контейнерных нагрузок [Firecracker Microvm](https://firecracker-microvm.github.io/)
* [kata-containers/kata-containers](https://github.com/kata-containers/kata-containers) - Реализация лёгких виртуальных машин (VM), которые ощущаются и работают как контейнеры, но дают изоляцию нагрузок и преимущества безопасности виртуальных машин.
* [libracoder/kiri](https://github.com/libracoder/kiri) - Небольшой быстрый рантайм контейнеров для macOS, Windows и Linux, запускающий образы Docker в крошечной виртуальной машине Linux и работающий по API Docker Engine [![GitHub release](https://img.shields.io/github/v/release/libracoder/kiri)](https://github.com/libracoder/kiri/releases)
* [superradcompany/microsandbox](https://github.com/superradcompany/microsandbox) - Лёгкая библиотека песочниц на microVM для запуска изолированного выполнения кода за миллисекунды. Поддерживает SDK для Rust, Python и TypeScript с контейнерными образами, совместимыми с OCI. [![GitHub release](https://img.shields.io/github/v/release/superradcompany/microsandbox?include_prereleases)](https://github.com/superradcompany/microsandbox/releases)
* [tailhook/vagga](https://github.com/tailhook/vagga) - Инструмент контейнеризации без демонов
* [terrarium-sh/terrarium](https://github.com/terrarium-sh/terrarium) - Переносимая минимальная песочка на microVM для агентов и инструментов разработки в Linux, macOS и Windows [Terrarium](https://terrarium.sh/) [![GitHub release](https://img.shields.io/github/v/release/terrarium-sh/terrarium)](https://github.com/terrarium-sh/terrarium/releases) [![build badge](https://github.com/terrarium-sh/terrarium/actions/workflows/build.yml/badge.svg)](https://github.com/terrarium-sh/terrarium/actions)
* [youki-dev/youki](https://github.com/youki-dev/youki) - Рантайм контейнеров [![build badge](https://github.com/youki-dev/youki/actions/workflows/basic.yml/badge.svg)](https://github.com/youki-dev/youki/actions)
* [zhs852/thufur](https://github.com/zhs852/thufur) - Современные виртуальные машины с ускоренной графикой, межархитектурной трансляцией и поддержкой MCP [![GitHub release](https://img.shields.io/github/v/release/zhs852/thufur)](https://github.com/zhs852/thufur/releases) [![CI](https://github.com/zhs852/thufur/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/zhs852/thufur/actions/workflows/ci.yml)

### Веб

* [0xMassi/webclaw](https://github.com/0xMassi/webclaw) - Извлечение веб-контента для LLM с TLS-отпечатками, MCP-сервером и без необходимости в браузере [![CI](https://github.com/0xMassi/webclaw/actions/workflows/ci.yml/badge.svg)](https://github.com/0xMassi/webclaw/actions)
* [agrinman/tunnelto](https://github.com/agrinman/tunnelto) [[tunnelto](https://crates.io/crates/tunnelto)] - Позволяет вывести локально запущенный веб-сервер в интернет по публичному URL.
* [cfal/tobaru](https://github.com/cfal/tobaru) - Пересылка портов с белыми списками, маршрутизацией по правилам IP и TLS SNI/ALPN, поддержкой iptables, круговой пересылкой (балансировкой нагрузки) и горячей перезагрузкой конфигурации.
* [donutbrowser/donutbrowser](https://github.com/donutbrowser/donutbrowser) - Браузер-антидетект с открытым исходным кодом: неограниченные изолированные профили, движки Chromium/Firefox, подмена отпечатков, поддержка прокси и VPN, локальный API и MCP-сервер, сквозное шифрование облачной синхронизации. [![GitHub release](https://img.shields.io/github/v/release/zhom/donutbrowser)](https://github.com/donutbrowser/donutbrowser/releases)
* [hook0/hook0](https://github.com/hook0/hook0) - Открытая платформа «webhooks-as-a-service», упрощающая отправку вебхуков для разработчиков SaaS
* [hyscaler/HyScribe](https://github.com/hyscaler/HyScribe) - Замена WordPress, обслуживающая существующую базу данных WordPress и wp-content из одного исполняемого файла (ранний выпуск, ещё не готов к продакшену) [![CI](https://github.com/hyscaler/HyScribe/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hyscaler/HyScribe/actions/workflows/ci.yml)
* [importantimport/hatsu](https://github.com/importantimport/hatsu) - 🩵 Саморазмещаемый и полностью автоматизированный мост ActivityPub для статических сайтов. [![release](https://github.com/importantimport/hatsu/actions/workflows/release.yml/badge.svg)](https://github.com/importantimport/hatsu/actions/workflows/release.yml)
* [IndexFlowing/IndexFlow-core](https://github.com/IndexFlowing/IndexFlow-core) - Саморазмещаемая инфраструктура SEO-индексации для управления картами сайтов, отправки URL и индексации в поисковых системах.
* [JackUait/blok](https://github.com/JackUait/blok) [[blok-server](https://crates.io/crates/blok-server)] - Саморазмещаемый документ-сервер для Blok — блочного редактора в стиле Notion: хранилище, загрузки и совместное редактирование в реальном времени [![CI](https://github.com/JackUait/blok/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/JackUait/blok/actions/workflows/ci.yml)
* [janreges/siteone-crawler](https://github.com/janreges/siteone-crawler) [[siteone-crawler](https://crates.io/crates/siteone-crawler)] - Всё в одном:
   обход и аудит сайтов, офлайн-архивация и экспорт в Markdown, готовый для AI, с контролем качества на этапе CI/CD
  [![CI](https://github.com/janreges/siteone-crawler/workflows/CI/badge.svg)](https://github.com/janreges/siteone-crawler/actions)
* [konippi/servo-fetch](https://github.com/konippi/servo-fetch) - Самодостаточный браузерный движок, который загружает, рендерит и извлекает веб-контент в формате Markdown, JSON или скриншотов — без Chromium и API-ключа. CLI, Python, MCP-сервер. [![CI](https://github.com/konippi/servo-fetch/actions/workflows/ci.yml/badge.svg)](https://github.com/konippi/servo-fetch/actions/workflows/ci.yml)
* [LemmyNet/lemmy](https://github.com/LemmyNet/lemmy) - Агрегатор ссылок / клон Reddit для федевселенной [![Build Status](https://cloud.drone.io/api/badges/LemmyNet/lemmy/status.svg)](https://cloud.drone.io/LemmyNet/lemmy)
* [MASQ-Project/Node](https://github.com/MASQ-Project/Node) - ПО MASQ Node создаёт децентрализованную меш-сеть узлов, дающую пользователям по всему миру доступ к обычному интернет-контенту — следующая эволюция технологий после Tor и VPN [![build badge](https://github.com/MASQ-Project/Node/actions/workflows/ci-matrix.yml/badge.svg)](https://github.com/MASQ-Project/Node/actions)
* [Plume-org/Plume](https://github.com/Plume-org/Plume) - Блоговое приложение с федерацией через ActivityPub
* [Redlib](https://github.com/redlib-org/redlib) - Приватная альтернативная фронт-оболочка для Reddit, уходящая корнями в [Libreddit](https://github.com/libreddit/libreddit)
* [SandeepAi369/SearchWala](https://github.com/SandeepAi369/SearchWala) [[searchwala](https://crates.io/crates/searchwala)] - Приватная саморазмещаемая метапоисковая система, веб-скрапер и MCP-сервер без зависимостей, работающие в 19 веб-, новостных и научных поисковых системах, с консенсусным ранжированием между движками, контролем доменов и необязательным синтезом на LLM по схеме BYOK. [![CI](https://github.com/SandeepAi369/SearchWala/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SandeepAi369/SearchWala/actions/workflows/ci.yml)
* [shouya/rss-funnel](https://github.com/shouya/rss-funnel) - Модульная система конвейерной обработки RSS.
* [SinTan1729/Chhoto URL](https://github.com/SinTan1729/chhoto-url) - Простой, сверхбыстрый саморазмещаемый сокращатель URL без ненужных функций.[![release](https://github.com/SinTan1729/chhoto-url/actions/workflows/docker-release.yml/badge.svg)](https://github.com/SinTan1729/chhoto-url/actions/workflows/docker-release.yml)
* [Stoatchat](https://github.com/stoatchat/stoatchat) - Чат-платформа с приоритетом пользователя, созданная на современных веб-технологиях.
* [YOLOW92/pagesift](https://github.com/YOLOW92/pagesift) [[pagesift](https://crates.io/crates/pagesift)] - Движок веб-контента для AI-агентов и конвейеров LLM: обход сайтов и извлечение основного контента в чистый Markdown и структурированные данные в одном исполняемом файле, с API, совместимым с Firecrawl, и MCP-сервером. [![CI](https://github.com/YOLOW92/pagesift/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/YOLOW92/pagesift/actions/workflows/ci.yml)

### Веб-серверы

* [biandratti/huginn-proxy](https://github.com/biandratti/huginn-proxy) - Обратный прокси, пересылающий бэкендам открытые стандартные отпечатки (JA4 TLS, Akamai HTTP/2 и p0f TCP через программу XDP/TC eBPF) в виде заголовков [![CI](https://github.com/biandratti/huginn-proxy/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/biandratti/huginn-proxy/actions/workflows/ci.yml)
* [cloudflare/pingora](https://github.com/cloudflare/pingora) - Библиотека для создания быстрых, надёжных и эволюционирующих сетевых служб.
* [dorianverlaine/pingclair](https://github.com/dorianverlaine/pingclair) - Веб-сервер и обратный прокси на базе Cloudflare Pingora с языком конфигурации, совместимым с Caddyfile, автоматическим HTTPS, HTTP/1.1, HTTP/2 и HTTP/3, балансировкой нагрузки и раздачей статических файлов. [![CI](https://github.com/dorianverlaine/pingclair/actions/workflows/blocking-ci.yml/badge.svg?branch=main)](https://github.com/dorianverlaine/pingclair/actions/workflows/blocking-ci.yml?query=branch%3Amain)
* [emanuele-em/proxelar](https://github.com/emanuele-em/proxelar) - MITM-прокси 🦀! Набор инструментов для HTTP/1, HTTP/2 и WebSockets со возможностями SSL/TLS [![Rust](https://github.com/emanuele-em/proxelar/actions/workflows/autofix.yml/badge.svg)](https://github.com/emanuele-em/proxelar/actions)
* [ferronweb/ferron](https://github.com/ferronweb/ferron) - Быстрый современный веб-сервер, созданный для отладки в продакшене. [![Rust (Ferron 3.x)](https://github.com/ferronweb/ferron/actions/workflows/rust.yml/badge.svg)](https://github.com/ferronweb/ferron/actions/workflows/rust.yml)
* [hyperlane-dev/hyperlane](https://github.com/hyperlane-dev/hyperlane) [[hyperlane](https://crates.io/crates/hyperlane)] - Высокопроизводительный кроссплатформенный асинхронный веб-фреймворк на Rust поверх Tokio с HTTP/1.x, HTTP/2, HTTP/3, «сырым» TCP, промежуточным ПО и необязательными плагинами WebSocket и SSE. [![CI](https://github.com/hyperlane-dev/hyperlane/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/hyperlane-dev/hyperlane/actions/workflows/rust.yml?query=branch%3Amaster)
* [inbjo/MirrorProxy](https://github.com/inbjo/MirrorProxy) - Саморазмещаемый кэширующий прокси для реестров пакетов, контейнерных образов и загрузки исходников, с веб-консолью и кроссплатформенным CLI. [![CI](https://github.com/inbjo/MirrorProxy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/inbjo/MirrorProxy/actions/workflows/ci.yml)
* [Limatura/tessera](https://github.com/Limatura/tessera) - Саморазмещаемый обмен файлами и заметками с самоочисткой, временными ссылками, лимитами загрузок и клиентом CLI/TUI. [![CI](https://github.com/Limatura/tessera/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/Limatura/tessera/actions/workflows/rust.yml)
* [Mini RPS](https://github.com/marcodpt/minirps) - Мини-сервер обратного прокси, HTTPS, CORS, раздача статических файлов и движок шаблонов (minijinja) [crates.io](https://crates.io/crates/minirps)
* [mu-arch/skyfolder](https://github.com/mu-arch/skyfolder) - 🪂 Красивый сервер HTTP/BitTorrent без хлопот. Безопасный — с GUI — красивый — быстрый
* [mufeedvh/binserve](https://github.com/mufeedvh/binserve) - Сверхбыстрый статический веб-сервер с маршрутизацией, шаблонами и безопасностью в одном исполняемом файле, настраиваемый без единой строчки кода [![build badge](https://github.com/mufeedvh/binserve/actions/workflows/build.yml/badge.svg)](https://github.com/mufeedvh/binserve/actions)
* [orhun/rustypaste](https://github.com/orhun/rustypaste) - Минимальный сервис загрузки файлов и паст ![https://github.com/orhun/rustypaste/actions](https://img.shields.io/github/actions/workflow/status/orhun/rustypaste/ci.yml?branch=master&label=build)
* [plabayo/rama](https://github.com/plabayo/rama) - Модульный фреймворк служб для пересылки и преобразования сетевых пакетов; используется для создания веб-клиентов, серверов и — прежде всего — прокси
* [ronanyeah/rust-hasura](https://github.com/ronanyeah/rust-hasura) - Демонстрация того, как сервер GraphQL можно использовать в качестве удалённой схемы с [Hasura](https://hasura.io/) ![Rust](https://github.com/ronanyeah/rust-hasura/workflows/Rust/badge.svg?branch=master)
* [static-web-server](https://github.com/static-web-server/static-web-server) - Сверхбыстрый асинхронный веб-сервер для раздачи статических файлов. ⚡ [![CI](https://github.com/static-web-server/static-web-server/actions/workflows/devel.yml/badge.svg)](https://github.com/static-web-server/static-web-server/actions/workflows/devel.yml?query=branch%3Amaster)
* [svenstaro/miniserve](https://github.com/svenstaro/miniserve) - Небольшой самодостаточный кроссплатформенный CLI-инструмент: просто возьмите бинарник и раздавайте файлы по HTTP [![build badge](https://github.com/svenstaro/miniserve/workflows/CI/badge.svg?branch=master)](https://github.com/svenstaro/miniserve/actions)
* [thecoshman/http](https://github.com/thecoshman/http) - Host These Things Please — базовый HTTP-сервер для быстрой и простой раздачи папки
* [TheWaWaR/simple-http-server](https://github.com/TheWaWaR/simple-http-server) - простой статический HTTP-сервер
* [vetis-server/vetis](https://github.com/vetis-server/vetis) - Сверхбыстрый минималистичный HTTP-сервер, созданный для современных приложений на Rust. Обеспечивает виртуальные хосты, SNI, статический контент, обратный прокси, HTTP 1/2/3 и асинхронные рантаймы Tokio или Smol!
* [vproxy/0x676e67](https://github.com/0x676e67/vproxy) - Быстрый асинхронный HTTP/Socks5-прокси на Rust

### Автоматизация рабочих процессов

* [chongyangzhang92-hub/codex-go](https://github.com/chongyangzhang92-hub/codex-go) - Android-приложение, работающее на устройстве: ядро-мост агента и MCP на Rust 2024 в сочетании с нативным ARM64 Codex CLI и фоновым движком автоматизации GUI VirtualDisplay (визуальная привязка Set-of-Mark, Shizuku/беспроводный ADB в одно касание, живое переключение нескольких моделей по BYOK). [![CI](https://github.com/chongyangzhang92-hub/codex-go/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/chongyangzhang92-hub/codex-go/actions/workflows/ci.yml)
* [cowork-forge](https://github.com/sopaco/cowork-forge) - Мультиагентная платформа нового поколения, оркестрирующая специализированных агентов через 7-этапный конвейер для превращения идей в готовое к продакшену ПО. [![release](https://img.shields.io/github/actions/workflow/status/sopaco/cowork-forge/rust.yml?label=Build)](https://github.com/sopaco/cowork-forge/actions/workflows/release.yml)
* [dali-benothmen/woml](https://github.com/dali-benothmen/woml) - WOML (Workflow Orchestration Markup Language) — язык разметки для автоматизации рабочих процессов с ядром выполнения на Rust. Читается как HTML, версионируется как код, мощен как JavaScript — никакой «спагетти» из визуальных конструкторов и никаких ограничений на то, что может делать шаг. [![release](https://github.com/dali-benothmen/woml/actions/workflows/release.yml/badge.svg)](https://github.com/dali-benothmen/woml/actions/workflows/release.yml)
* [Derrors/iphone-control](https://github.com/Derrors/iphone-control) - Демон, MCP-сервер и живой просмотр в браузере в одном бинарнике, позволяющие AI-агентам управлять настоящими iPhone и iPad по USB или Wi-Fi с Linux или macOS без Xcode и джейлбрейка (нативные AX/HID и видео 60 к/с на iOS 27+, автоматическое переподписание WDA на iOS 17–26), с параллельными экземплярами для нескольких устройств, живым управлением задачами и защитой через подтверждения. [![CI](https://github.com/Derrors/iphone-control/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Derrors/iphone-control/actions/workflows/ci.yml)
* [holon-run/holon](https://github.com/holon-run/holon) [[holon](https://crates.io/crates/holon)] - Локально-ориентированный верстак на Rust для постоянно активных AI-агентов с явными элементами работы, событийным ожиданием и пробуждением и изолированными git worktree. [![CI](https://github.com/holon-run/holon/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/holon-run/holon/actions/workflows/ci.yml)
* [julianosig/easi.run](https://github.com/julianosig/easi.run) - Саморазмещаемый Chrome для AI-агентов через MCP/REST, с живым просмотром и перехватом управления человеком. Только AGPL-3.0. [![CI](https://github.com/julianosig/easi.run/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/julianosig/easi.run/actions/workflows/ci.yml)
* [lymvista/DeskDive](https://github.com/lymvista/DeskDive) - Нативный десктопный агент на Rust и stdio MCP-сервер в одном бинарнике для управления Linux, macOS и Windows с любой облачной или локальной моделью, с оверлеями, исключёнными из захвата, мгновенным перехватом физической мыши и клавиатуры и локальным шлюзом подтверждения Confirm. [![CI](https://github.com/lymvista/DeskDive/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/lymvista/DeskDive/actions/workflows/ci.yml)
* [slothflowlabs/duckle](https://github.com/slothflowlabs/duckle) - Визуальная студия данных с открытым исходным кодом (ETL/ELT), полностью работающая на DuckDB. Перетащите источники, преобразования и приёмники на холст — и она скомпилируется в простой SQL DuckDB; 300+ коннекторов и встроенный MCP-сервер. [![release](https://github.com/slothflowlabs/duckle/actions/workflows/release.yml/badge.svg)](https://github.com/slothflowlabs/duckle/actions/workflows/release.yml)

## Инструменты разработки

* [7df-lab/devo](https://github.com/7df-lab/devo) - Лёгкий агент для программирования, не привязанный к конкретной модели, работающий в виде одного бинарного файла. Быстрый, экономичный по токенам и хорошо настраиваемый. [![CI](https://github.com/7df-lab/devo/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/7df-lab/devo/actions/workflows/ci.yml)
* [aaif-goose/goose](https://github.com/aaif-goose/goose) - Открытый локальный AI-агент, автоматизирующий инженерные задачи.
* [agavra/tuicr](https://github.com/agavra/tuicr) [[tuicr](https://crates.io/crates/tuicr)] - TUI-инструмент ревью кода с привязками клавиш vim. Непрерывный просмотр diff, комментарии в стиле PR и экспорт в GitHub/GitLab/буфер обмена. Поддерживает git, jj и mercurial. [![Crates.io](https://img.shields.io/crates/v/tuicr)](https://crates.io/crates/tuicr)
* [armgabrielyan/deadbranch](https://github.com/armgabrielyan/deadbranch) [[deadbranch](https://crates.io/crates/deadbranch)] - Безопасная очистка устаревших git-веток [![CI](https://github.com/armgabrielyan/deadbranch/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/armgabrielyan/deadbranch/actions/workflows/ci.yml)
* [astral-sh/uv](https://github.com/astral-sh/uv) [[uv](https://crates.io/crates/uv)] - Экстремально быстрый менеджер пакетов и проектов Python, написанный на Rust. [![CI](https://github.com/astral-sh/uv/workflows/CI/badge.svg)](https://github.com/astral-sh/uv/actions)
* [ATAC](https://github.com/Julien-cpsn/ATAC) - Полнофункциональный TUI-клиент API, написанный на Rust. ATAC бесплатен, имеет открытый исходный код, работает офлайн и не требует учётной записи.
* [bacon](https://github.com/Canop/bacon) - фоновый проверяльщик rust-кода, похожий на cargo-watch
* [biome](https://github.com/biomejs/biome) - Инструментарий для веб-проектов, призванный обеспечить средства их поддержки. Biome предлагает форматировщик и линтер, доступные через CLI и LSP
* [borenchan/sdkmate](https://github.com/borenchan/sdkmate) - Кроссплатформенный менеджер версий SDK с нативным настольным приложением на GPUI и портативным однобинарным CLI; управляет 40+ комплектов инструментов (Java, Node.js, Python, Go, ...) с закреплением версий на уровне проекта. [![CI](https://github.com/borenchan/sdkmate/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/borenchan/sdkmate/actions/workflows/ci.yml)
* [btsouth/toolport](https://github.com/btsouth/toolport) - Проверяет каждый агент для программирования на вашей машине (Claude Code, Codex, Cursor, OpenCode и другие) на наличие API-ключей открытым текстом, MCP-серверы, различающиеся у разных агентов, неработающие скиллы и контекст запуска одной командой `npx @toolport/cli`. Также локальный MCP-шлюз и настольное приложение. [![CI](https://github.com/btsouth/toolport/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/btsouth/toolport/actions/workflows/ci.yml)
* [cachix/devenv](https://github.com/cachix/devenv) - Быстрые, декларативные, воспроизводимые и композируемые среды разработки на основе Nix [![CI](https://github.com/cachix/devenv/actions/workflows/release.yml/badge.svg)](https://github.com/cachix/devenv/actions/workflows/release.yml)
* [chobitsX/githalo](https://github.com/chobitsX/githalo) - Нативный настольный Git-клиент, построенный на Rust и GPUI, с групповой панелью синхронизации нескольких репозиториев, интерактивным rebase, редактором конфликтов с тремя сторонами, добавлением отдельных фрагментов (hunks), Shelf и полноценной поддержкой Git worktrees. [![CI](https://github.com/chobitsX/githalo/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/chobitsX/githalo/actions/workflows/ci.yml)
* [claudectl](https://github.com/mercurialsolo/claudectl) [[claudectl](https://crates.io/crates/claudectl)] - Автопилот для Claude Code с локальным LLM-мозгом (ollama/llama.cpp/vLLM), который учится автоматически подтверждать или отклонять вызовы инструментов. Оркестрация нескольких сессий, мониторинг состояния, контроль расходов. [![CI](https://github.com/mercurialsolo/claudectl/actions/workflows/ci.yml/badge.svg)](https://github.com/mercurialsolo/claudectl/actions/workflows/ci.yml)
* [clippy](https://crates.io/crates/clippy) - Линты для Rust
* [clog-tool/clog-cli](https://github.com/clog-tool/clog-cli) - генерирует changelog из метаданных git ([conventional changelog](https://blog.thoughtram.io/announcements/tools/2014/09/18/announcing-clog-a-conventional-changelog-generator-for-the-rest-of-us.html))
* [cloudflare/foundations](https://github.com/cloudflare/foundations) - Foundations — модульная библиотека Rust, разработанная для масштабирования программ под распределённые системы уровня продакшн.
* [cordx56/rustowl](https://github.com/cordx56/rustowl) [[rustowl](https://crates.io/crates/rustowl)] - Визуализация владения и времени жизни в Rust [![CI](https://github.com/cordx56/rustowl/actions/workflows/checks.yml/badge.svg?branch=main)](https://github.com/cordx56/rustowl/actions/workflows/checks.yml)
* [create-rust-app](https://github.com/Wulf/create-rust-app) - Настройка современного веб-приложения rust+react одной командой. [![crate](https://img.shields.io/crates/v/create-rust-app.svg)](https://crates.io/crates/create-rust-app)
* [dan-t/rusty-tags](https://github.com/dan-t/rusty-tags) - создаёт ctags/etags для cargo-проекта и всех его зависимостей
* [datanymizer/datanymizer](https://github.com/datanymizer/datanymizer) - Мощный анонимизатор баз данных с гибкими правилами [![build badge](https://github.com/datanymizer/datanymizer/workflows/CI/badge.svg?branch=main)](https://github.com/datanymizer/datanymizer/actions?query=workflow%3ACI+branch%3Amain)
* [delta](https://crates.io/crates/git-delta) - Подсветка синтаксиса для вывода git и diff[![build badge](https://github.com/dandavison/delta/actions/workflows/ci.yml/badge.svg)](https://github.com/dandavison/delta//actions)
* [dotenv-linter](https://github.com/dotenv-linter/dotenv-linter) - Линтер для `.env` файлов [![build badge](https://github.com/dotenv-linter/dotenv-linter/actions/workflows/ci.yml/badge.svg)](https://github.com/dotenv-linter/dotenv-linter/actions?query=workflow%3ACI+branch%3Amaster)
* [enroute-sh/enroute](https://github.com/enroute-sh/enroute) - Программируемая git-инфраструктура поверх объектного хранилища
* [envio](https://github.com/humblepenguinn/envio) - Современный и безопасный CLI-инструмент для управления переменными окружения [![build badge](https://github.com/humblepenguinn/envio/actions/workflows/CICD.yml/badge.svg?branch=main)](https://github.com/humblepenguinn/envio/actions/workflows/CICD.yml)
* [erkamyaman/sleepytoken](https://github.com/erkamyaman/sleepytoken) [[sleepytoken](https://crates.io/crates/sleepytoken)] - Запускает ваших агентов для программирования на ночь с задачами из ваших собственных заметок и сессий, пока не исчерпаются лимиты использования. [![build badge](https://github.com/erkamyaman/sleepytoken/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/erkamyaman/sleepytoken/actions/workflows/ci.yml)
* [Feel-ix-343/markdown-oxide](https://github.com/Feel-ix-343/markdown-oxide) - Сервер языка Markdown для PKM с поддержкой wikilink-ссылок, обратных ссылок и ежедневных заметок в стиле Obsidian для Neovim, VSCode, Zed, Helix и Kakoune
* [FerrLabs/FerrFlow](https://github.com/FerrLabs/FerrFlow) [[ferrflow](https://crates.io/crates/ferrflow)] - Семантическое версионирование, changelog и помеченные релизы на основе Conventional Commits, с поддержкой монорепозиториев и 16 форматов файлов версий [![build badge](https://github.com/FerrLabs/FerrFlow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/FerrLabs/FerrFlow/actions/workflows/ci.yml)
* [FerrLabs/LFSX](https://github.com/FerrLabs/LFSX) [[lfsx-server](https://crates.io/crates/lfsx-server)] - Self-hosted сервер Git LFS, который дедуплицирует объекты между репозиториями, сжимает и при необходимости шифрует их на диске, поддерживает блокировку файлов и делегирует права доступа GitHub, GitLab, Gitea или Forgejo [![build badge](https://github.com/FerrLabs/LFSX/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/FerrLabs/LFSX/actions/workflows/ci.yml)
* [Flox](https://github.com/flox/flox) - Flox — это одновременно виртуальное окружение и менеджер пакетов.
* [forgecode](https://github.com/tailcallhq/forgecode) - Терминальный AI-программист-напарник для генерации и редактирования кода. [![Website](https://img.shields.io/badge/website-forgecode.dev-blue)](https://forgecode.dev/)
* [frolic](https://github.com/frolicflow/Frolic) - API-слой для построения клиентских дашбордов в 10 раз быстрее
* [fw](https://github.com/brocode/fw) - инструмент повышения продуктивности работы с рабочими пространствами [![Rust](https://github.com/brocode/fw/actions/workflows/rust.yml/badge.svg)](https://github.com/brocode/fw/actions/workflows/rust.yml)
* [fzf-make](https://github.com/kyu08/fzf-make) [[fzf-make](https://crates.io/crates/fzf-make)] - Инструмент командной строки, выполняющий цель make с помощью нечёткого поиска (fuzzy finder) с окном предпросмотра. [![crates.io](https://img.shields.io/crates/v/fzf-make?style=flatflat-square)](https://crates.io/crates/fzf-make)
* [gbenm/fire](https://github.com/gbenm/fire) [[fire-cli](https://crates.io/crates/fire-cli)] - Задачераннер на основе конфигурации: команды YAML с динамическим дополнением в shell, отсоединяемыми pty-сессиями и MCP-сервером, чтобы AI-агенты запускали команды вашего проекта [![build badge](https://github.com/gbenm/fire/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gbenm/fire/actions/workflows/ci.yml)
* [geiger](https://github.com/geiger-rs/cargo-geiger) - Программа, перечисляющая статистику по использованию unsafe-кода в crate и всех его зависимостях [![Build Status](https://dev.azure.com/cargo-geiger/cargo-geiger/_apis/build/status/geiger-rs.cargo-geiger?branchName=master)](https://dev.azure.com/cargo-geiger/cargo-geiger/_build/latest?definitionId=1&branchName=master)
* [git-cliff](https://github.com/orhun/git-cliff) - Высоконастраиваемый генератор changelog, следующий спецификации Conventional Commits ![https://github.com/orhun/git-cliff/actions](https://img.shields.io/github/actions/workflow/status/orhun/git-cliff/ci.yml?branch=main&label=build)
* [git-journal](https://github.com/saschagrunert/git-journal/) - Фреймворк генерации сообщений о коммитах Git и changelog
* [git-time-machine](https://github.com/dinakars777/git-time-machine) - Наглядный TUI для git reflog, позволяющий отменять ошибки git [![crate](https://img.shields.io/crates/v/git-time-machine.svg)](https://crates.io/crates/git-time-machine) [![build badge](https://github.com/dinakars777/git-time-machine/actions/workflows/rust.yml/badge.svg)](https://github.com/dinakars777/git-time-machine/actions/workflows/rust.yml)
* [GitoxideLabs/gitoxide](https://github.com/GitoxideLabs/gitoxide) [[gix](https://crates.io/crates/gix)] - Реализация Git на чистом Rust с высокопроизводительными служебными crate и CLI-инструментами для clone, fetch, status, diff, commit, config, refs и другого. [![CI](https://github.com/GitoxideLabs/gitoxide/workflows/ci/badge.svg)](https://github.com/GitoxideLabs/gitoxide/actions)
* [gug007/lpm](https://github.com/gug007/lpm) - Настольное приложение и CLI, которые запускают, останавливают и дублируют локальные dev-проекты, с встроенным терминалом для запуска агентов программирования вроде Claude Code и Codex рядом со службами каждого проекта [![build badge](https://github.com/gug007/lpm/actions/workflows/desktop-ci.yml/badge.svg?branch=main)](https://github.com/gug007/lpm/actions/workflows/desktop-ci.yml)
* [gvcgo/version-manager](https://github.com/gvcgo/version-manager) - Кроссплатформенный менеджер версий SDK с закреплением версий на уровне проекта и изоляцией сессий. [![CI](https://github.com/gvcgo/version-manager/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gvcgo/version-manager/actions/workflows/ci.yml)
* [hot-lib-reloader](https://github.com/rksm/hot-lib-reloader-rs) - Горячая перезагрузка Rust-кода [![build badge](https://github.com/rksm/hot-lib-reloader-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/rksm/hot-lib-reloader-rs/actions/workflows/ci.yml)
* [HyunSeob/iphone-cli](https://github.com/HyunSeob/iphone-cli) [[iphone-cli](https://crates.io/crates/iphone-cli)] - Однобинарный CLI и MCP-сервер, позволяющие AI-агентам читать и управлять приложениями на настоящем iPhone (iOS 27+) через дерево доступности без Xcode и WebDriverAgent. [![CI](https://github.com/HyunSeob/iphone-cli/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/HyunSeob/iphone-cli/actions/workflows/ci.yml)
* [intelli-shell](https://github.com/lasantosr/intelli-shell) - Закладки на команды с заполнителями плюс поиск или автодополнение в любой момент [![crate](https://img.shields.io/crates/v/intelli-shell.svg)](https://crates.io/crates/intelli-shell) [![build badge](https://github.com/lasantosr/intelli-shell/actions/workflows/release.yml/badge.svg)](https://github.com/lasantosr/intelli-shell/actions/workflows/release.yml)
* [j178/prek](https://github.com/j178/prek) - Более быстрая, не зависящая от зависимостей и полностью совместимая замена pre-commit, написанная на Rust.
* [jj-vcs/jj](https://github.com/jj-vcs/jj) - Система контроля версий, совместимая с Git, с чистым CLI, полноценной обработкой конфликтов и автоматическим rebasing [![Release](https://img.shields.io/github/v/release/martinvonz/jj)](https://github.com/jj-vcs/jj/releases)
* [just](https://github.com/casey/just) - Удобный запускатель команд для задач проекта
* [koorchik/swarmy](https://github.com/koorchik/swarmy) [[swarmy](https://crates.io/crates/swarmy)] - Терминальная панель мониторинга в реальном времени для агентов программирования (Claude Code, Codex, Antigravity): каждый агент и субагент вживую, расходы по ценам API и недельные лимиты по проектам [![CI](https://github.com/koorchik/swarmy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/koorchik/swarmy/actions/workflows/ci.yml)
* [linuztx/alter-zero](https://github.com/linuztx/alter-zero) - Экономичный по RAM и CPU терминальный каркас агента для программирования, кибербезопасности и автоматизации [![CI](https://github.com/linuztx/alter-zero/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/linuztx/alter-zero/actions/workflows/ci.yml)
* [mask](https://github.com/jacobdeichert/mask) - Задачераннер для CLI, определяемый простым markdown-файлом [![build badge](https://github.com/jacobdeichert/mask/workflows/CI/badge.svg?branch=master)](https://github.com/jacobdeichert/mask/actions?query=workflow%3ACI)
* [mise](https://github.com/jdx/mise) [[mise](https://crates.io/crates/mise)] - Мультиязычный менеджер версий инструментов и запускатель задач; полностью совместимая замена asdf с более высокой производительностью. [![build badge](https://github.com/jdx/mise/actions/workflows/test.yml/badge.svg)](https://github.com/jdx/mise/actions/workflows/test.yml)
* [Module Linker](https://github.com/fiatjaf/module-linker) - Расширение, добавляющее ссылки `<a>` к упоминаниям в инструкциях `mod`, `use` и `extern crate` на GitHub.
* [mokevnin/heavy](https://github.com/mokevnin/heavy) [[heavy](https://crates.io/crates/heavy)] - Системный семафор подсчёта для тяжёлых команд: тесты, проверки типов и сборки, запускаемые параллельными агентами программирования и чекаутами, выполняются по очереди, не перегружая машину [![CI](https://github.com/mokevnin/heavy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mokevnin/heavy/actions/workflows/ci.yml)
* [Muvon/octocode](https://github.com/Muvon/octocode) [[octocode](https://crates.io/crates/octocode)] - Семантический индексатор кода с графом знаний GraphRAG и MCP-сервером. Парсинг AST через tree-sitter, структурный поиск ast-grep, векторное хранилище LanceDB, просмотр подписей кода. Режимы CLI + MCP-сервер для AI-ассистентов вроде Claude/Cursor/Windsurf. [![CI](https://github.com/Muvon/octocode/actions/workflows/ci.yml/badge.svg)](https://github.com/Muvon/octocode/actions/workflows/ci.yml)
* [persiyanov/herdr-reviewr](https://github.com/persiyanov/herdr-reviewr) - Терминальная панель для ревью diff агента программирования и отправки комментариев по строкам обратно в Claude Code, Codex, OpenCode или Pi. [![CI](https://github.com/persiyanov/herdr-reviewr/actions/workflows/ci.yml/badge.svg)](https://github.com/persiyanov/herdr-reviewr/actions/workflows/ci.yml)
* [prefix-dev/pixi](https://github.com/prefix-dev/pixi) [[pixi](https://crates.io/crates/pixi)] - Быстрое управление пакетами и инструмент рабочих процессов для многоязычных проектов, построенный поверх экосистемы conda.
* [prettysmartdev/awman](https://github.com/prettysmartdev/awman) - Менеджер рабочих процессов агентов: запускает агентов Claude Code, Codex или Copilot в изолированных контейнерах от задачи до слитого PR, с проектами, охватывающими несколько репозиториев. [![CI](https://github.com/prettysmartdev/awman/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/prettysmartdev/awman/actions/workflows/ci.yml)
* [ptags](https://github.com/dalance/ptags) - Параллельная обёртка universal-ctags для git-репозиториев
* [Racer](https://github.com/racer-rust/racer) - автодополнение кода для Rust
* [rcieri/glab-tui](https://github.com/rcieri/glab-tui) [[glab-tui-crate](https://crates.io/crates/glab-tui-crate)] - TUI для GitLab и GitHub, построенный поверх glab и gh, для управления задачами, merge/pull request, CI-конвейерами, раннерами и релизами [![CI](https://github.com/rcieri/glab-tui/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/rcieri/glab-tui/actions/workflows/rust.yml)
* [reflex-search/reflex](https://github.com/reflex-search/reflex) [[reflex-search](https://crates.io/crates/reflex-search)] - Локально-ориентированный поисковый движок полнотекстового поиска по коду для AI-агентов программирования. Индексация триграммами, запросы менее 100 мс, режим MCP-сервера, 18 языков через tree-sitter.
* [Rust Search Extension](https://github.com/huhu/rust-search-extension) - Удобное расширение браузера для поиска crates и документации в адресной строке (omnibox). [![Build Status](https://github.com/huhu/rust-search-extension/workflows/build/badge.svg?branch=master)](https://github.com/huhu/rust-search-extension/actions)
* [Rustup](https://github.com/rust-lang/rustup) - установщик комплекта инструментов Rust [![build badge](https://github.com/rust-lang/rustup/actions/workflows/ci.yaml/badge.svg)](https://github.com/rust-lang/rustup/actions)
* [scriptisto](https://github.com/igor-petruk/scriptisto) - Языконезависимый «интерпретатор shebang», позволяющий писать однофайловые скрипты на компилируемых языках. [![Build Status](https://cloud.drone.io/api/badges/igor-petruk/scriptisto/status.svg)](https://cloud.drone.io/igor-petruk/scriptisto)
* [sstraus/tuicommander](https://github.com/sstraus/tuicommander) - Настольное рабочее пространство, запускающее множество AI-агентов параллельно, каждый в своём git worktree, с определением состояния агентов, diff, управлением PR и MCP-прокси-хабом [![CI](https://github.com/sstraus/tuicommander/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sstraus/tuicommander/actions/workflows/ci.yml)
* [Terrain](https://github.com/sopaco/terrain) - AI-ориентированное управление инженерными средами, делающее вашу кодовую базу готовой для агентов.
* [typos](https://github.com/crate-ci/typos) [[typos-cli](https://crates.io/crates/typos-cli)] - Проверка правописания в исходном коде
* [usagi/template-rust-backend-with-electron-frontend](https://github.com/usagi/template-rust-backend-with-electron-frontend) - Шаблон проекта для кроссплатформенных настольных приложений, сочетающий нативный бэкенд на Rust (`napi-rs` v3), встроенный скриптовый язык Rhai и фронтенд Electron + React + Vite [![CI](https://github.com/usagi/template-rust-backend-with-electron-frontend/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/usagi/template-rust-backend-with-electron-frontend/actions/workflows/ci.yml)
* [voidzero-dev/vite-plus](https://github.com/voidzero-dev/vite-plus) - Единый инструментарий веб-разработки, объединяющий Vite, Vitest, Oxlint, Rolldown и другое в один CLI на Rust (`vp`)
* [VT Code](https://crates.io/crates/vtcode) - Терминальный агент для программирования, сочетающий современный TUI с глубоким семантическим пониманием кода на основе tree-sitter и ast-grep.
* [Wilfred/difftastic](https://github.com/Wilfred/difftastic) [[difftastic](https://crates.io/crates/difftastic)] - Структурный инструмент сравнения (diff), понимающий синтаксис, с поддержкой 30+ языков программирования
* [y5ez3g/facadecode](https://github.com/y5ez3g/facadecode) - Фреймворк взаимодействия агентов, запускающий CLI-агентов вроде Claude Code и Codex в собственных PTY, позволяющий агентам запускать друг друга, обмениваться сообщениями и читать друг друга через MCP и связывающий машины по SSH; включает панель агентов для VS Code
* [youdie006/sessionwiki](https://github.com/youdie006/sessionwiki) [[sessionwiki](https://crates.io/crates/sessionwiki)] - Поиск по всем AI-сессиям программирования, уже хранящимся на диске (Claude Code, Codex, Gemini CLI, OpenCode и другие), и отслеживание файла до разговора, в котором он был написан. Один локальный бинарный файл, без векторных представлений [![CI](https://github.com/youdie006/sessionwiki/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/youdie006/sessionwiki/actions/workflows/ci.yml)
* [yvgude/lean-ctx](https://github.com/yvgude/lean-ctx) [[lean-ctx](https://crates.io/crates/lean-ctx)] - Среда выполнения контекста для AI-агентов программирования: MCP-сервер и shell hook, сжимающие вывод инструментов и терминала для экономии токенов LLM; парсинг Tree-sitter, кэширование сессий. [![CI](https://github.com/yvgude/lean-ctx/actions/workflows/ci.yml/badge.svg)](https://github.com/yvgude/lean-ctx/actions/workflows/ci.yml)

### Система сборки

* [alex09x/mitts](https://github.com/alex09x/mitts) [[mitts](https://crates.io/crates/mitts)] - Система сборки Rust с системным (на всю машину) кэшем скомпилированных зависимостей с адресацией по содержимому, разделяемым между проектами, worktree и ветками; читает Cargo.toml и Cargo.lock [![CI](https://github.com/alex09x/mitts/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/alex09x/mitts/actions/workflows/ci.yml)
* [better-fullstack](https://github.com/Marve10s/Better-Fullstack) - Инструмент скелетирования fullstack-приложений сквозь весь стек, поддерживающий Rust (Axum, Actix Web, Leptos, Dioxus, SeaORM, SQLx, tonic, async-graphql) наряду с TypeScript, Go и Python — код, готовый для вас или вашего AI-агента.
* [Cargo](https://crates.io/) - менеджер пакетов Rust
  * [cargo-all-features](https://github.com/frewsxcv/cargo-all-features) - Настраиваемая подкоманда, упрощающая тестирование, сборку и многое другое для всех комбинаций фич [![CI](https://github.com/frewsxcv/cargo-all-features/actions/workflows/ci.yml/badge.svg)](https://github.com/frewsxcv/cargo-all-features/actions/workflows/ci.yml)
  * [cargo-benchcmp](https://crates.io/crates/cargo-benchcmp) - Утилита для сравнения микробенчмарков
  * [cargo-bins/cargo-binstall](https://github.com/cargo-bins/cargo-binstall) [[cargo-binstall](https://crates.io/crates/cargo-binstall)] - Быстрый установщик бинарников для crate Rust, скачивающий заранее собранные артефакты вместо компиляции из исходников [![CI](https://github.com/cargo-bins/cargo-binstall/actions/workflows/ci.yml/badge.svg)](https://github.com/cargo-bins/cargo-binstall/actions)
  * [cargo-bitbake](https://crates.io/crates/cargo-bitbake) - Расширение cargo, генерирующее рецепты BitBake с использованием классов из meta-rust
  * [cargo-cache](https://crates.io/crates/cargo-cache) - просмотр, управление и очистка вашего кэша cargo (`~/.cargo/`/`${CARGO_HOME}`), вывод размеров и т. п [![Build Status](https://github.com/matthiaskrgr/cargo-cache/workflows/ci/badge.svg?branch=master)](https://github.com/matthiaskrgr/cargo-cache/actions)
  * [cargo-check](https://crates.io/crates/cargo-check) - Обёртка над `cargo rustc -- -Zno-trans`, которая может помочь выполнить более быструю компиляцию, если нужны только проверки корректности
  * [cargo-commander](https://crates.io/crates/cargo-commander) - Подкоманда `cargo` для запуска CLI-команд, подобно тому, как работает раздел скриптов в `package.json` [![Build and test](https://github.com/simonhyll/cargo-commander/actions/workflows/build.yml/badge.svg)](https://github.com/simonhyll/cargo-commander/actions/workflows/build.yml)
  * [cargo-count](https://crates.io/crates/cargo-count) - выводит объёмы исходного кода и сведения о cargo-проектах, включая статистику по unsafe
  * [cargo-deb](https://crates.io/crates/cargo-deb) - Генерирует бинарные пакеты Debian
  * [cargo-depgraph](https://crates.io/crates/cargo-depgraph) - Создаёт графы зависимостей для cargo-проектов с помощью cargo metadata и graphviz
  * [cargo-do](https://crates.io/crates/cargo-do) - запуск нескольких cargo-команд подряд
  * [cargo-ebuild](https://crates.io/crates/cargo-ebuild) - расширение cargo, генерирующее ebuilds с использованием встроенных eclass
  * [cargo-edit](https://crates.io/crates/cargo-edit) - позволяет добавлять и перечислять зависимости, читая и записывая ваш файл Cargo.toml из командной строки
  * [cargo-generate](https://github.com/cargo-generate/cargo-generate) - Генератор rust-проекта, использующий существующий git-репозиторий в качестве шаблона.
  * [cargo-info](https://crates.io/crates/cargo-info) - запрашивает у crates.io сведения о crate из командной строки
  * [cargo-license](https://crates.io/crates/cargo-license) - Подкоманда cargo для быстрого просмотра лицензий всех зависимостей.
  * [cargo-limit](https://crates.io/crates/cargo-limit) - Cargo с меньшим шумом: предупреждения пропускаются, пока не исправлены ошибки, интеграция с Neovim и т. д. [![build badge](https://github.com/cargo-limit/cargo-limit/actions/workflows/ci.yml/badge.svg)](https://github.com/cargo-limit/cargo-limit/actions)
  * [cargo-machete](https://github.com/bnjbvr/cargo-machete) [[cargo-machete](https://crates.io/crates/cargo-machete)] - Простой инструмент поиска неиспользуемых зависимостей в Cargo.toml.
  * [cargo-make](https://crates.io/crates/cargo-make) - Запуск задач и инструмент сборки. [![build badge](https://github.com/sagiegurari/cargo-make/workflows/CI/badge.svg?branch=master)](https://github.com/sagiegurari/cargo-make/actions)
  * [cargo-modules](https://crates.io/crates/cargo-modules) - Плагин cargo для отображения дерева модулей crate.
  * [cargo-multi](https://crates.io/crates/cargo-multi) - запускает указанную cargo-команду для множества crate
  * [cargo-outdated](https://crates.io/crates/cargo-outdated) - показывает, доступны ли более новые версии зависимостей Rust, или они устарели
  * [cargo-rdme](https://github.com/orium/cargo-rdme) [[cargo-rdme](https://crates.io/crates/cargo-rdme)] - Подкоманда cargo для создания вашего README из документации вашего crate. [![build badge](https://github.com/orium/cargo-rdme/workflows/CI/badge.svg)](https://github.com/orium/cargo-rdme/actions?query=workflow%3ACI)
  * [cargo-release](https://crates.io/crates/cargo-release) - инструмент для релиза cargo-проекта под контролем git: сборка, создание тега, публикация, документация и push [![Rust](https://github.com/crate-ci/cargo-release/actions/workflows/ci.yml/badge.svg)](https://github.com/crate-ci/cargo-release/actions/workflows/rust.yml)
  * [cargo-script](https://crates.io/crates/cargo-script) - позволяет быстро и легко запускать «скрипты» на Rust, которые могут использовать экосистему пакетов Cargo
  * [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) [[cargo-semver-checks](https://crates.io/crates/cargo-semver-checks)] - Проверка вашего Rust crate на нарушения semver [![CI](https://github.com/obi1kenobi/cargo-semver-checks/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/obi1kenobi/cargo-semver-checks/actions)
  * [cargo-udeps](https://github.com/est31/cargo-udeps) [[cargo-udeps](https://crates.io/crates/cargo-udeps)] - поиск неиспользуемых зависимостей
  * [cargo-update](https://crates.io/crates/cargo-update) - cargo-подкоманда для проверки и применения обновлений установленных исполняемых файлов
  * [cargo-watch](https://crates.io/crates/cargo-watch) - утилита cargo для компиляции проектов при изменении исходников
  * [dtolnay/cargo-expand](https://github.com/dtolnay/cargo-expand) - Разворачивание макросов в вашем исходном коде
  * [liuchong/cargo-x](https://github.com/liuchong/cargo-x) [[cargo-x](https://crates.io/crates/cargo-x)] - Лёгкая cargo-подкоманда для запуска команд, определённых проектом. [![Build status](https://github.com/liuchong/cargo-x/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/liuchong/cargo-x/actions/workflows/rust.yml)
* CMake
  * [Devolutions/CMakeRust](https://github.com/Devolutions/CMakeRust) - полезна для интеграции библиотеки Rust в проект CMake
  * [SiegeLord/RustCMake](https://github.com/SiegeLord/RustCMake) - пример проекта, показывающий использование CMake с Rust
* [crates-dev/ctares](https://github.com/crates-dev/ctares) [[crate-cli](https://crates.io/crates/crate-cli)] - Монорепозиторий Rust 2024 для инструментов CLI, макросов, неблокирующей конкурентности, криптографии, платежей и сетевых технологий; `crate-cli` занимается версионированием workspace, синхронизацией зависимостей, публикацией, форматированием и контролем покрытия. [![CI](https://github.com/crates-dev/ctares/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/crates-dev/ctares/actions/workflows/rust.yml?query=branch%3Amaster)
* [euv-dev/euv](https://github.com/euv-dev/euv) [[euv-cli](https://crates.io/crates/euv-cli)] - Кроссплатформенный CLI для проектов euv со скелетированием, режимами run/build, горячей перезагрузкой, нативными установщиками, документацией, форматированием, проверкой и OTA-обновлениями Hyperlane на 36 продакшн-платформах. [![CI](https://github.com/euv-dev/euv/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/euv-dev/euv/actions/workflows/rust.yml?query=branch%3Amaster)
* [Fleet](https://github.com/suptejas/fleet) [[fleet-rs](https://crates.io/crates/fleet-rs)] - Экстремально быстрый инструмент сборки для Rust.
* GitHub actions
  * [icepuma/rust-action](https://github.com/icepuma/rust-action) - github action для rust
* [meta/buck2](https://github.com/meta/buck2) - [Buck2](https://buck2.build/) — масштабный инструмент сборки, написанный на Rust
* [Nix](https://nixos.org/)
  * [nix-community/fenix](https://github.com/nix-community/fenix) - Комплекты инструментов Rust и rust analyzer nightly для nix [![build-badge](https://github.com/nix-community/fenix/actions/workflows/ci.yml/badge.svg)](https://github.com/nix-community/fenix/actions/workflows/ci.yml)
* [pantsbuild/pants](https://github.com/pantsbuild/pants) - [Pants](https://www.pantsbuild.org/) — быстрая, масштабируемая и удобная система сборки для кодовых баз любого размера, написанная на Rust.
* [rolldown/rolldown](https://github.com/rolldown/rolldown) - Бандлер для JavaScript/TypeScript, написанный на Rust и задуманный как будущий бандлер в Vite.
* [rui314/mold](https://github.com/rui314/mold) - Современный высокоскоростной линковщик для Linux, macOS и Windows (ELF, Mach-O, PE)
* [tracemachina/nativelink](https://github.com/TraceMachina/nativelink) - [NativeLink](https://nativelink.com) — платформа Backend Remote Execution, написанная на Rust для клиентских систем сборки, таких как [Buck2](https://buck2.build/), [Bazel](https://bazel.build/), [Pants](https://www.pantsbuild.org/) и т. д. [![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/TraceMachina/nativelink/badge)](https://securityscorecards.dev/viewer/?uri=github.com/TraceMachina/nativelink) [![OpenSSF Best Practices](https://www.bestpractices.dev/projects/8050/badge)](https://www.bestpractices.dev/projects/8050)
* [vercel/turborepo](https://github.com/vercel/turborepo) - Высокопроизводительная система сборки для монорепозиториев JavaScript и TypeScript, написанная на Rust. Поддерживает инкрементальные вычисления, удалённый кэш и параллельное выполнение задач.
* [wislertt/zerv](https://github.com/wislertt/zerv) [[zerv](https://crates.io/crates/zerv)] - Инструмент динамического версионирования, генерирующий версию для каждой сборки из любого состояния Git, с выводом в форматах SemVer, PEP 440 и CalVer [![CI](https://github.com/wislertt/zerv/actions/workflows/cd.yml/badge.svg?branch=main)](https://github.com/wislertt/zerv/actions/workflows/cd.yml)

### Отладка

* GDB
  * [gdbgui](https://github.com/cs01/gdbgui) - Веб-интерфейс для gdb с отладкой C, C++, Rust и go.
* [godzie44/BugStalker](https://github.com/godzie44/BugStalker) - Современный отладчик для Linux x86-64. Написан на Rust для программ на Rust.
* [kxxt/tracexec](https://github.com/kxxt/tracexec) [[tracexec](https://crates.io/crates/tracexec)] - Трассировщик вызовов execve{,at} и поведения до exec, лаунчер для отладчиков.
* LLDB
  * [CodeLLDB](https://marketplace.visualstudio.com/items?itemName=vadimcn.vscode-lldb) - Расширение LLDB для [Visual Studio Code](https://code.visualstudio.com/).

### Развёртывание

* [alienplatform/alien](https://github.com/alienplatform/alien) - Развёртывание и эксплуатация программного обеспечения в средах AWS, Google Cloud, Azure и on-prem у заказчиков, с обновлениями, логами и удалёнными командами по соединению только наружу
* Docker
  * [emk/rust-musl-builder](https://github.com/emk/rust-musl-builder) - Docker-образы для компиляции статических бинарников Rust с использованием musl-libc и musl-gcc, со статическими версиями полезных C-библиотек
  * [immanuwell/dockerfile-roast](https://github.com/immanuwell/dockerfile-roast) [[dockerfile-roast](https://crates.io/crates/dockerfile-roast)] - Линтер для Dockerfile с 80+ правилами, строгой диагностикой и парсером с учётом диапазонов для heredocs и синтаксиса BuildKit.
  * [kpcyrd/mini-docker-rust](https://github.com/kpcyrd/mini-docker-rust) - Пример проекта для очень маленьких rust docker-образов
  * [lenra-io/dofigen](https://github.com/lenra-io/dofigen) [[dofigen](https://crates.io/crates/dofigen/)] - Генератор Dockerfile на основе упрощённого описания в формате YAML или JSON ![Rust CI](https://github.com/lenra-io/dofigen/actions/workflows/build_ci.yml/badge.svg)
  * [liuchong/docker-rustup](https://github.com/liuchong/docker-rustup) - Docker-образ Rust с несколькими версиями (с инструментами musl)
  * [LukeMathWalker/cargo-chef](https://github.com/LukeMathWalker/cargo-chef) - Инструмент и заранее собранные образы для кэширования компиляции удалённых зависимостей между сборками Docker.
  * [moghtech/komodo](https://github.com/moghtech/komodo) - Инструмент для сборки и развёртывания ПО на множестве серверов, с веб-интерфейсом, API и без ограничений на количество серверов
  * [rust-cross/rust-musl-cross](https://github.com/rust-cross/rust-musl-cross) - Docker-образы для компиляции статических бинарников Rust с использованием musl-cross [![Build](https://github.com/rust-cross/rust-musl-cross/workflows/Build/badge.svg)](https://github.com/rust-cross/rust-musl-cross/actions?query=workflow%3ABuild)
  * [rust-lang/docker-rust](https://github.com/rust-lang/docker-rust) - официальный Docker-образ Rust
  * [Stavrospanakakis/is_ready](https://github.com/Stavrospanakakis/is_ready) - Ожидание доступности нескольких служб ![Build](https://github.com/Stavrospanakakis/is_ready/actions/workflows/release.yml/badge.svg)
* Heroku
  * [emk/heroku-buildpack-rust](https://github.com/emk/heroku-buildpack-rust) - Buildpack для приложений Rust на Heroku
* [release-plz](https://github.com/release-plz/release-plz) [[release-plz](https://crates.io/crates/release-plz)] - Публикация crate из CI, с генерацией changelog и проверкой semver. [![build badge](https://github.com/release-plz/release-plz/workflows/CI/badge.svg)](https://github.com/release-plz/release-plz/actions)

### Встроенное ПО

[Rust Embedded](https://rust-embedded.org/) сосредоточен на улучшении сквозного опыта использования Rust в средах с ограниченными ресурсами и нетрадиционных платформах. См. [awesome-embedded-rust](https://github.com/rust-embedded/awesome-embedded-rust) для отобранного и более полного списка ресурсов по встроенному Rust.

* Arduino
  * [avr-rust/ruduino](https://github.com/avr-rust/ruduino) - Переиспользуемые компоненты для Arduino Uno.
* Кросс-компиляция
  * [japaric/rust-cross](https://github.com/japaric/rust-cross) - всё, что нужно знать о кросс-компиляции программ на Rust
  * [japaric/xargo](https://github.com/japaric/xargo) - простая кросс-компиляция программ на Rust для пользовательских bare-metal целей, таких как ARM Cortex-M
* Инструменты разработки
  * [matheuswhite/scope-rs](https://github.com/matheuswhite/scope-rs) [[scope-monitor](https://crates.io/crates/scope-monitor)] - Кроссплатформенный TUI-мониторинг последовательных портов и RTT с макросами ввода hex/@tag, поиском, записью сессий и Lua-плагинами. [![Build Status](https://github.com/matheuswhite/scope-rs/actions/workflows/build.yml/badge.svg)](https://github.com/matheuswhite/scope-rs/actions)
  * [probe-rs/probe-rs](https://github.com/probe-rs/probe-rs) [[probe-rs-tools](https://crates.io/crates/probe-rs-tools)] - Набор инструментов для встроенной отладки: прошивка и отладка микроконтроллеров ARM и RISC-V.
  * [Vaishnav-Sabari-Girish/ComChan](https://github.com/Vaishnav-Sabari-Girish/ComChan) - Минимальный монитор последовательного порта с TUI-плоттером.
* Espressif
  * [esp-rs](https://github.com/esp-rs) - место для множества проектов сообщества, обеспечивающих использование языка программирования Rust на различных SoC и модулях, выпускаемых Espressif Systems.
* Прошивки
  * [oreboot/oreboot](https://github.com/oreboot/oreboot) - oreboot — форк coreboot, из которого удалён C, написанный на Rust
* Интернационализация
  * [AlixANNERAUD/embedded_i18n](https://github.com/AlixANNERAUD/embedded_i18n) [[embedded-i18n](https://crates.io/crates/embedded-i18n)] - Интернационализация при компиляции для прошивок `no_std`: переводы из файлов JSON, YAML, TOML, gettext PO/MO или Fluent компилируются в литералы `&'static str` во flash, с формами множественного числа, запасными вариантами и без аллокатора. [![build badge](https://github.com/AlixANNERAUD/embedded_i18n/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/AlixANNERAUD/embedded_i18n/actions/workflows/check.yml)
* nRF
  * [nrf-rs/nrf-hal](https://github.com/nrf-rs/nrf-hal) - Реализация HAL на Rust для семейства устройств nRF

### FFI

См. также [Foreign Function Interface](https://doc.rust-lang.org/book/first-edition/ffi.html), [The Rust FFI Omnibus](http://jakegoulding.com/rust-ffi-omnibus/) (коллекция примеров использования кода, написанного на Rust, из других языков) и [FFI examples written in Rust](https://github.com/alexcrichton/rust-ffi-examples).

* C
  * [gtk-rs/gir](https://github.com/gtk-rs/gir) - Генератор кода для создания безопасных Rust-биндингов к библиотекам C на базе GObject.
  * [mozilla/cbindgen](https://github.com/mozilla/cbindgen) - генерирует заголовочные файлы C из исходников Rust. Используется в Gecko для WebRender
  * [trevyn/librclone](https://github.com/trevyn/librclone) [[librclone](https://crates.io/crates/librclone)] - Rust-биндинги для C-библиотеки librclone.
* C#
  * [csbindgen](https://github.com/Cysharp/csbindgen) - генерирует C#-биндинги для исходников Rust
* C++
  * [dtolnay/cxx](https://github.com/dtolnay/cxx) - Безопасное взаимодействие между Rust и C++ [![build badge](https://img.shields.io/badge/github-dtolnay/cxx-8da0cb?style=for-the-badge&labelColor=555555&logo=github)](https://github.com/dtolnay/cxx)
  * [rust-cpp](https://crates.io/crates/cpp) - Встраивание кода C++ прямо в Rust. [![Build status](https://ci.appveyor.com/api/projects/status/uu76vmcrwnjqra0u/branch/master?svg=true)](https://ci.appveyor.com/project/mystor/rust-cpp/branch/master)
  * [rust-lang/rust-bindgen](https://github.com/rust-lang/rust-bindgen) - Генератор Rust-биндингов
* Erlang
  * [rusterlium/rustler](https://github.com/rusterlium/rustler) - безопасный мост Rust для создания функций Erlang NIF
* Java
  * [bennettanderson/rjni](https://github.com/benanders/rjni) - использование Java из Rust
  * [drrb/java-rust-example](https://github.com/drrb/java-rust-example) - использование Rust из Java
  * [j4rs](https://crates.io/crates/j4rs) - использование Java из Rust
  * [jni](https://crates.io/crates/jni) - использование Rust из Java
  * [jni-sys](https://crates.io/crates/jni-sys) - определения Rust, соответствующие jni.h
  * [rucaja](https://crates.io/crates/rucaja) - использование Java из Rust
* Lua
  * [jcmoyer/rust-lua53](https://github.com/jcmoyer/rust-lua53) - Биндинги Lua 5.3 для Rust
  * [lilyball/rust-lua](https://github.com/lilyball/rust-lua) - Безопасные Rust-биндинги для Lua 5.1
  * [mlua-rs/mlua](https://github.com/mlua-rs/mlua) - Биндинги высокого уровня Lua 5.4/5.3/5.2/5.1 (включая LuaJIT) и Roblox Luau для Rust с поддержкой async/await [![build badge](https://github.com/mlua-rs/mlua/workflows/CI/badge.svg)](https://github.com/mlua-rs/mlua/actions)
  * [tickbh/td_rlua](https://github.com/tickbh/td_rlua) [[td_rlua](https://crates.io/crates/td_rlua)] - Обёртка высокого уровня над Lua 5.3 для Rust без накладных расходов
  * [tomaka/hlua](https://github.com/tomaka/hlua) - Библиотека Rust для интерфейса с Lua
* mruby
  * [anima-engine/mrusty](https://github.com/anima-engine/mrusty) - Безопасные биндинги mruby для Rust
* Node.js
  * [infinyon/node-bindgen](https://github.com/infinyon/node-bindgen) - Простой способ создания модуля nodejs на Rust
  * [neon-bindings/neon](https://github.com/neon-bindings/neon) - Rust-биндинги для написания безопасных и быстрых нативных модулей Node.js
  * [zhangyuang/node-ffi-rs](https://github.com/zhangyuang/node-ffi-rs) - Модуль, написанный на Rust и N-API, предоставляющий возможности интерфейса (FFI) для Node.js
* Objective-C
  * [SSheldon/rust-objc](https://github.com/SSheldon/rust-objc) - Биндинги и обёртка Objective-C Runtime для Rust
* PHP
  * [phper-framework/phper](https://github.com/phper-framework/phper) - Фреймворк, позволяющий писать расширения PHP на чистом и безопасном Rust, где это только возможно
* Prolog
  * [mthom/scryer-prolog](https://github.com/mthom/scryer-prolog/) - Scryer Prolog — это свободная ISO-система Prolog, написанная на Rust
* Python
  * [dgrunwald/rust-cpython](https://github.com/dgrunwald/rust-cpython) - Биндинги Python
  * [getsentry/milksnake](https://github.com/getsentry/milksnake) - расширение для python setuptools, которое позволяет распространять динамически связанные библиотеки в Python wheels наиболее переносимым из возможных способов.
  * [PyO3/PyO3](https://github.com/PyO3/PyO3) - Rust-биндинги для интерпретатора Python
  * [RustPython](https://github.com/RustPython/RustPython) - Интерпретатор Python, написанный на Rust [![Build Status](https://github.com/RustPython/RustPython/workflows/CI/badge.svg)](https://github.com/RustPython/RustPython/actions?query=workflow%3ACI)
* Ruby
  * [d-unsed/ruru](https://github.com/d-unsed/ruru) - нативные расширения Ruby, написанные на Rust
  * [danielpclark/rutie](https://github.com/danielpclark/rutie) - нативные расширения Ruby, написанные на Rust, и наоборот
* Web Assembly
  * [rhysd/wain](https://github.com/rhysd/wain) - wain: интерпретатор WebAssembly с нуля на безопасном Rust без внешних зависимостей [![build badge](https://github.com/rhysd/wain/workflows/CI/badge.svg?branch=master&event=push)](https://github.com/rhysd/wain/actions?query=workflow%3ACI+branch%3Amaster+event%3Apush)
  * [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) - Проект для упрощения высокоуровневого взаимодействия между модулями wasm и JS.
  * [wasm-pack](https://github.com/wasm-bindgen/wasm-pack) - :package: :sparkles: упаковывает wasm и публикует его в npm!

### Форматировщики

* [astral-sh/ruff](https://github.com/astral-sh/ruff) - Экстремально быстрый линтер и форматировщик кода для Python [![Actions status](https://github.com/astral-sh/ruff/workflows/CI/badge.svg)](https://github.com/astral-sh/ruff/actions)
* [dprint](https://github.com/dprint/dprint) - Платформа форматирования кода с подключаемыми плагинами и гибкой настройкой [![build badge](https://github.com/dprint/dprint/workflows/CI/badge.svg)](https://github.com/dprint/dprint/actions?query=workflow%3ACI)
* [Prettier Rust](https://github.com/jinxdash/prettier-plugin-rust) - Форматировщик кода Rust с жёсткими правилами, автоматически исправляющий неверный синтаксис (плагин сообщества [Prettier](https://prettier.io/))
* [rustfmt](https://github.com/rust-lang/rustfmt) - Форматировщик кода Rust, поддерживаемый командой Rust и входящий в состав cargo
* [rvben/rumdl](https://github.com/rvben/rumdl) [[rumdl](https://crates.io/crates/rumdl)] - Быстрый линтер и форматировщик Markdown, написанный на Rust [![CI](https://github.com/rvben/rumdl/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rvben/rumdl/actions/workflows/ci.yml)

### IDE

См. также [Rust Tools](https://rust-lang.org/tools/).

  * [Eclipse](https://www.eclipse.org/)
    * [Eclipse Corrosion](https://github.com/eclipse-corrosion/corrosion) - плагин для разработки на Rust в IDE Eclipse, обеспечивающий полноценную работу с редакциями благодаря интеграции с языковым сервером Rust Analyzer, запускателем Cargo и отладчиком gdb
  * [Emacs](https://www.gnu.org/software/emacs/)
    * [emacs-racer](https://github.com/racer-rust/emacs-racer) - Автодополнение (см. также [company](https://company-mode.github.io) и [auto-complete](https://github.com/auto-complete/auto-complete))
    * [flycheck-rust](https://github.com/flycheck/flycheck-rust) - Поддержка Rust для [Flycheck](https://github.com/flycheck/flycheck)
    * [rust-mode](https://github.com/rust-lang/rust-mode) - Major Mode для Rust
    * [rustic](https://github.com/emacs-rustic/rustic) - Среда разработки на Rust для Emacs [![build badge](https://github.com/emacs-rustic/rustic/workflows/CI/badge.svg)](https://github.com/emacs-rustic/rustic/actions?query=workflow%3ACI)
  * [gitpod.io](https://gitpod.io) - Онлайн IDE с полной поддержкой Rust на базе Rust Language Server
  * [gnome-builder](https://wiki.gnome.org/Apps/Builder) - нативная поддержка rust и cargo начиная с версии 3.22.2
  * [helix](https://github.com/helix-editor/helix) - Постмодернистский модальный текстовый редактор, вдохновлённый Neovim/Kakoune. [![build badge](https://github.com/helix-editor/helix/actions/workflows/build.yml/badge.svg)](https://github.com/helix-editor/helix/actions)
  * [IntelliJ](https://www.jetbrains.com/idea/)
    * [intellij-rust/intellij-rust](https://github.com/intellij-rust/intellij-rust) - Плагин Rust для платформы IntelliJ
  * [Kakoune](http://kakoune.org/)
    * [kakoune-lsp](https://github.com/kakoune-lsp/kakoune-lsp/) - Клиент [LSP](https://microsoft.github.io/language-server-protocol/). Реализован на Rust и из коробки поддерживает rls.
  * [lapce](https://github.com/lapce/lapce) - Молниеносно быстрый и мощный редактор кода, написанный на Rust. [![build badge](https://github.com/lapce/lapce/actions/workflows/release.yml/badge.svg)](https://github.com/lapce/lapce/actions/workflows/release.yml)
  * [Ride](https://github.com/madeso/ride) - IDE для Rust
  * [RustRover](https://www.jetbrains.com/rust/) - Мощная IDE для Rust от JetBrains, бесплатна для индивидуального некоммерческого использования
  * [Sublime Text](https://www.sublimetext.com/)
    * [rust-lang/rust-enhanced](https://github.com/rust-lang/rust-enhanced) - официальный пакет для Rust
  * [Vim](https://vim.sourceforge.io/) - всепроникающий текстовый редактор
    * [autozimu/LanguageClient-neovim](https://github.com/autozimu/LanguageClient-neovim) - Клиент [LSP](https://microsoft.github.io/language-server-protocol/). Реализован на Rust и из коробки поддерживает rls.
    * [cargo.nvim](https://github.com/nwiizo/cargo.nvim) - Плагин Neovim для бесшовной интеграции с командами Cargo.
    * [crates.nvim](https://github.com/Saecki/crates.nvim) - плагин, помогающий управлять зависимостями crates.io.
    * [rust.vim](https://github.com/rust-lang/rust.vim) - обеспечивает определение файлов, подсветку синтаксиса, форматирование, интеграцию с Syntastic и многое другое.
    * [vim-racer](https://github.com/racer-rust/vim-racer) - позволяет vim использовать [Racer](https://github.com/racer-rust/racer) для автодополнения и навигации по коду Rust.
  * Visual Studio
    * [PistonDevelopers/VisualRust](https://github.com/PistonDevelopers/VisualRust) - Расширение Visual Studio для Rust [![Build status](https://ci.appveyor.com/api/projects/status/5nw5no10jj0y4p3f?svg=true)](https://ci.appveyor.com/project/vosen/visualrust)
  * [Visual Studio Code](https://code.visualstudio.com/)
    * [CodeLLDB](https://marketplace.visualstudio.com/items?itemName=vadimcn.vscode-lldb) - Расширение для LLDB
    * [Dependi](https://marketplace.visualstudio.com/items?itemName=fill-labs.dependi) - Управляйте зависимостями с лёгкостью
    * [Even Better TOML](https://marketplace.visualstudio.com/items?itemName=tamasfe.even-better-toml) - Поддержка TOML в vscode
    * [Prettier - Code formatter (Rust)](https://marketplace.visualstudio.com/items?itemName=jinxdash.prettier-rust) - Форматировщик кода Rust с жёсткими правилами, автоматически исправляющий неверный синтаксис (плагин сообщества [Prettier](https://prettier.io/))
    * [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) - Альтернативный языковый сервер для Rust вместо RLS

### Профилирование

* [Bencher](https://github.com/bencherdev/bencher) - Набор инструментов непрерывного бенчмаркинга, предназначенных для выявления регрессий производительности в CI
* [bheisler/criterion.rs](https://github.com/bheisler/criterion.rs) - Библиотека бенчмаркинга на основе статистики
* [Bytehound](https://github.com/koute/bytehound) - Профайлер памяти для Linux
* [cong-or/hud](https://github.com/cong-or/hud) - Узнайте, что блокирует ваш рантайм Tokio. Профайлер на eBPF без инструментирования.
* [Divan](https://github.com/nvzqz/divan) - Простая, но мощная библиотека бенчмаркинга с профилированием аллокаций
* [ellisonch/rust-stopwatch](https://github.com/ellisonch/rust-stopwatch) - Библиотека секундомера
* FlameGraphs
  * [llogiq/flame](https://github.com/llogiq/flame) - Инструмент профилирования flamegraph для Rust с интрузивной инструментацией
* [g3bench](https://github.com/bytedance/g3) - Инструмент бенчмаркинга, поддерживающий HTTP 1.x, HTTP 2, HTTP 3, TLS Handshake, DNS и Cloudflare Keyless
* [pawurb/hotpath](https://github.com/hotpath-rs/hotpath) - Простой профайлер, показывающий, где именно ваш код тратит время и выполняет аллокации [![GH Actions](https://github.com/hotpath-rs/hotpath/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hotpath-rs/hotpath/actions)
* [sharkdp/hyperfine](https://github.com/sharkdp/hyperfine) - Инструмент бенчмаркинга для командной строки

### Сервисы

* [deepwiki-rs](https://github.com/sopaco/deepwiki-rs) - Превратите вашу кодовую базу в профессиональную документацию по архитектуре. [![crates.io](https://img.shields.io/crates/v/deepwiki-rs?logo=rust)](https://crates.io/crates/deepwiki-rs)
* [deps.rs](https://github.com/deps-rs/deps.rs) - Обнаружение устаревших или небезопасных зависимостей
* [docs.rs](https://docs.rs) - Автоматическая генерация документации для crate

### Статический анализ

[[assert](https://crates.io/keywords/assert), [static](https://crates.io/keywords/static)]

* [cargo-coupling](https://github.com/nwiizo/cargo-coupling) - Инструмент анализа связанности для Rust, основанный на фреймворке из книги Vlad Khononov «Balancing Coupling in Software Design»
* [creusot-rs/creusot](https://github.com/creusot-rs/creusot) - Дедуктивный верификатор для Rust, доказывающий отсутствие паник, переполнений и нарушений утверждений посредством трансляции кода в платформу верификации Why3
* [dupehound](https://github.com/Rafaelpta/dupehound) [[dupehound](https://crates.io/crates/dupehound)] - Детектор дублирующегося кода, создающий отпечатки тел функций (winnowing), поэтому копии переживают переименование. Оценка slop репозитория, график истории дублирования и CI-гейт, указывающий на исходную функцию для переиспользования. Поддерживает Rust и ещё 11 языков. [![CI](https://github.com/Rafaelpta/dupehound/actions/workflows/ci.yml/badge.svg)](https://github.com/Rafaelpta/dupehound/actions/workflows/ci.yml)
* [kucherenko/jscpd](https://github.com/kucherenko/jscpd) [[jscpd](https://crates.io/crates/jscpd)] - Детектор копирования/вставки для исходного кода, находящий дублирующиеся блоки более чем в 220 форматах файлов [![CI](https://github.com/kucherenko/jscpd/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/kucherenko/jscpd/actions/workflows/rust.yml)
* [MIRAI](https://github.com/endorlabs/mirai) - абстрактный интерпретатор, работающий с промежуточным представлением среднего уровня (MIR) Rust [![Continuous Integration](https://github.com/endorlabs/mirai/actions/workflows/rust.yml/badge.svg)](https://github.com/endorlabs/mirai/actions/workflows/rust.yml)
* [mokevnin/easement](https://github.com/mokevnin/easement) [[easement](https://crates.io/crates/easement)] - Архитектурный гейт качества для полиглотных кодовых баз: объявите компоненты и разрешённые между ними зависимости, и сборка будет провалена, если код на Go, TypeScript, Python, Rust, Java или другом языке отклонится от них [![CI](https://github.com/mokevnin/easement/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mokevnin/easement/actions/workflows/ci.yml)
* [MykytaStel/repopilot](https://github.com/MykytaStel/repopilot) [[repopilot](https://crates.io/crates/repopilot)] - Локальный детерминированный разбор изменений Git, включая правки AI-агентов: ослабленные тесты и проверки, вызывающие функции, сломанные удалёнными API, и рискованные изменения на границах; CLI, MCP server и хуки агента [![CI](https://github.com/MykytaStel/repopilot/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/MykytaStel/repopilot/actions/workflows/ci.yaml)
* [RAPx](https://github.com/safer-rust/RAPx) - Платформа, помогающая программистам на Rust разрабатывать и использовать продвинутые инструменты статического анализа сверх тех, что предоставляет компилятор rustc.
* [static_assertions](https://crates.io/crates/static_assertions) - Утверждения времени компиляции для проверки выполнения инвариантов
* [tool-bunker/code-buster](https://github.com/tool-bunker/code-buster) - Детерминированный офлайн-анализатор структуры репозитория, зависимостей, мёртвого кода, дублирования, сложности, безопасности и сопровождаемости в 18 языках. [![CI](https://github.com/tool-bunker/code-buster/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/tool-bunker/code-buster/actions/workflows/ci.yml)
* [tupe12334/linecheck](https://github.com/tupe12334/linecheck) [[linecheck](https://crates.io/crates/linecheck)] - Накладывает ограничения на количество строк в файле с порогами предупреждений/ошибок по glob-шаблонам и кодами выхода, удобными для CI, так что файлы избыточного размера проваливают сборку [![CI](https://github.com/tupe12334/linecheck/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/tupe12334/linecheck/actions/workflows/ci.yml)
* [verus-lang/verus](https://github.com/verus-lang/verus) - Верифицированный Rust для системного кода низкого уровня
* [zizmorcore/zizmor](https://github.com/zizmorcore/zizmor) [[zizmor](https://crates.io/crates/zizmor)] - Инструмент статического анализа для GitHub Actions, находящий проблемы безопасности, включая внедрение в шаблоны, утечку учётных данных, избыточные права и поддельные коммиты. [![CI](https://github.com/zizmorcore/zizmor/actions/workflows/ci.yml/badge.svg)](https://github.com/zizmorcore/zizmor/actions/workflows/ci.yml)

### Тестирование

[[test](https://crates.io/keywords/test), [testing](https://crates.io/keywords/testing)]
* Ассерты и матчеры
  * [googletest-json-serde](https://crates.io/crates/googletest-json-serde) [![Latest Version](https://img.shields.io/crates/v/googletest-json-serde.svg)](https://crates.io/crates/googletest-json-serde) - Набор JSON-матчеров для googletest-rust, поддерживающий пути, массивы и объекты. [![Build Status](https://github.com/chege/googletest-json-serde/actions/workflows/ci.yaml/badge.svg)](https://github.com/chege/googletest-json-serde/actions)
* Покрытие кодом
  * [minikin/cargo-crap](https://github.com/minikin/cargo-crap) [[cargo-crap](https://crates.io/crates/cargo-crap)] - Находит сложные функции, не покрытые тестами, сочетая цикломатическую сложность с покрытием LCOV (метрика CRAP) и блокирует CI по этому баллу
  * [supercorp-ai/supercov](https://github.com/supercorp-ai/supercov) [[supercov](https://crates.io/crates/supercov)] - Качество кода и покрытие тестами для coding-агентов: Jev оценивает каждый исходный файл, чтобы агент знал, что исправлять в первую очередь [![CI](https://github.com/supercorp-ai/supercov/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/supercorp-ai/supercov/actions)
  * [tarpaulin](https://crates.io/crates/cargo-tarpaulin) - Инструмент покрытия кодом
* Непрерывная интеграция
  * [supercorp-ai/superci](https://github.com/supercorp-ai/superci) [[superci](https://crates.io/crates/superci)] - Открытый CI-роутер для GitHub Actions: отправляет каждую задачу в лучшее сочетание скорости и стоимости среди 25+ провайдеров (раннеры GitHub, Blacksmith, AWS, Cloudflare, Modal и другие) и ваших собственных компьютеров Mac, Linux и Windows [![Test](https://github.com/supercorp-ai/superci/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/supercorp-ai/superci/actions)
  * [trust](https://github.com/japaric/trust) - Шаблон Travis CI и AppVeyor для тестирования вашего Rust crate на 5 архитектурах и публикации его бинарных релизов для Linux, macOS и Windows
* Фреймворки и раннеры
  * [AlKass/polish](https://github.com/AlKass/polish) - Мини-фреймворк тестирования и разработки через тесты [![Crates Package Status](https://img.shields.io/crates/v/polish.svg)](https://crates.io/crates/polish)
  * [bitfield/cargo-testdox](https://github.com/bitfield/cargo-testdox) [[cargo-testdox](https://crates.io/crates/cargo-testdox)] - Превращает ваши тесты Rust в документацию [![CI](https://github.com/bitfield/cargo-testdox/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/bitfield/cargo-testdox/actions/workflows/ci.yml)
  * [cargo-dinghy](https://crates.io/crates/cargo-dinghy/) - Расширение cargo, упрощающее запуск тестов и бенчмарков библиотек на смартфонах и других устройствах с малыми процессорами.
  * [cucumber](https://crates.io/crates/cucumber) [![Latest Version](https://img.shields.io/crates/v/cucumber.svg)](https://crates.io/crates/cucumber) - Реализация тестового фреймворка Cucumber для Rust. Полностью нативная, без внешних тестовых раннеров и зависимостей. [![Build Status](https://github.com/cucumber-rs/cucumber/actions/workflows/ci.yml/badge.svg)](https://github.com/cucumber-rs/cucumber/actions)
  * [d-e-s-o/test-log](https://github.com/d-e-s-o/test-log) [[test-log](https://crates.io/crates/test-log)] - Замена атрибута `#[test]`, которая инициализирует инфраструктуру логирования и/или трассировки перед запуском тестов. [![GitHub Workflow Status](https://github.com/d-e-s-o/test-log/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/d-e-s-o/test-log/actions/workflows/test.yml)
  * [demonstrate](https://crates.io/crates/demonstrate) - Декларативный фреймворк тестирования
  * [GoogleTest Rust](https://crates.io/crates/googletest) - Мощный фреймворк тестовых утверждений на основе C++ библиотеки тестов GoogleTest [![Build Status](https://github.com/google/googletest-rust/workflows/CI/badge.svg)](https://github.com/google/googletest-rust/actions?query=workflow%3ACI+branch%3Amain)
  * [hovinen/test-that](https://github.com/hovinen/test-that) [[test-that](https://crates.io/crates/test-that)] - Библиотека утверждений для Rust, основанная на GoogleTest Rust и написанная её оригинальным автором. [![Build Status](https://github.com/hovinen/test-that/actions/workflows/ci.yml/badge.svg)](https://github.com/hovinen/test-that/actions?query=workflow%3ACI+branch%3Amain)
  * [mitsuhiko/insta](https://github.com/mitsuhiko/insta) [[insta](https://crates.io/crates/insta)] - Библиотека snapshot-тестирования для Rust. [![Build Status](https://github.com/mitsuhiko/insta/workflows/Tests/badge.svg)](https://github.com/mitsuhiko/insta/actions)
  * [nextest-rs/nextest](https://github.com/nextest-rs/nextest) [[cargo-nextest](https://crates.io/crates/cargo-nextest)] - Тестовый раннер нового поколения для Rust с параллельным выполнением тестов, более быстрым запуском, продвинутой фильтрацией и информативным выводом. [![cargo-nextest on crates.io](https://img.shields.io/crates/v/cargo-nextest)](https://crates.io/crates/cargo-nextest)
  * [padamson/playwright-rust](https://github.com/padamson/playwright-rust) [[playwright-rs](https://crates.io/crates/playwright-rs)] - Rust-биндинги для Microsoft Playwright: кроссбраузерное сквозное тестирование (Chromium, Firefox, WebKit) с автоматическим ожиданием локаторов и записью трасс. [![CI](https://github.com/padamson/playwright-rust/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/padamson/playwright-rust/actions/workflows/test.yml)
  * [palfrey/serial_test](https://github.com/palfrey/serial_test) [[serial_test](https://crates.io/crates/serial_test)] - Запуск тестов последовательно — целиком или именованными группами [![CI](https://github.com/palfrey/serial_test/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/palfrey/serial_test/actions/workflows/ci.yml)
  * [rlt](https://github.com/wfxr/rlt) - Универсальный фреймворк нагрузочного тестирования с поддержкой tui в реальном времени.
  * [rstest](https://crates.io/crates/rstest) - Тестовый фреймворк на основе фикстур [![Build Status](https://github.com/la10736/rstest/workflows/Test/badge.svg?branch=master)](https://github.com/la10736/rstest/actions)
  * [speculate](https://crates.io/crates/speculate) - Минималистичный тестовый фреймворк в духе RSpec
* Мокирование и тестовые данные
  * [asomers/mockall](https://github.com/asomers/mockall) [[mockall](https://crates.io/crates/mockall)] - Мощная библиотека объектов-моков. [![CI](https://github.com/asomers/mockall/actions/workflows/ci.yml/badge.svg)](https://github.com/asomers/mockall/actions/workflows/ci.yml)
  * [bcheidemann/fixtures-rs](https://github.com/bcheidemann/fixtures-rs/tree/main/fixtures) [[fixtures](https://crates.io/crates/fixtures)] - Процедурный макрос для генерации тестов из фикстур с помощью glob-шаблонов
  * [cmccomb/hodgepodge](https://github.com/cmccomb/hodgepodge) [[hodgepodge](https://crates.io/crates/hodgepodge)] - Готовые наборы данных enum и необязательная таксономия животных для прототипов, тестов и обучения
  * [fake-rs](https://github.com/cksac/fake-rs) - Библиотека для генерации псевдоданных
  * [goldenfile](https://github.com/calder/rust-goldenfile) [[goldenfile](https://crates.io/crates/goldenfile)] - Библиотека, предоставляющая простой API для goldenfile-тестирования.
  * [httpmock](https://github.com/httpmock/httpmock) - HTTP-мокирование [![Build](https://github.com/httpmock/httpmock/actions/workflows/build.yml/badge.svg)](https://github.com/httpmock/httpmock/actions/workflows/build.yml)
  * [mockiato](https://crates.io/crates/mockiato) - Строгая, но удобная библиотека мокирования для нестабильного Rust 2018
  * [mockito](https://crates.io/crates/mockito) - HTTP-мокирование
  * [mocktail](https://github.com/IBM/mocktail) [![mocktail](https://img.shields.io/crates/v/mocktail)](https://crates.io/crates/mocktail) - Мокирование серверов HTTP и gRPC для Rust ![build](https://github.com/IBM/mocktail/actions/workflows/build.yml/badge.svg)
  * [nrxus/faux](https://github.com/nrxus/faux/) [![Latest Version](https://img.shields.io/crates/v/faux.svg)](https://crates.io/crates/faux) - Библиотека для создания моков из структур. ![build](https://github.com/nrxus/faux/workflows/test/badge.svg?branch=master)
  * [SaaSy-Solutions/mockforge](https://github.com/SaaSy-Solutions/mockforge) [[mockforge-cli](https://crates.io/crates/mockforge-cli)] - API mock-сервер для HTTP/OpenAPI, gRPC, GraphQL, WebSocket, Kafka, MQTT и AMQP с генерацией данных и инъекцией задержек и сбоев [![CI](https://github.com/SaaSy-Solutions/mockforge/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SaaSy-Solutions/mockforge/actions/workflows/ci.yml)
* Мутационное тестирование
  * [cargo-mutants](https://github.com/sourcefrog/cargo-mutants) [[cargo-mutants](https://crates.io/crates/cargo-mutants)] - Находит недостаточно протестированный код, внедряя мутации, — исходники менять не требуется. [![build badge](https://github.com/sourcefrog/cargo-mutants/actions/workflows/tests.yml/badge.svg?branch=main&event=push)](https://github.com/sourcefrog/cargo-mutants/actions/workflows/tests.yml?query=branch%3Amain)
  * [mutagen](https://github.com/llogiq/mutagen) [[mutagen](https://crates.io/crates/mutagen)] - Фреймворк мутационного тестирования на уровне исходников (только nightly)
* Тестирование свойств и фаззинг
  * [Ackee-Blockchain/trident](https://github.com/Ackee-Blockchain/trident) - Фреймворк фаззинга для смарт-контрактов Solana с ручным управлением тестами, последовательностями на основе потока и проверкой на основе свойств
  * [proptest](https://crates.io/crates/proptest) - Фреймворк тестирования свойств, вдохновлённый фреймворком [Hypothesis](https://hypothesis.works/) для Python
  * [quickcheck](https://crates.io/crates/quickcheck) - Реализация [QuickCheck](https://wiki.haskell.org/Introduction_to_QuickCheck1) на Rust
  * [rust-fuzz/afl.rs](https://github.com/rust-fuzz/afl.rs) - Фаззер на Rust, использующий [AFL](https://lcamtuf.coredump.cx/afl/)

### Транспиляция

* [aleph-lang/aleph_ollama](https://github.com/aleph-lang/aleph_ollama) [[aleph_ollama](https://crates.io/crates/aleph_ollama)] - Инструмент трансляции исходного кода на основе AI, использующий локальный Ollama API.
* [BayesWitnesses/m2cgen](https://github.com/BayesWitnesses/m2cgen) - Инструмент CLI для трансляции обученных классических моделей машинного обучения в нативный код Rust без зависимостей.
* [conao3/lean-leanfran](https://github.com/conao3/lean-leanfran) [[leanfran](https://crates.io/crates/leanfran)] - Компилирует доказанные функции Lean 4 в Rust, Python, TypeScript, Go, C, Clojure и PHP и проверяет реализации на хосте по спецификациям Lean. [![build badge](https://github.com/conao3/lean-leanfran/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/conao3/lean-leanfran/actions/workflows/ci.yml)
* [erkamyaman/rust-anything](https://github.com/erkamyaman/rust-anything) [[rust-anything](https://crates.io/crates/rust-anything)] - Переносит код с TypeScript, JavaScript, Python, Go, Ruby, Java, C, PHP, C#, Kotlin, PowerShell и Swift на Rust по частям, проверяя каждую часть по записанному поведению оригинала. [![build badge](https://github.com/erkamyaman/rust-anything/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/erkamyaman/rust-anything/actions/workflows/ci.yml)
* [erkamyaman/rustify](https://github.com/erkamyaman/rustify) - Настольное приложение для переноса функций, приложений командной строки и HTTP-серверов на Rust и воспроизведения записанных входных данных для сравнения поведения. [![build badge](https://github.com/erkamyaman/rustify/actions/workflows/checks.yml/badge.svg?branch=main)](https://github.com/erkamyaman/rustify/actions/workflows/checks.yml)
* [immunant/c2rust](https://github.com/immunant/c2rust) - Транслятор из C в Rust и инструмент перекрёстной проверки, построенные на Clang/LLVM.
* [jameysharp/corrode](https://github.com/jameysharp/corrode) - Транслятор из C в Rust, написанный на Haskell.

### Туннели

* [ekzhang/bore](https://github.com/ekzhang/bore) [[bore-cli](https://crates.io/crates/bore-cli)] - Простой TCP-туннель для вывода локальных портов на удалённый сервер в обход NAT-брандмауэров [![Build status](https://img.shields.io/github/actions/workflow/status/ekzhang/bore/ci.yml)](https://github.com/ekzhang/bore/actions)
* [joaoh82/rustunnel](https://github.com/joaoh82/rustunnel) - Самостоятельно размещаемый безопасный туннельный сервер. Выводит локальные сервисы HTTP/HTTPS/TCP/UDP через TLS-шифрованный WebSocket с мультиплексированием yamux; мультирегиональность, метрики Prometheus, MCP server для AI-агентов.
* [ngrok/ngrok-rust](https://github.com/ngrok/ngrok-rust) [[ngrok-rust](https://crates.io/crates/ngrok)] - ngrok — инструмент разработчика, который безопасно выводит ваше локальное приложение в интернет.
* [rathole-org/rathole](https://github.com/rathole-org/rathole) - Безопасный высокопроизводительный обратный прокси для обхода NAT с шифрованием Noise Protocol/TLS и поддержкой горячей перезагрузки конфигурации ![CI](https://img.shields.io/github/actions/workflow/status/rathole-org/rathole/rust.yml?branch=main)

## Библиотеки

### Искусственный интеллект

#### Генетические алгоритмы

* [innoave/genevo](https://github.com/innoave/genevo) - Запуск симуляций генетических алгоритмов (GA) удобным настраиваемым и расширяемым способом.
* [Martin1887/oxigen](https://github.com/Martin1887/oxigen) - Быстрая, параллельная, расширяемая и адаптируемая библиотека генетических алгоритмов. Пример на её основе решает задачу о N ферзях при N = 255 всего за несколько секунд и используя менее 1 МБ ОЗУ.
* [pkalivas/radiate](https://github.com/pkalivas/radiate) - Настраиваемый параллельный движок генетического программирования, способный эволюционно подбирать решения для задач обучения с учителем, без учителя и обучения с подкреплением. Включает полную и настраиваемую реализацию NEAT и Evtree.![Crates.io](https://img.shields.io/crates/v/radiate)
* [willi-kappler/darwin-rs](https://github.com/willi-kappler/darwin-rs) - Эволюционные алгоритмы

#### Google Gemini

* [gemini-client-api](https://crates.io/crates/gemini-client-api) - Библиотека для работы с Google Gemini API. Автоматическое управление контекстом, генерация схем, вызов функций и многое другое.

#### Машинное обучение

См. [[Machine learning](https://crates.io/keywords/machine-learning)]

См. также [About Rust’s Machine Learning Community](https://medium.com/@autumn_eng/about-rust-s-machine-learning-community-4cda5ec8a790#.hvkp56j3f) и [Are we learning yet?](https://www.arewelearningyet.com).

* [AlixANNERAUD/nanoglia](https://github.com/AlixANNERAUD/nanoglia) [[nanoglia](https://crates.io/crates/nanoglia)] - Движок вывода TinyML `no_std`: запускает загружаемые во время выполнения модели TensorFlow Lite на микроконтроллерах, с ускоренными ядрами CMSIS-NN и ESP-NN и без необходимости в куче. [![build badge](https://github.com/AlixANNERAUD/nanoglia/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AlixANNERAUD/nanoglia/actions/workflows/ci.yml)
* [autumnai/leaf](https://github.com/autumnai/leaf) - Фреймворк Open Machine Intelligence.. Проект заброшен. Наиболее активно развиваемый форк — [juice](https://github.com/fff-rs/juice).
* [ave-sergeev/tictonix](https://github.com/Ave-Sergeev/Tictonix) [[tictonix](https://crates.io/crates/tictonix)] - Библиотека, позволяющая преобразовывать токены в эмбеддинги, а также кодировать их позиции.
* [blackportal-ai/delta](https://github.com/blackportal-ai/delta) - Δ Открытый фреймворк машинного обучения на Rust. ![crates.io](https://img.shields.io/crates/v/deltaml.svg) ![build](https://img.shields.io/github/actions/workflow/status/blackportal-ai/delta/core.yml?branch=master)
* [blackportal-ai/nebula](https://github.com/blackportal-ai/nebula) - Менеджер пакетов для наборов данных и моделей машинного обучения. ![build](https://img.shields.io/github/actions/workflow/status/blackportal-ai/nebula/core.yml?branch=master)
* [bosun-ai/swiftide](https://github.com/bosun-ai/swiftide) [[swiftide](https://crates.io/crates/swiftide)] - Быстрое потоковое индексирование, запросы и агентные LLM-приложения.
* [burn](https://github.com/tracel-ai/burn) - Гибкий и комплексный фреймворк глубокого обучения.
* [chelsea0x3b/dfdx](https://github.com/chelsea0x3b/dfdx) - Ускоряемый CUDA фреймворк машинного обучения, использующий многие уникальные возможности Rust. ![Crates.io](https://img.shields.io/crates/v/dfdx)
* [cmccomb/rust-automl](https://github.com/cmccomb/rust-automl) [[automl](https://crates.io/crates/automl)] - Автоматизированные процессы классификации, регрессии и кластеризации на основе SmartCore
* [deadsoul44/perpetual](https://github.com/deadsoul44/perpetual) [[perpetual](https://crates.io/crates/perpetual)] - Самообобщающая машина градиентного бустинга, не требующая оптимизации гиперпараметров.
* [EricLBuehler/mistral.rs](https://github.com/EricLBuehler/mistral.rs) [[mistralrs](https://crates.io/crates/mistralrs)] - Быстрый и гибкий движок вывода LLM с поддержкой мультимодельных моделей, квантования (GGUF/GPTQ/ISQ) и OpenAI-совместимого API
* [Gilfeather/furnace](https://github.com/Gilfeather/furnace) [[furnace-server](https://crates.io/crates/furnace-server)] - Сервер вывода моделей ONNX на чистом Rust, построенный на Burn [![build badge](https://github.com/Gilfeather/furnace/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Gilfeather/furnace/actions/workflows/ci.yml?query=branch%3Amain)
* [guillaume-be/rust-bert](https://github.com/guillaume-be/rust-bert) [[rust_bert](https://crates.io/crates/rust_bert)] - Готовые к использованию конвейеры NLP и языковые модели
* [huggingface/candle](https://github.com/huggingface/candle) [[candle-core](https://crates.io/crates/candle-core)] - минималистичный фреймворк ML с упором на простоту использования и производительность (включая поддержку GPU)
* [huggingface/tokenizers](https://github.com/huggingface/tokenizers) - Токенизаторы Hugging Face для современных конвейеров NLP (оригинальная реализация) с биндингами для Python. [![Build Status](https://github.com/huggingface/tokenizers/workflows/Rust/badge.svg?branch=master)](https://github.com/huggingface/tokenizers/actions)
* [infosave2007/cmf](https://github.com/infosave2007/cmf) [[cortiq-engine](https://crates.io/crates/cortiq-engine)] - Однофайловый формат квантованного LLM (CMF) и рантайм вывода без ML-фреймворка под капотом: CPU, GPU через Vulkan/DX12/Metal, OpenAI-совместимый сервер. [![CI](https://github.com/infosave2007/cmf/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/infosave2007/cmf/actions/workflows/ci.yml)
* [katanemo/plano](https://github.com/katanemo/plano) - Нативный для AI прокси-сервер и слой данных для агентных приложений.
* [LaurentMazare/tch-rs](https://github.com/LaurentMazare/tch-rs) - Биндинги для PyTorch.
* [luminal-ai/luminal](https://github.com/luminal-ai/luminal) [[luminal](https://crates.io/crates/luminal)] - Высокопроизводительный универсальный компилятор вывода с архитектурой в стиле RISC, оптимизацией на основе поиска и нативными бэкендами CUDA/Metal. Поддерживает трансформеры, свёрточные сети и автодифференцирование. [![CI Status](https://img.shields.io/github/actions/workflow/status/luminal-ai/luminal/test-core.yml?style=for-the-badge&logo=github-actions&logoColor=white&branch=main)](https://github.com/luminal-ai/luminal/actions)
* [maciejkula/rustlearn](https://github.com/maciejkula/rustlearn) - Библиотека машинного обучения. [![Circle CI](https://circleci.com/gh/maciejkula/rustlearn.svg?style=svg)](https://app.circleci.com/pipelines/github/maciejkula/rustlearn)
* [Michael-A-Kuykendall/shimmy](https://github.com/Michael-A-Kuykendall/shimmy) [[shimmy](https://crates.io/crates/shimmy)] - Движок вывода WebGPU на чистом Rust с OpenAI-совместимым API и нативной поддержкой GGUF.
* [Michael-A-Kuykendall/shimmytok](https://github.com/Michael-A-Kuykendall/shimmytok) [[shimmytok](https://crates.io/crates/shimmytok)] - Токенизатор на чистом Rust для моделей GGUF, совместимый с токенизацией llama.cpp.
* [Mottl/lightgb3-rs](https://github.com/Mottl/lightgbm3-rs) - Биндинги для LightGBM [![Crates.io](https://img.shields.io/crates/v/lightgbm3.svg)](https://crates.io/crates/lightgbm3) [![build](https://github.com/Mottl/lightgbm3-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Mottl/lightgbm3-rs/actions)
* [nobodywho-ooo/nobodywho](https://github.com/nobodywho-ooo/nobodywho) - Локальный движок вывода LLM, встраиваемый напрямую в игры и приложения без сервера и API-ключа. Поддерживает потоковую генерацию, эмбеддинги, структурированный вывод с ограничением грамматики GBNF и распознавание речи Whisper, есть биндинги для Godot, Flutter, React Native и Swift.
* [Noveum/ai-gateway](https://github.com/Noveum/ai-gateway) [[noveum-ai-gateway](https://crates.io/crates/noveum-ai-gateway)] - OpenAI-совместимый мультипровайдерский AI-шлюз с потоковой передачей и учётом стоимости каждого запроса; работает как бинарный файл, Docker-образ, библиотека или Cloudflare Worker. [![Rust](https://github.com/Noveum/ai-gateway/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/Noveum/ai-gateway/actions/workflows/rust.yml)
* [pegainfer-project/pegainfer](https://github.com/pegainfer-project/pegainfer) - Движок вывода LLM на чистом Rust + CUDA без PyTorch и Python-рантайма — OpenAI-совместимый API, страничный KV-кэш, CUDA Graph, обслуживание моделей от Qwen3 до Kimi-K2 с триллионом параметров.
* [ramsyana/RustTensor](https://github.com/ramsyana/RustTensor) - Высокопроизводительная библиотека тензорных вычислений для машинного обучения, написанная с нуля на Rust, с автоматическим дифференцированием и бэкендами CPU/CUDA.
* [raphaelmansuy/edgequake](https://github.com/raphaelmansuy/edgequake) - Высокопроизводительный фреймворк Graph-RAG, преобразующий документы в интеллектуальные графы знаний.
* [rust-ml/linfa](https://github.com/rust-ml/linfa) - Фреймворк машинного обучения.
* [sipemu/anofox-regression](https://github.com/sipemu/anofox-regression) [[anofox-regression](https://crates.io/crates/anofox-regression)] - Статистические модели регрессии (OLS, Elastic Net, GLM, квантильная и изотоническая) со статистическим выводом в духе R (p-значения, доверительные и прогнозные интервалы) и поддержкой Wasm.
* [smartcorelib/smartcore](https://github.com/smartcorelib/smartcore) - Библиотека машинного обучения [![Build Status](https://img.shields.io/circleci/build/github/smartcorelib/smartcore)]
* [SyntaxSpirits/rust-lstm](https://github.com/SyntaxSpirits/rust-lstm) [[rust-lstm](https://crates.io/crates/rust-lstm)] - Сети LSTM, BiLSTM, GRU и peephole LSTM с обратным распространением во времени, оптимизаторами SGD/Adam/RMSprop, планировщиками скорости обучения, dropout и zoneout. [![Rust](https://github.com/SyntaxSpirits/rust-lstm/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/SyntaxSpirits/rust-lstm/actions/workflows/rust.yml)
* [tag1consulting/feste](https://github.com/tag1consulting/feste) - Языковая модель-трансформер в стиле GPT-2, реализованная с нуля на Rust в образовательных целях.

#### OpenAI

* [0xplaygrounds/rig](https://github.com/0xplaygrounds/rig) - Библиотека для создания агентов и модульных, масштабируемых приложений на LLM
* [64bit/async-openai](https://github.com/64bit/async-openai) [[async-openai](https://crates.io/crates/async-openai)] - Эргономичные биндинги Rust для OpenAI API на основе спецификации OpenAPI.
* [AntigmaLabs/ante](https://github.com/AntigmaLabs/ante) [[ante-llm](https://crates.io/crates/ante-llm)] - Потоковый LLM-клиент для API Anthropic, OpenAI, Gemini и Chat Completions с OpenAI-совместимыми профилями провайдеров (DeepSeek, GLM, Kimi, MiniMax, Qwen); слой моделей кодинг-агента Ante.
* [awakenworks/awaken](https://github.com/awakenworks/awaken) [[awaken](https://crates.io/crates/awaken)] - Рантайм AI-агентов для Rust — типобезопасное состояние, мультипротокольное обслуживание, расширяемость плагинами.
* [bigduu/Bamboo-agent](https://github.com/bigduu/Bamboo-agent) [[bamboo-agent](https://crates.io/crates/bamboo-agent)] - Локально-ориентированная оболочка и рантайм AI-агентов — постоянная память, встроенные инструменты, навыки, MCP, субагенты, рабочие процессы и расписания за единым HTTP + WebSocket API. Встраивается как crate или запускается как сервер.
* [bigfish1913/pi-rust](https://github.com/bigfish1913/pi-rust) [[rpi-agent](https://crates.io/crates/rpi-agent)] - Встраиваемый рантайм кодинг-агентов и терминальный агент с композируемыми провайдерами, инструментами, долговечными сессиями и нативным ABI плагинов. [![CI](https://github.com/bigfish1913/pi-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/bigfish1913/pi-rust/actions/workflows/ci.yml?query=branch%3Amain)
* [liquidos-ai/AutoAgents](https://github.com/liquidos-ai/AutoAgents) [[AutoAgents](https://crates.io/crates/autoagents)] - Мультиагентный фреймворк для создания AI-агентов с нативной поддержкой edge.
* [openai/codex](https://github.com/openai/codex) - Codex CLI — это кодинг-агент от OpenAI, работающий локально.
* [openai/harmony](https://github.com/openai/harmony) [[openai-harmony](https://crates.io/crates/openai-harmony/0.0.3)] - Рендерер формата ответов harmony для использования с gpt-oss.
* [xberg-io/liter-llm](https://github.com/xberg-io/liter-llm) [[liter-llm](https://crates.io/crates/liter-llm)] - Универсальный LLM API клиент для 142+ провайдеров с единым интерфейсом, потоковой передачей и нативными биндингами для 11 языков.
* [zurawiki/tiktoken-rs](https://github.com/zurawiki/tiktoken-rs) [[tiktoken-rs](https://crates.io/crates/tiktoken-rs)] - Библиотека токенизации текста моделями OpenAI с использованием tiktoken. [![CI](https://github.com/zurawiki/tiktoken-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/zurawiki/tiktoken-rs/actions/workflows/ci.yml)

#### Инструменты

* [BAML](https://github.com/BoundaryML/baml) - Простой язык промптинга для создания надёжных AI-рабочих процессов и агентов. Компилятор BAML написан на Rust!
* [brekkylab/ailoy](https://github.com/brekkylab/ailoy) [[ailoy](https://crates.io/crates/ailoy)] - SDK для агентов, дающий каждому агенту собственную песочницу microVM на Linux, с биндингами Python и Node.js
* [Cortex Memory](https://github.com/sopaco/cortex-mem) - Полное решение для памяти агентов: от извлечения и векторного поиска до автоматической оптимизации и дашборда аналитики — из коробки.
* [juyterman1000/entroly](https://github.com/juyterman1000/entroly) - Движок контекстной инженерии на основе информационной теории, использующий обучение с подкреплением для интеллектуальной обрезки и выбора оптимальных фрагментов RAG.
* [magichourhq/magic-hour-rust](https://github.com/magichourhq/magic-hour-rust) [[magic_hour](https://crates.io/crates/magic_hour)] - Официальный Rust SDK для API генерации и редактирования видео, изображений и аудио Magic Hour AI.
* [memvid/memvid](https://github.com/memvid/memvid) [[memvid-core](https://crates.io/crates/memvid-core)] - Переносимый однофайловый слой памяти для AI-агентов с векторным поиском, полнотекстовым поиском и долгосрочным извлечением, упакованный в один файл `.mv2`
* [pydantic/monty](https://github.com/pydantic/monty) - Минимальный и безопасный интерпретатор Python для запуска кода, созданного LLM, в AI-агентах, с микросекундным запуском, строгой песочницей и поддержкой снимков состояния [![CI](https://github.com/pydantic/monty/actions/workflows/ci.yml/badge.svg)](https://github.com/pydantic/monty/actions/workflows/ci.yml)
* [samvallad33/vestige](https://github.com/samvallad33/vestige) - Движок причинно-обоснованных доказательств и операционная система для AI-агентов на основе Strata — дополняемого лога с подписями. Ни векторов, ни RAG. Каждый ответ несёт своё доказательство в виде идентификатора памяти, пути по рёбрам или квитанции, а при сбое причина прослеживается до коммита, его вызвавшего [![CI](https://github.com/samvallad33/vestige/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/samvallad33/vestige/actions/workflows/ci.yml)
* [tenequm/pond](https://github.com/tenequm/pond) [[pond-db](https://crates.io/crates/pond-db)] - Безпотериное хранение и поиск сессий AI-агентов для двенадцати кодинг-клиентов, построенное на Lance поверх локального каталога или бакета S3, с BM25 и опциональным векторным извлечением через CLI, HTTP, MCP и read-only SQL [![build badge](https://github.com/tenequm/pond/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/tenequm/pond/actions/workflows/ci.yml)

### Астрономия

[[astronomy](https://crates.io/keywords/astronomy)]

* [cds-astro/aladin-lite](https://github.com/cds-astro/aladin-lite) - Веб-приложение для визуализации пространственных и планетных обзорных изображений в различных проекциях
* [fitsio](https://crates.io/crates/fitsio) - Библиотека интерфейса fits, оборачивающая cfitsio
* [flosse/rust-sun](https://github.com/flosse/rust-sun) [[sun](https://crates.io/crates/sun)] - Порт JS-библиотеки suncalc на Rust
* [sauravsc/astro-rust](https://github.com/sauravsc/astro-rust) - астрономия

### Асинхронность

* [async-std](https://async.rs/) [[async-std](https://crates.io/crates/async-std)] - Асинхронная версия стандартной библиотеки Rust [![CI](https://github.com/async-rs/async-std/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/async-rs/async-std/actions/workflows/ci.yml)
* [dpc/mioco](https://github.com/dpc/mioco) - Масштабируемая библиотека асинхронной обработки IO на основе корутин
* [igumnoff/gabriel2](https://github.com/igumnoff/gabriel2) [[gabriel2](https://crates.io/crates/gabriel2)] - Gabriel2: Библиотека акторной модели на основе Tokio
* [iii-hq/iii](https://github.com/iii-hq/iii) [[iii-sdk](https://crates.io/crates/iii-sdk)] - Распределённый рантайм для компоновки сервисов на примитивах Worker-Function-Trigger. Каталог в реальном времени, отслеживаемые вызовы функций и мультиязычные SDK (Rust, Node.js, Python). Движок написан на Rust (ELv2), SDK — под Apache 2.0.
* [mio](https://github.com/tokio-rs/mio) - MIO — это лёгкая библиотека IO, ориентированная на минимальные накладные расходы поверх абстракций ОС
* [nextest-rs/future-queue](https://github.com/nextest-rs/future-queue) [[future-queue](https://crates.io/crates/future-queue)] - Адаптеры потоков для параллельного выполнения future с взвешенными лимитами конкурентности и необязательными лимитами по группам.
* [rust-lang/futures-rs](https://github.com/rust-lang/futures-rs) - Future с нулевыми накладными расходами
* [t3hmrman/async-dropper](https://github.com/t3hmrman/async-dropper) [[async-dropper](https://crates.io/crates/async-dropper)] - Реализация `AsyncDrop`
* [TeaEntityLab/fpRust](https://github.com/TeaEntityLab/fpRust) - Monad/MonadIO, Handler, Coroutine/doNotation, возможности функционального программирования для Rust
* [tellus-rs/tellus](https://github.com/tellus-rs/tellus) [[tellus](https://crates.io/crates/tellus)] - Акторы для Rust с синхронными обработчиками, упорядоченным наблюдением за завершением, супервизионом, event sourcing и кластеризацией [![CI](https://github.com/tellus-rs/tellus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/tellus-rs/tellus/actions/workflows/ci.yml)
* [tokio-rs/tokio](https://github.com/tokio-rs/tokio) - Рантайм для написания надёжных, асинхронных и лёгких приложений на языке программирования Rust.
* [tqwewe/kameo](https://github.com/tqwewe/kameo) - Отказоустойчивые асинхронные акторы на основе Tokio
* [Xudong-Huang/may](https://github.com/Xudong-Huang/may) - Библиотека корутин со стеком
* [zonyitoo/coio-rs](https://github.com/zonyitoo/coio-rs) - Библиотека корутин I/O с планировщиком work-stealing

### Аудио и музыка

[[audio](https://crates.io/keywords/audio)]

* [aschey/stream-download-rs](https://github.com/aschey/stream-download-rs) [[stream-download](https://crates.io/crates/stream-download)] - Библиотека для потоковой передачи аудио, видео и другого мультимедийного контента [![build badge](https://github.com/aschey/stream-download-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/aschey/stream-download-rs/actions)
* [gradium-ai/xn-ptts](https://github.com/gradium-ai/xn-ptts) [[ptts](https://crates.io/crates/ptts)] - Потоковый вывод моделей синтеза речи Phonon на CPU, GPU, мобильных устройствах и в браузерах [![Rust CI](https://github.com/gradium-ai/xn-ptts/actions/workflows/rust-ci.yml/badge.svg?branch=main)](https://github.com/gradium-ai/xn-ptts/actions/workflows/rust-ci.yml)
* [hound](https://crates.io/crates/hound) - Библиотека кодирования и декодирования WAV
* [insomnimus/nodi](https://github.com/insomnimus/nodi) [[nodi](https://crates.io/crates/nodi)] - Библиотека для воспроизведения и абстракции MIDI-файлов. [![build badge](https://github.com/insomnimus/nodi/actions/workflows/main.yml/badge.svg?branch=main)](https://github.com/insomnimus/nodi/actions)
* [jhasse/ears](https://github.com/jhasse/ears) - Простая библиотека для воспроизведения звуков и музыки поверх OpenAL и libsndfile
* [kent-tokyo/acorde](https://github.com/kent-tokyo/acorde) [[acorde](https://crates.io/crates/acorde)] - Библиотека нотации для чтения и записи MusicXML и MIDI, редактирования партитур с отменой/повтором и их вёрстки, с сопутствующими crate для рендеринга SVG и PDF, анализа гармонии и WebAssembly [![CI](https://github.com/kent-tokyo/acorde/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/kent-tokyo/acorde/actions/workflows/ci.yml)
* [musitdev/portmidi-rs](https://github.com/musitdev/portmidi-rs) - Биндинги [PortMidi](https://portmedia.sourceforge.net/portmidi/)
* [ozankasikci/rust-music-theory](https://github.com/ozankasikci/rust-music-theory) - Библиотека теории музыки
* [pdeljanov/Symphonia](https://github.com/pdeljanov/Symphonia) - Библиотека декодирования аудио и разделения медиапотоков с поддержкой AAC, FLAC, MP3, MP4, OGG, Vorbis и WAV.
* [Remade-With-Rust/rusty-opus](https://github.com/Remade-With-Rust/rusty-opus) [[rusty-opus](https://crates.io/crates/rusty-opus)] - Аудиокодек Opus на чистом Rust (RFC 6716): кодировщик и декодировщик. [![build badge](https://github.com/Remade-With-Rust/rusty-opus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Remade-With-Rust/rusty-opus/actions/workflows/ci.yml)
* [Remade-With-Rust/rusty_flac](https://github.com/Remade-With-Rust/rusty_flac) [[rusty_flac](https://crates.io/crates/rusty_flac)] - Кодировщик и декодировщик FLAC на чистом Rust.
* [RustAudio](https://github.com/RustAudio)
  * [RustAudio/cpal](https://github.com/RustAudio/cpal) - Низкоуровневая кроссплатформенная библиотека аудио I/O. [![Actions Status](https://github.com/RustAudio/cpal/workflows/cpal/badge.svg?branch=master)](https://github.com/RustAudio/cpal/actions)
  * [RustAudio/rodio](https://github.com/RustAudio/rodio) - Библиотека воспроизведения аудио
  * [RustAudio/rust-portaudio](https://github.com/RustAudio/rust-portaudio) - Биндинги PortAudio
* [Serial-ATA/lofty-rs](https://github.com/Serial-ATA/lofty-rs) [[lofty](https://crates.io/crates/lofty)] - Библиотека для чтения и редактирования метаданных различных аудиоформатов [![build badge](https://github.com/Serial-ATA/lofty-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Serial-ATA/lofty-rs/actions)
* [VoxRT/LinnetTTS](https://github.com/VoxRT/LinnetTTS) - Потоковый локальный нейросетевой синтез речи, 41 млн параметров, рантайм на Rust, биндинги Android/iOS/Linux/Python [![CI](https://github.com/VoxRT/LinnetTTS/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/VoxRT/LinnetTTS/actions/workflows/ci.yml)

### Аутентификация

* [constantoine/totp-rs](https://github.com/constantoine/totp-rs) [[totp-rs](https://crates.io/crates/totp-rs)] - Библиотека 2FA для генерации и проверки токенов на основе TOTP ![Build Status](https://github.com/constantoine/totp-rs/workflows/Rust/badge.svg)
* [GunduLabs/gaze](https://github.com/GunduLabs/gaze) - Аутентификация по лицу для Linux с распознаванием лиц на устройстве, интеграцией PAM и инструментами для входа, экрана блокировки, sudo и управления рабочим столом. [![CI](https://github.com/GunduLabs/gaze/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/GunduLabs/gaze/actions/workflows/ci.yml)
* [issuerd/issuerd](https://github.com/issuerd/issuerd) [[issuerd](https://crates.io/crates/issuerd)] - IAM-сервер, совместимый с Keycloak, на OIDC/OAuth2 с DPoP, CIBA и обменом токенами по RFC 8693; поставляется в виде одного самодостаточного бинарного файла [![CI](https://github.com/issuerd/issuerd/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/issuerd/issuerd/actions/workflows/ci.yml)
* [Keats/jsonwebtoken](https://github.com/Keats/jsonwebtoken) - Библиотека [JSON Web Token](https://en.wikipedia.org/wiki/JSON_Web_Token)
* [oauth2](https://github.com/ramosbugs/oauth2-rs) - Расширяемая строго типизированная библиотека клиента OAuth2
* [oxide-auth](https://github.com/197g/oxide-auth) - Библиотека сервера OAuth2 для использования в сочетании с actix или другими фронтендами, с набором настраиваемых и подключаемых бэкендов [![CI](https://github.com/197g/oxide-auth/actions/workflows/ci.yml/badge.svg)](https://github.com/197g/oxide-auth/actions/workflows/ci.yml)
* [sgrust01/jwtvault](https://github.com/sgrust01/jwtvault) - Асинхронная библиотека для управления и оркестрации рабочих процессов JWT
* [tenuo-ai/tenuo](https://github.com/tenuo-ai/tenuo) [[tenuo](https://crates.io/crates/tenuo)] - Авторизация на основе возможностей для AI-агентов. Подписанные ордера задают область вызовов инструментов и аргументов и сужаются только при делегировании [![CI](https://github.com/tenuo-ai/tenuo/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/tenuo-ai/tenuo/actions/workflows/ci.yml)
* [yup-oauth2](https://github.com/dermesser/yup-oauth2) - Реализация клиента oauth2 с потоками Device, Installed и Service Account

### Автомобили

* [idletea/tokio-socketcan](https://github.com/idletea/tokio-socketcan) [[tokio-socketcan](https://crates.io/crates/tokio-socketcan)] - Поддержка Linux SocketCAN для tokio на основе crate socketcan
* [marcelbuesing/tokio-socketcan-bcm](https://github.com/marcelbuesing/tokio-socketcan-bcm) [[tokio-socketcan-bcm](https://crates.io/crates/tokio-socketcan-bcm)] - Поддержка Linux SocketCAN BCM для tokio
* [mbr/socketcan](https://github.com/socketcan-rs/socketcan-rs) [[socketcan](https://crates.io/crates/socketcan)] - Библиотека Linux SocketCAN
* [oxibus/can-dbc](https://github.com/oxibus/can-dbc) [[can-dbc](https://crates.io/crates/can-dbc)] - Парсер формата DBC
* [Sensirion/lin-bus](https://github.com/Sensirion/lin-bus-rs) [[lin-bus](https://crates.io/crates/lin-bus)] - Трейты драйвера шины LIN и реализация протокола [![build badge](https://circleci.com/gh/Sensirion/lin-bus-rs.svg?style=svg)](https://app.circleci.com/pipelines/github/Sensirion/lin-bus-rs)

### Биоинформатика

* [Ekin-Kahraman/rustscenic](https://github.com/Ekin-Kahraman/rustscenic) - Основные этапы анализа генных регуляторных сетей pySCENIC и SCENIC+ с бэкендом на Rust и Python API. [![CI](https://github.com/Ekin-Kahraman/rustscenic/actions/workflows/audit.yml/badge.svg?branch=main)](https://github.com/Ekin-Kahraman/rustscenic/actions/workflows/audit.yml)
* [polars-bio](https://github.com/biodatageeks/polars-bio) - Экстремально быстрые биоинформатические операции над Python DataFrame ![PyPI - Version](https://img.shields.io/pypi/v/polars-bio)
* [Rust-Bio](https://github.com/rust-bio) - библиотеки биоинформатики.

### Кэширование

* [06chaynes/http-cache](https://github.com/06chaynes/http-cache) [[http-cache](https://crates.io/crates/http-cache)] - Промежуточное ПО кэширования, следующее правилам кэширования HTTP [![build badge](https://github.com/06chaynes/http-cache/workflows/http-cache/badge.svg)](https://github.com/06chaynes/http-cache/actions/workflows/http-cache.yml)
* [aisk/rust-memcache](https://github.com/aisk/rust-memcache) - Библиотека клиента Memcached
* [al8n/stretto](https://github.com/al8n/stretto) - Высокопроизводительный потокобезопасный кэш в памяти [![build badge](https://github.com/al8n/stretto/actions/workflows/ci.yml/badge.svg)](https://github.com/al8n/stretto/actions/workflows/ci.yml)
* [hit-box/hitbox](https://github.com/hit-box/hitbox) [[hitbox](https://crates.io/crates/hitbox)] - Декларативный фреймворк оркестрации кэша с HTTP-промежуточным ПО и многоуровневыми бэкендами [![CI](https://github.com/hit-box/hitbox/actions/workflows/CI.yml/badge.svg)](https://github.com/hit-box/hitbox/actions/workflows/CI.yml)
* [jaemk/cached](https://github.com/jaemk/cached) - Простое кэширование/мемоизация функций
* [kunobi-ninja/kache](https://github.com/kunobi-ninja/kache) [[kache](https://crates.io/crates/kache)] - Кэш компилятора с адресацией по содержимому для Rust и C/C++ ([website](https://ninja.kunobi.com/kache)) [![CI](https://github.com/kunobi-ninja/kache/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/kunobi-ninja/kache/actions/workflows/ci.yml)
* [moka-rs/moka](https://github.com/moka-rs/moka) - Высокопроизводительная конкурентная библиотека кэширования, вдохновлённая библиотекой Caffeine для Java [![build badge](https://github.com/moka-rs/moka/workflows/CI/badge.svg)](https://github.com/moka-rs/moka/actions/workflows/CI.yml)
* [mozilla/sccache](https://github.com/mozilla/sccache/) - Общий кэш компиляции, отличная компиляция
* [salsa-rs/salsa](https://github.com/salsa-rs/salsa) [[salsa](https://crates.io/crates/salsa)] - Универсальный фреймворк вычислений по запросу с инкрементализацией и мемоизированными запросами, вдохновлённый системой запросов rustc. [![Test](https://github.com/salsa-rs/salsa/workflows/Test/badge.svg)](https://github.com/salsa-rs/salsa/actions?query=workflow%3ATest)
* [zkat/cacache-rs](https://github.com/zkat/cacache-rs) - Высокопроизводительный конкурентный дисковый кэш с адресацией по содержимому, оптимизированный для async API [![build badge](https://github.com/zkat/cacache-rs/workflows/CI/badge.svg)](https://github.com/zkat/cacache-rs/actions/workflows/ci.yml)

### Облако

* AWS [[aws](https://crates.io/keywords/aws)]
  * [aws/aws-lambda-rust-runtime](https://github.com/aws/aws-lambda-rust-runtime) [[lambda_runtime](https://crates.io/crates/lambda_runtime)] - Рантайм для AWS Lambda [![build badge](https://github.com/aws/aws-lambda-rust-runtime/workflows/Rust/badge.svg)](https://github.com/aws/aws-lambda-rust-runtime/actions)
  * [awslabs/aws-sdk-rust](https://github.com/awslabs/aws-sdk-rust) - Новый AWS SDK
  * [faiscadev/fakecloud](https://github.com/faiscadev/fakecloud) [[fakecloud](https://crates.io/crates/fakecloud)] - Локальный эмулятор облака AWS для разработки и тестирования. [![CI](https://github.com/faiscadev/fakecloud/workflows/CI/badge.svg?branch=main)](https://github.com/faiscadev/fakecloud/actions)
  * [rusoto/rusoto](https://github.com/rusoto/rusoto) - AWS SDK для Rust
* Azure
  * [Azure/azure-sdk-for-rust](https://github.com/Azure/azure-sdk-for-rust) - Официальный Azure SDK для Rust
* Балансировщик нагрузки
  * [Convey](https://github.com/bparli/convey) - Балансировщик нагрузки уровня 4 с динамической загрузкой конфигурации.
* Мультиоблако
  * [Qovery/engine](https://github.com/Qovery/engine) - Библиотека абстрактного слоя, которая позволяет развернуть приложение у облачного провайдера всего за несколько минут

### Командная строка

* Разбор аргументов
  * [aisk/rust-fire](https://github.com/aisk/rust-fire) [[fire](https://crates.io/crates/fire)] - Превращайте вашу функцию (функции) в приложение командной строки одной строкой кода [![CI](https://github.com/aisk/rust-fire/actions/workflows/ci.yml/badge.svg)](https://github.com/aisk/rust-fire/actions/workflows/ci.yml)
  * [AlixANNERAUD/getargs_derive](https://github.com/AlixANNERAUD/getargs_derive) [[getargs-derive](https://crates.io/crates/getargs-derive)] - Парсер аргументов в стиле Clap с поддержкой derive для `no_std` и встраиваемого Rust: нулевые аллокации, справка на этапе компиляции, подкоманды и автодополнение для оболочек. [![build badge](https://github.com/AlixANNERAUD/getargs_derive/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/AlixANNERAUD/getargs_derive/actions/workflows/check.yml)
  * [clap-rs](https://github.com/clap-rs/clap) [[clap](https://crates.io/crates/clap)] - Простой в использовании и полнофункциональный парсер аргументов командной строки
  * [cliparser](https://crates.io/crates/cliparser) - Простой парсер командной строки. [![build badge](https://github.com/sagiegurari/cliparser/actions/workflows/ci.yml/badge.svg)](https://github.com/sagiegurari/cliparser/actions)
  * [google/argh](https://github.com/google/argh) [[argh](https://crates.io/crates/argh)] - Derive-парсер аргументов со строгими правилами, оптимизированный под размер кода [![build badge](https://github.com/google/argh/workflows/Argh/badge.svg?branch=master)](https://github.com/google/argh/actions)
  * [ksk001100/seahorse](https://github.com/ksk001100/seahorse) [[seahorse](https://crates.io/crates/seahorse)] - Минималистичный фреймворк для CLI [![Build status](https://github.com/ksk001100/seahorse/workflows/CI/badge.svg?branch=master)](https://github.com/ksk001100/seahorse/actions)
  * [TeXitoi/structopt](https://github.com/TeXitoi/structopt) [[structopt](https://crates.io/crates/structopt)] - разбор аргументов командной строки через определение структуры
* Визуализация данных
  * [nukesor/comfy-table](https://github.com/nukesor/comfy-table) [[comfy-table](https://crates.io/crates/comfy-table)] - Красивые динамические таблицы для ваших инструментов командной строки. [![Build status](https://github.com/Nukesor/comfy-table/workflows/Tests/badge.svg?branch=master)](https://github.com/Nukesor/comfy-table/actions)
  * [zhiburt/tabled](https://github.com/zhiburt/tabled) [[tabled](https://crates.io/crates/tabled)] - Простая в использовании библиотека для красивого вывода таблиц из структур и перечислений. [![Build Status](https://github.com/zhiburt/tabled/actions/workflows/ci.yml/badge.svg)](https://github.com/zhiburt/tabled/actions)
* Дизайн, ориентированный на человека
  * [rust-cli/human-panic](https://github.com/rust-cli/human-panic) [[human-panic](https://crates.io/crates/human-panic)] - сообщения panic, понятные людям
* Редактор строк
  * [kkawakam/rustyline](https://github.com/kkawakam/rustyline) [[rustyline](https://crates.io/crates/rustyline)] - реализация readline
  * [MovingtoMars/liner](https://github.com/MovingtoMars/liner) [[liner](https://crates.io/crates/liner)] - библиотека с функциональностью, подобной readline
  * [murarth/linefeed](https://github.com/murarth/linefeed) [[linefeed](https://crates.io/crates/linefeed)] - Настраиваемое, расширяемое интерактивное чтение строк
  * [nushell/reedline](https://github.com/nushell/reedline) [[reedline](https://crates.io/crates/reedline)] - Богатый возможностями редактор строк, на котором работает Nushell. Поддерживает подсветку синтаксиса, автодополнение по Tab, многострочный ввод, историю, сочетания клавиш vi/emacs и Unicode. [![Crates.io](https://img.shields.io/crates/v/reedline)](https://crates.io/crates/reedline)
  * [srijs/rust-copperline](https://github.com/srijs/rust-copperline) [[copperline](https://crates.io/crates/copperline)] - библиотека редактирования строк командной строки
* Прочее
  * [mgrachev/update-informer](https://github.com/mgrachev/update-informer) [[update-informer](https://crates.io/crates/update-informer)] - Уведомлятор об обновлениях для приложений CLI. Проверяет наличие новой версии на Crates.io и GitHub [![build badge](https://github.com/mgrachev/update-informer/workflows/CI/badge.svg)](https://github.com/mgrachev/update-informer/actions)
* Пайплайн
  * [hniksic/rust-subprocess](https://github.com/hniksic/rust-subprocess) [[subprocess](https://crates.io/crates/subprocess)] - средства взаимодействия с внешними конвейерами
  * [imp/pager-rs](https://gitlab.com/imp/pager-rs) [[pager](https://crates.io/crates/pager)] - передавайте вывод через внешний постраничный просмотрщик
  * [oconnor663/duct.rs](https://github.com/oconnor663/duct.rs) [[duct](https://crates.io/crates/duct)] - Построитель конвейеров подпроцессов и перенаправления ввода-вывода
  * [rust-cli/rexpect](https://github.com/rust-cli/rexpect) [[rexpect](https://crates.io/crates/rexpect)] - автоматизация интерактивных приложений, таких как ssh, ftp, passwd и т.п. [![CI](https://github.com/rust-cli/rexpect/actions/workflows/ci.yml/badge.svg)](https://github.com/rust-cli/rexpect/actions/workflows/ci.yml)
  * [zhiburt/expectrl](https://github.com/zhiburt/expectrl) [[expectrl](https://crates.io/crates/expectrl)] - Библиотека для управления интерактивными программами в псевдотерминале [![build badge](https://github.com/zhiburt/expectrl/actions/workflows/ci.yml/badge.svg)](https://github.com/zhiburt/expectrl/actions/workflows/ci.yml)
* Прогресс
  * [a8m/pb](https://github.com/a8m/pb) [[pbr](https://crates.io/crates/pbr)] - консольная индикаторная полоса
  * [clitic/kdam](https://github.com/clitic/kdam) [[kdam](https://crates.io/crates/kdam)] - Библиотека консольных индикаторных полос, вдохновлённая tqdm и rich.progress [![CI](https://github.com/clitic/kdam/actions/workflows/tests.yml/badge.svg)](https://github.com/clitic/kdam/actions/workflows/tests.yml)
  * [console-rs/indicatif](https://github.com/console-rs/indicatif) [[indicatif](https://crates.io/crates/indicatif)] - отображение прогресса пользователям
  * [etienne-napoleone/spinach](https://github.com/etienne-napoleone/spinach) [[spinach](https://crates.io/crates/spinach)] - Практичный спиннер. [![CI](https://github.com/etienne-napoleone/spinach/actions/workflows/ci.yml/badge.svg)](https://github.com/etienne-napoleone/spinach/actions/workflows/ci.yml)
  * [FGRibreau/spinners](https://github.com/FGRibreau/spinners) [[spinners](https://crates.io/crates/spinners)] - 60+ элегантных терминальных спиннеров
  * [vyfor/rattles](https://github.com/vyfor/rattles) [[rattles](https://crates.io/crates/rattles)] - Минималистичная библиотека терминальных спиннеров без зависимостей.
* Приглашение ввода
  * [hashmismatch/terminal_cli.rs](https://github.com/hashmismatch/terminal_cli.rs) [[terminal_cli](https://crates.io/crates/terminal_cli)] - создание интерактивного приглашения для ввода команд
  * [mikaelmello/inquire](https://github.com/mikaelmello/inquire) [[inquire](https://crates.io/crates/inquire)] - Библиотека для создания интерактивных приглашений ввода в терминалах. [![Build status](https://github.com/mikaelmello/inquire/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/mikaelmello/inquire/actions)
  * [starship/starship](https://starship.rs/) [[starship](https://crates.io/crates/starship)] - Минималистичный, чрезвычайно быстрый и полностью настраиваемый промпт для любой оболочки [![Build status](https://github.com/starship/starship/actions/workflows/workflow.yml/badge.svg)](https://github.com/starship/starship/actions)
  * [ynqa/promkit](https://github.com/ynqa/promkit) [[promkit](https://crates.io/crates/promkit)] - Набор инструментов для создания интерактивных инструментов командной строки [![ci](https://github.com/ynqa/promkit/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ynqa/promkit/actions/workflows/ci.yml)
* Стиль
  * [colored](https://github.com/colored-rs/colored) [[colored](https://crates.io/crates/colored)] - Окрашивание терминала настолько простое, что вы уже знаете, как это делать!
  * [console-rs/dialoguer](https://github.com/console-rs/dialoguer) [[dialoguer](https://crates.io/crates/dialoguer)] - Библиотека для приглашений ввода в командной строке и подобных вещей.
  * [LukasKalbertodt/bunt](https://github.com/LukasKalbertodt/bunt) [[bunt](https://crates.io/crates/bunt)] - кросс-платформенные цвета и оформление терминала с помощью макросов [![Build status](https://github.com/LukasKalbertodt/bunt/actions/workflows/ci.yml/badge.svg)](https://github.com/LukasKalbertodt/bunt/actions?query=workflow%3ACI+branch%3Amaster)
  * [LukasKalbertodt/term-painter](https://github.com/LukasKalbertodt/term-painter) [[term-painter](https://crates.io/crates/term-painter)] - кросс-платформенный стилизованный вывод в терминал
  * [ogham/rust-ansi-term](https://github.com/ogham/rust-ansi-term) [[ansi_term](https://crates.io/crates/ansi_term)] - управление цветами и форматированием на ANSI-терминалах
  * [SergioBenitez/yansi](https://github.com/SergioBenitez/yansi) [[yansi](https://crates.io/crates/yansi)] - Невероятно простая библиотека окраски ANSI-терминала
* TUI
  * [AppCUI](https://github.com/gdt050579/AppCUI-rs) [[appcui](https://crates.io/crates/appcui)] - Полнофункциональный кросс-платформенный TUI/CUI-фреймворк на Rust со встроенными виджетами, управлением компоновкой, анимациями, поддержкой Unicode и темами.
  * BearLibTerminal
    * [cfyzium/bearlibterminal](https://github.com/nabijaczleweli/BearLibTerminal.rs) [[bear-lib-terminal](https://crates.io/crates/bear-lib-terminal)] - биндинги [BearLibTerminal](https://github.com/tommyettinger/BearLibTerminal)
  * [ccbrown/iocraft](https://github.com/ccbrown/iocraft) [[iocraft](https://crates.io/crates/iocraft)] - Crate для красивых, тщательно сконструированных CLI, TUI и текстового ввода-вывода. [![Build status](https://github.com/ccbrown/iocraft/actions/workflows/commit.yaml/badge.svg?branch=main)](https://github.com/ccbrown/iocraft/actions) [![docs.rs](https://img.shields.io/docsrs/iocraft)](https://docs.rs/iocraft/)
  * [gyscos/Cursive](https://github.com/gyscos/Cursive) [[cursive](https://crates.io/crates/cursive)] - создание выразительных TUI-приложений
  * [ivanceras/titik](https://github.com/ivanceras/titik) - кросс-платформенная библиотека TUI-виджетов, цель которой — предоставление интерактивных виджетов
  * [ncurses](https://invisible-island.net/ncurses/ncurses.html) биндинги
    * [ihalila/pancurses](https://github.com/ihalila/pancurses) [[pancurses](https://crates.io/crates/pancurses)] - библиотека curses, поддерживает linux и windows
  * [ogham/rust-term-grid](https://github.com/ogham/rust-term-grid) [[term_grid](https://crates.io/crates/term_grid)] - Библиотека для раскладки элементов в сетку
  * [ratatui-org/ratatui](https://github.com/ratatui/ratatui) [[ratatui](https://crates.io/crates/ratatui)] - Библиотека, целиком посвящённая созданию интерфейсов пользователя в терминале (TUI)
  * [redox-os/termion](https://github.com/redox-os/termion) [[termion](https://crates.io/crates/termion)] - Библиотека без привязок для управления терминалами/TTY
  * [ruterm](https://crates.io/crates/ruterm) - крошечная и простая библиотека для работы с TTY
  * [subinium/SuperLightTUI](https://github.com/subinium/SuperLightTUI) [[superlighttui](https://crates.io/crates/superlighttui)] - Библиотека TUI с немедленным режимом, 50+ виджетов, компоновка flexbox и система анимаций [![CI](https://github.com/subinium/SuperLightTUI/actions/workflows/ci.yml/badge.svg)](https://github.com/subinium/SuperLightTUI/actions/workflows/ci.yml)
  * Termbox
    * [gchp/rustbox](https://github.com/gchp/rustbox) [[rustbox](https://crates.io/crates/rustbox)] - биндинги к [Termbox](https://github.com/nsf/termbox)
  * [TimonPost/crossterm](https://github.com/crossterm-rs/crossterm) [[crossterm](https://crates.io/crates/crossterm)] - кросс-платформенная библиотека терминала

### Сжатие

* [7z](https://7-zip.org/7z.html)
  * [hasenbanck/sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2) [[sevenz-rust2](https://crates.io/crates/sevenz-rust2)] - Декомпрессор/компрессор 7z, написанный на чистом Rust [![Rust](https://github.com/hasenbanck/sevenz-rust2/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/hasenbanck/sevenz-rust2/actions/workflows/rust.yml)
* [aperiodic-io/tparquet](https://github.com/aperiodic-io/tparquet) [[tparquet](https://crates.io/crates/tparquet)] - Parquet с кодеком pcodec для числовых столбцов: торговые и тиковые файлы примерно вдвое меньше по размеру, чем ZSTD, без потерь и по-прежнему читаемые как Parquet [![build badge](https://github.com/aperiodic-io/tparquet/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/aperiodic-io/tparquet/actions/workflows/rust.yml)
* [Brotli](https://opensource.googleblog.com/2015/09/introducing-brotli-new-compression.html)
  * [dropbox/rust-brotli](https://github.com/dropbox/rust-brotli) - Декомпрессор Brotli, который при желании обходит стандартную библиотеку
  * [ende76/brotli-rs](https://github.com/ende76/brotli-rs) - реализация сжатия Brotli
* bzip2
  * [trifectatechfoundation/bzip2-rs](https://github.com/trifectatechfoundation/bzip2-rs) - биндинги [libbz2](https://www.sourceware.org/bzip2/)
* gzip
  * [zopfli](https://github.com/zopfli-rs/zopfli) [[zopfli](https://crates.io/crates/zopfli)] - реализация алгоритма сжатия Zopfli для более качественного сжатия deflate или zlib
* gzp
  * [sstadick/gzp](https://github.com/sstadick/gzp/) - многопоточное кодирование и декодирование форматов deflate и snappy
* LZMA
  * [hasenbanck/lzma-rust2](https://github.com/hasenbanck/lzma-rust2) [[lzma-rust2](https://crates.io/crates/lzma-rust2)] - Сжатие LZMA / LZMA2 / LZIP / XZ, перенесённое из [tukaani xz for java](https://tukaani.org/xz/java.html) [![Rust](https://github.com/hasenbanck/lzma-rust2/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/hasenbanck/lzma-rust2/actions/workflows/rust.yml)
* miniz
  * [rust-lang/flate2-rs](https://github.com/rust-lang/flate2-rs) - биндинги [miniz](https://code.google.com/archive/p/miniz) [![build badge](https://github.com/rust-lang/flate2-rs/workflows/CI/badge.svg?branch=master)](https://github.com/rust-lang/flate2-rs/actions)
* [paxit](https://github.com/roquess/paxit) [[paxit](https://crates.io/crates/paxit)] - Гибкая библиотека сжатия и распаковки файлов с использованием различных алгоритмов (zip, tar, gzip, xz, zst и т.п.), с модульной конструкцией для простого расширения
* tar
  * [composefs/tar-rs](https://github.com/composefs/tar-rs) - чтение и запись архивов tar
* zip
  * [zip-rs/zip2](https://github.com/zip-rs/zip2) [[zip](https://crates.io/crates/zip)] - чтение и запись архивов ZIP
* zstd
  * [gyscos/zstd-rs](https://github.com/gyscos/zstd-rs) - биндинги Rust для библиотеки сжатия zstd
  * [structured-world/structured-zstd](https://github.com/structured-world/structured-zstd) [[structured-zstd](https://crates.io/crates/structured-zstd)] - Сжатие и распаковка Zstandard на чистом Rust [![CI](https://github.com/structured-world/structured-zstd/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/structured-world/structured-zstd/actions/workflows/ci.yml)

### Вычисления

* [alphaville/optimization-engine](https://github.com/alphaville/optimization-engine) [[optimization-engine](https://crates.io/crates/optimization_engine)] - Optimization Engine (OpEn) — решатель задач ограничённой невыпуклой оптимизации [![Continuous integration](https://github.com/alphaville/optimization-engine/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/alphaville/optimization-engine/actions/workflows/ci.yml)
* [argmin-rs/argmin](https://github.com/argmin-rs/argmin) [[argmin](https://crates.io/crates/argmin)] - Библиотека оптимизации
* [BLAS](https://en.wikipedia.org/wiki/Basic_Linear_Algebra_Subprograms) [[blas](https://crates.io/keywords/blas)]
  * [mikkyang/rust-blas](https://github.com/mikkyang/rust-blas) - биндинги BLAS
* [calebwin/emu](https://github.com/calebwin/emu) - Язык для числовых вычислений на GPGPU
* [cmccomb/vote](https://github.com/cmccomb/vote) [[vote](https://crates.io/crates/vote)] - Общие методы агрегации предпочтений и голосования
* [dimforge/nalgebra](https://github.com/dimforge/nalgebra) - библиотека линейной алгебры для малых размерностей
* [faer-rs](https://github.com/sarah-quinones/faer-rs) [[faer](https://crates.io/crates/faer)] - Фундамент линейной алгебры для Rust
* [fastnum](https://github.com/neogenie/fastnum) [fastnum](https://crates.io/crates/fastnum) - Быстрые десятичные числа с точным представлением, реализованные на чистом Rust. Подходят для финансовых, криптовалютных и любых других вычислений с фиксированной точностью.
* [GSL](http://www.gnu.org/software/gsl/)
  * [GuillaumeGomez/rust-GSL](https://github.com/GuillaumeGomez/rust-GSL) - биндинги GSL
* [jolars/basin](https://github.com/jolars/basin) [[basin](https://crates.io/crates/basin)] - Библиотека численной оптимизации с решателями первого порядка, без производных, нелинейным наименьших квадратов, эволюционными и с ограничениями, обобщённая над бэкендами линейной алгебры [![CI](https://github.com/jolars/basin/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/jolars/basin/actions/workflows/ci.yml)
* [LAPACK](https://en.wikipedia.org/wiki/LAPACK)
  * [stainless-steel/lapack](https://github.com/blas-lapack-rs/lapack) - биндинги LAPACK
* [ml-rust/numr](https://github.com/ml-rust/numr) [[numr](https://crates.io/crates/numr)] - Библиотека числовых вычислений для Rust, вдохновлённая NumPy: тензоры, линейная алгебра, FFT, статистика, автоматическое дифференцирование и ускорение на GPU. [![CI](https://github.com/ml-rust/numr/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ml-rust/numr/actions/workflows/ci.yml)
* [oximo-rs/oximo](https://github.com/oximo-rs/oximo) [[oximo](https://crates.io/crates/oximo)] - Библиотека алгебраического моделирования для линейной, нелинейной и смешанно-целочисленной оптимизации с несколькими бэкендами решателей [![CI](https://github.com/oximo-rs/oximo/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/oximo-rs/oximo/actions/workflows/ci.yml)
* Параллельные вычисления
  * [arrayfire/arrayfire-rust](https://github.com/arrayfire/arrayfire-rust) - биндинги [Arrayfire](https://github.com/arrayfire)
  * [autumnai/collenchyma](https://github.com/autumnai/collenchyma) - Расширяемый, модульный и не привязанный к бэкенду фреймворк для параллельных высокопроизводительных вычислений на CUDA, OpenCL и обычном CPU хоста.
  * [luqmana/rust-opencl](https://github.com/luqmana/rust-opencl) - биндинги [OpenCL](https://www.khronos.org/opencl/)
* Наука
  * [Axect/Peroxide](https://github.com/Axect/Peroxide) - Числовая библиотека Rust с инструментами линейной алгебры, численного анализа, статистики и машинного обучения на чистом Rust
  * [cmccomb/structural-shapes](https://github.com/cmccomb/structural-shapes) [[structural-shapes](https://crates.io/crates/structural-shapes)] - Сечения и данные AISC для распространённых конструкционных профилей
  * [cool-japan/scirs](https://github.com/cool-japan/scirs) - Готовое к продакшену научное вычисление на чистом Rust: линейная алгебра, оптимизация, статистика, нейронные сети и не только. API вдохновлён SciPy из Python.
  * [cpmech/russell](https://github.com/cpmech/russell) - Научная библиотека Rust для численной математики, обыкновенных дифференциальных уравнений, специальных математических функций и высокопроизводительной (разреженной) линейной алгебры
  * [kent-tokyo/chematic](https://github.com/kent-tokyo/chematic) [[chematic](https://crates.io/crates/chematic)] - Набор инструментов хемоинформатики: разбор SMILES/SMARTS, молекулярные дескрипторы, отпечатки, поиск подструктур, 2D-визуализация и генерация 3D-конформеров. Также доступен для Python и WebAssembly [![CI](https://github.com/kent-tokyo/chematic/actions/workflows/ci-status.yml/badge.svg?branch=main)](https://github.com/kent-tokyo/chematic/actions/workflows/ci.yml)
  * [Nonanti/mathcore](https://github.com/Nonanti/mathcore) - Библиотека символьной математики с возможностями CAS. Поддерживает дифференцирование, интегрирование, решение уравнений и арифметику произвольной точности [![crates.io](https://img.shields.io/crates/v/mathcore.svg)](https://crates.io/crates/mathcore)
  * [Ryan-D-Gast/differential-equations](https://github.com/Ryan-D-Gast/differential-equations) - Высокопроизводительная библиотека для численного решения дифференциальных уравнений
* Statrs
  * [statrs-dev/statrs](https://github.com/statrs-dev/statrs) - Надёжная библиотека статистических вычислений

### Конкурентность

* [crossbeam-rs/crossbeam](https://github.com/crossbeam-rs/crossbeam) - Поддержка параллелизма и конкурентности низкого уровня
* [NikitaSmithTheOne/rate-limiters-rs](https://github.com/NikitaSmithTheOne/rate-limiters-rs) [[rate-limiters](https://crates.io/crates/rate_limiters)] - Библиотека Rust для ограничения частоты запросов (Leaky Bucket, Token Bucket, Fixed/Sliding Window)
* [orium/archery](https://github.com/orium/archery) [[archery](https://crates.io/crates/archery)] - Библиотека для абстрагирования от типов указателей `Rc`/`Arc`. [![build badge](https://github.com/orium/archery/workflows/CI/badge.svg)](https://github.com/orium/archery/actions?query=workflow%3ACI)
* [orx-parallel](https://crates.io/crates/orx-parallel) - Высокопроизводительная, настраиваемая и выразительная библиотека параллельных вычислений.
* [Rayon](https://github.com/rayon-rs/rayon) - Библиотека параллелизма на данных
* [rust-actor-framework/rust-actor-framework](https://github.com/rust-actor-framework/rust-actor-framework) [[rust-actor-framework](https://crates.io/crates/rust-actor-framework)] - Статически типизированный актор-фреймворк, вдохновлённый C++ CAF, с протоколами на этапе компиляции, смешанной синхронной/асинхронной диспетчеризацией, распределённой передачей сообщений по TLS и почтовыми ящиками с низкой задержкой [![CI](https://github.com/rust-actor-framework/rust-actor-framework/actions/workflows/ci-test-matrix.yml/badge.svg?branch=main)](https://github.com/rust-actor-framework/rust-actor-framework/actions/workflows/ci-test-matrix.yml)
* [rustcc/coroutine-rs](https://github.com/rustcc/coroutine-rs) - Библиотека корутин
* [zonyitoo/coio-rs](https://github.com/zonyitoo/coio-rs) - Корутины и ввод-вывод

### Конфигурация

* [andoriyu/uclicious](https://github.com/andoriyu/uclicious) [[uclicious](https://crates.io/crates/uclicious)] - Богатая возможностями библиотека конфигурации на основе [libUCL](https://github.com/vstakhov/libucl). [![CircleCI](https://circleci.com/gh/vstakhov/libucl.svg?style=svg)](https://app.circleci.com/pipelines/github/vstakhov/libucl)
* [Kixunil/configure_me](https://github.com/Kixunil/configure_me) [[configure_me](https://crates.io/crates/configure_me)] - библиотека для удобной обработки конфигурации приложений
* [leptonyu/cfg-rs](https://github.com/leptonyu/cfg-rs) [[cfg-rs](https://crates.io/crates/cfg-rs)] - Библиотека конфигурации для приложений на Rust.
* [rust-cli/config-rs](https://github.com/rust-cli/config-rs) [[config](https://crates.io/crates/config)] - Слоённая система конфигурации (с хорошей поддержкой 12-факторных приложений).
* [SergioBenitez/Figment](https://github.com/SergioBenitez/Figment) [[figment](https://crates.io/crates/figment)] - Библиотека конфигурации без подвохов — и это почти нереально.
* [softprops/envy](https://github.com/softprops/envy) - десериализация переменных окружения в типобезопасные структуры [![Main](https://github.com/softprops/envy/actions/workflows/main.yml/badge.svg)](https://github.com/softprops/envy/actions/workflows/main.yml)

### Криптография

[[crypto](https://crates.io/keywords/crypto), [cryptography](https://crates.io/keywords/cryptography)]

* [arkworks-rs/circom-compat](https://github.com/arkworks-rs/circom-compat) - Биндинги Arkworks к R1CS от Circom для генерации доказательств и свидетелей Groth16.
* [briansmith/ring](https://github.com/briansmith/ring) - Безопасная, быстрая и компактная криптография на Rust и примитивах криптографии BoringSSL.
* [briansmith/webpki](https://github.com/briansmith/webpki) - Проверка сертификатов X.509 в Web PKI TLS.
* [conradkleinespel/rooster](https://github.com/conradkleinespel/rooster) [[rooster](https://crates.io/crates/rooster)] - Простой менеджер паролей для использования в терминале
* [cossacklabs/themis](https://github.com/cossacklabs/themis) [[themis](https://crates.io/crates/themis)] - Криптографическая библиотека высокого уровня для решения типовых задач защиты данных, лучше всего подходящая для кроссплатформенных приложений. [![build badge](https://circleci.com/gh/cossacklabs/themis/tree/master.svg?style=shield)](https://app.circleci.com/pipelines/github/cossacklabs/themis)
* [DaGenix/rust-crypto](https://github.com/DaGenix/rust-crypto) - Криптографические алгоритмы
* [dalek-cryptography/curve25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek) - Операции с Curve25519
* [debris/tiny-keccak](https://github.com/debris/tiny-keccak) - Семейство Keccak (SHA3)
* [dsse](https://github.com/probityai/agent-evidence-vectors/tree/main/crates/dsse) [[dsse](https://crates.io/crates/dsse)] - Конверты DSSE (Dead Simple Signing Envelope) с преаутентификационным кодированием PAE: создание, подпись и пороговая проверка — так, как это используется в аттестациях in-toto и Sigstore.
* [dusk-network/bls12-381](https://github.com/dusk-network/bls12_381) - Нативная для Rust реализация BLS12-381 с улучшениями для производительности zk: оптимизированное скалярное умножение, собственные хеш-функции и поддержка serde — идеально для протоколов с упором на конфиденциальность и приложений с нулевым разглашением. ![Build Status](https://github.com/dusk-network/bls12_381/workflows/Continuous%20integration/badge.svg) [[dusk-bls12_381](https://crates.io/crates/dusk-bls12_381)]
* [dusk-network/plonk](https://github.com/dusk-network/plonk/) - Высокопроизводительная нативная для Rust реализация PLONK zk-SNARK поверх BLS12-381, оптимизированная с помощью собственных вентилей и полиномиального обязательства KZG10 для эффективных доказательств с нулевым разглашением. ![Build Status](https://github.com/dusk-network/plonk/workflows/Continuous%20integration/badge.svg) [[PLONK](https://crates.io/crates/dusk-plonk)]
* [dusk-network/poseidon252](https://github.com/dusk-network/Poseidon252) - Нативная для Rust хеш-функция Poseidon поверх BLS12-381; Poseidon252 создана для эффективности zk-SNARK и идеально подходит для протоколов с упором на конфиденциальность и приложений с нулевым разглашением. ![Build Status](https://github.com/dusk-network/Poseidon252/workflows/Continuous%20integration/badge.svg) [[Poseidon](https://crates.io/crates/dusk-poseidon)]
* [exonum/exonum](https://github.com/exonum/exonum) [[exonum](https://crates.io/crates/exonum)] - Расширяемый фреймворк для проектов блокчейна
* [iddm/randomorg](https://github.com/iddm/randomorg) - Библиотека-клиент для random.org. [![Crates badge](https://img.shields.io/crates/v/randomorg.svg)](https://crates.io/crates/randomorg)
* [klutzy/suruga](https://github.com/klutzy/suruga) - Реализация [TLS 1.2](https://datatracker.ietf.org/doc/html/rfc5246)
* [kn0sys/ecc-rs](https://github.com/kn0sys/ecc-rs) - Интуитивная библиотека для обучающих материалов по эллиптической криптографии [![Crates.io Version](https://img.shields.io/crates/v/kn0syseccrs)](https://crates.io/crates/kn0syseccrs)
* [kornelski/rust-security-framework](https://github.com/kornelski/rust-security-framework) - Биндинги для Security Framework (нативный для OSX)
* [libOctavo/octavo](https://github.com/libOctavo/octavo) - Модульная библиотека хеширования и криптографии
* [meta/opaque-ke](https://github.com/meta/opaque-ke) - Реализация недавнего обмена ключами с аутентификацией паролем [OPAQUE](https://datatracker.ietf.org/doc/draft-krawczyk-cfrg-opaque/). [![build badge](https://github.com/meta/opaque-ke/workflows/Rust%20CI/badge.svg?branch=master)](https://github.com/meta/opaque-ke)
* [orion-rs/orion](https://github.com/orion-rs/orion) - Эта библиотека стремится предоставить простую и удобную криптографию. «Удобная» означает наличие API высокого уровня, которые легко использовать и трудно использовать неправильно. [![Tests](https://github.com/orion-rs/orion/actions/workflows/test.yml/badge.svg?branch=master)](https://github.com/orion-rs/orion/actions/workflows/test.yml)
* [po0uyan/memsafe](https://github.com/po0uyan/memsafe) [[memsafe](https://crates.io/crates/memsafe)] - Заблокированная, запечатанная память с обнулением при удалении для хранения секретов. [![CI](https://github.com/po0uyan/memsafe/actions/workflows/CI-CD.yml/badge.svg?branch=main)](https://github.com/po0uyan/memsafe/actions/workflows/CI-CD.yml)
* [racum/rust-djangohashers](https://github.com/racum/rust-djangohashers) [[djangohashers](https://crates.io/crates/djangohashers)] - Порт примитивов работы с паролями, используемых в проекте Django. Не требует Django: лишь хеширует и проверяет пароли в его стиле.
* [rust-native-tls/rust-native-tls](https://github.com/rust-native-tls/rust-native-tls) - Биндинги для нативных библиотек TLS
* [rust-openssl](https://github.com/rust-openssl/rust-openssl) - биндинги [OpenSSL](https://www.openssl.org/)
* [rust-random/rand](https://github.com/rust-random/rand) [[rand](https://crates.io/crates/rand)] - Всеобъемлющая библиотека генерации случайных чисел с поддержкой надёжных и компактных PRNG, выборки случайных значений, распределений и случайных процессов. [![Test Status](https://github.com/rust-random/rand/actions/workflows/test.yml/badge.svg?event=push)](https://github.com/rust-random/rand/actions)
* [RustCrypto/hashes](https://github.com/RustCrypto/hashes) - Коллекция криптографических хеш-функций
* [rustls/rustls](https://github.com/rustls/rustls) - Реализация TLS
* [schnorrkel](https://github.com/paritytech/schnorrkel) - VRF и подписи Шнорра на группе Ristretto
* [sorairolake/abcrypt](https://github.com/sorairolake/abcrypt) [[abcrypt](https://crates.io/crates/abcrypt)] - Простая, современная и безопасная библиотека шифрования файлов. [![CI](https://github.com/sorairolake/abcrypt/workflows/CI/badge.svg?branch=develop)](https://github.com/sorairolake/abcrypt/actions?query=workflow%3ACI)
* [sorairolake/scryptenc-rs](https://github.com/sorairolake/scryptenc-rs) [[scryptenc](https://crates.io/crates/scryptenc)] - Реализация формата шифрования данных scrypt. [![CI](https://github.com/sorairolake/scryptenc-rs/workflows/CI/badge.svg?branch=develop)](https://github.com/sorairolake/scryptenc-rs/actions?query=workflow%3ACI)
* [suradet-ps/encryptman](https://github.com/suradet-ps/encryptman) [[encryptman](https://crates.io/crates/encryptman)] - Шифрование AES-256-GCM для настроек приложения с выводом ключа HKDF [![CI](https://github.com/suradet-ps/encryptman/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/suradet-ps/encryptman/actions/workflows/ci.yml)
* [suradet-ps/encryptman-keyring](https://github.com/suradet-ps/encryptman-keyring) [[encryptman-keyring](https://crates.io/crates/encryptman-keyring)] - Хранилище мастер-ключа на основе связки ключей ОС для encryptman [![CI](https://github.com/suradet-ps/encryptman-keyring/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/suradet-ps/encryptman-keyring/actions/workflows/ci.yml)
* [verifyfetch](https://github.com/hamzaydia/verifyfetch) - Потоковая проверка целостности файлов с помощью хеширования SHA-256 на Rust/WASM с постоянным расходом памяти. Возобновляемые загрузки больших файлов в браузере.

### Обработка данных

* [amv-dev/yata](https://github.com/amv-dev/yata) - Библиотека технического анализа с высокой производительностью [![Build Status](https://img.shields.io/github/workflow/status/amv-dev/yata/Rust?branch=master)](https://github.com/amv-dev/yata/actions?query=workflow%3ARust)
* [AndreaBozzo/dataprof](https://github.com/AndreaBozzo/dataprof) [[dataprof](https://crates.io/crates/dataprof)] - Профилирование данных и контроль качества для CSV, JSON, Parquet и Arrow, с привязками к Python [![CI](https://github.com/AndreaBozzo/dataprof/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/AndreaBozzo/dataprof/actions/workflows/ci.yml)
* [bluss/ndarray](https://github.com/rust-ndarray/ndarray) - N-мерный массив с представлениями массивов, многомерной нарезкой и эффективными операциями
* [contrastdata/flow](https://github.com/contrastdata/flow) - Репликация Postgres в Apache Iceberg в реальном времени одним бинарником на Rust. Задержка меньше секунды, без Kafka. [![CI](https://github.com/contrastdata/flow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/contrastdata/flow/actions)
* [contrastdata/lakeserve](https://github.com/contrastdata/lakeserve) - Сверхбыстрый SQL-движок в реальном времени для открытых таблиц (Apache Iceberg). Быстрее ClickHouse, DuckDB и Snowflake. [![CI](https://github.com/contrastdata/lakeserve/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/contrastdata/lakeserve/actions)
* [DataBora/elusion](https://github.com/DataBora/elusion) [[elusion](https://crates.io/crates/elusion)] - Сквозная библиотека DataFrame для инженерии данных, построенная на DataFusion, с коннекторами к Microsoft Fabric, Azure, SharePoint, FTP, Postgres, MySQL и REST API
* [datafusion](https://github.com/apache/datafusion) - DataFusion — очень быстрый расширяемый движок запросов для построения качественных систем, ориентированных на данные, на Rust с использованием формата данных в памяти Apache Arrow.
* [faucet-hq/faucet-stream](https://github.com/faucet-hq/faucet-stream) [[faucet-core](https://crates.io/crates/faucet-core)] - ETL, управляющий данными в процессе их передачи: платформа перемещения данных, управляемая конфигурацией, с подключаемыми коннекторами источников и приёмников, CDC, маскированием в полёте и проверками качества; запускается из YAML одним бинарником или встраивается как библиотека [![CI](https://github.com/faucet-hq/faucet-stream/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/faucet-hq/faucet-stream/actions/workflows/ci.yml)
* [GoPlasmatic/datalogic-rs](https://github.com/GoPlasmatic/datalogic-rs) [[datalogic-rs](https://crates.io/crates/datalogic-rs)] - Высокопроизводительный типобезопасный движок вычисления JSONLogic для бизнес-правил и динамической фильтрации, с официальными привязками для Node, WASM, Python, Go, Java, .NET и PHP [![CI](https://github.com/GoPlasmatic/datalogic-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/GoPlasmatic/datalogic-rs/actions/workflows/ci.yml)
* [ironcalc/IronCalc](https://github.com/ironcalc/IronCalc) [[ironcalc](https://crates.io/crates/ironcalc)] - Новый современный табличный движок, находящийся в разработке.
* [kent-tokyo/elixcee](https://github.com/kent-tokyo/elixcee) [[elixcee](https://crates.io/crates/elixcee)] - Автоматизация книг Excel без интерфейса: редактирование файлов .xlsx/.xlsm, пересчёт формул и запуск VBA-макросов без Microsoft Excel, с CLI и привязками к Python [![CI](https://github.com/kent-tokyo/elixcee/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/kent-tokyo/elixcee/actions/workflows/ci.yml)
* [kernelmachine/utah](https://github.com/kernelmachine/utah) - Структура и операции над DataFrame
* [lakehq/sail](https://github.com/lakehq/sail) - Sail — это замена Apache Spark, написанная на Rust, объединяющая пакетную обработку, потоковую обработку и вычислённоёмкие AI-нагрузки.
* [logisky/LogiSheets](https://github.com/logisky/LogiSheets) [[logisheets-rs](https://crates.io/crates/logisheets-rs)] - Новый современный табличный движок, на котором работают реальные продукты.
* [marcomq/mq-bridge](https://github.com/marcomq/mq-bridge) [[mq-bridge](https://crates.io/crates/mq-bridge)] - Асинхронная библиотека ETL и обмена сообщениями: маршруты задаются конфигурацией и переносят данные между брокерами (Kafka, NATS, AMQP, MQTT), базами данных, включая CDC для Postgres/MongoDB, Parquet на S3/GCS/Azure, файлы и HTTP/gRPC, со встроенными механизмами повторов, DLQ и дедупликации [![CI](https://github.com/marcomq/mq-bridge/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/marcomq/mq-bridge/actions/workflows/ci.yml)
* [openooxml/betteroffice](https://github.com/openooxml/betteroffice) - Нативные движки OOXML для DOCX, XLSX и PPTX: редактирование, вёрстка, рендеринг, совместная работа на основе CRDT и агентное редактирование; компилируется в WebAssembly.
* [pathwaycom/pathway](https://github.com/pathwaycom/pathway) - Высокопроизводительный фреймворк ETL с открытым исходным кодом для Python с рантаймом на Rust, поддерживающий более 300 источников данных.
* [pola-rs/polars](https://github.com/pola-rs/polars) - Быстрая полнофункциональная библиотека DataFrame [![Lint Rust](https://github.com/pola-rs/polars/actions/workflows/lint-rust.yml/badge.svg)](https://github.com/pola-rs/polars/actions)
* [PSU3D0/formualizer](https://github.com/PSU3D0/formualizer) [[formualizer](https://crates.io/crates/formualizer)] - Встраиваемый табличный движок, который разбирает, вычисляет и изменяет книги Excel: более 400 функций, хранение на основе Arrow, инкрементальный пересчёт, привязки к Python и WASM [![CI](https://github.com/PSU3D0/formualizer/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/PSU3D0/formualizer/actions/workflows/ci.yml)
* [sshaplygin/ytsaurus-rs](https://github.com/sshaplygin/ytsaurus-rs) [[ytsaurus-yson](https://crates.io/crates/ytsaurus-yson)] - Клиенты Rust для YTsaurus: HTTP API v4 и RPC-прокси (динамические таблицы через один интерфейс), кодеки YSON и Skiff, а также рантайм для воркеров MapReduce [![CI](https://github.com/sshaplygin/ytsaurus-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sshaplygin/ytsaurus-rs/actions/workflows/ci.yml)
* [weld-project/weld](https://github.com/weld-project/weld) - Высокопроизводительный рантайм для приложений аналитики данных

### Потоковая обработка данных

* [arkflow-rs/arkflow](https://github.com/arkflow-rs/arkflow) - Высокопроизводительный движок потоковой обработки данных на Rust [![CI](https://github.com/arkflow-rs/arkflow/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/arkflow-rs/arkflow/actions)
* [ArroyoSystems/arroyo](https://github.com/ArroyoSystems/arroyo) - Высокопроизводительная аналитика в реальном времени на Rust и SQL [![CI](https://github.com/ArroyoSystems/arroyo/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/ArroyoSystems/arroyo/actions)
* [beava-dev/beava](https://github.com/beava-dev/beava) - Сервер признаков в одном бинарнике. Отправляйте события по HTTP или TCP, запрашивайте свежие счётчики и агрегаты по сущностям прямо в запросе, без брокера между ними. Для выявления мошенничества, рекомендаций, ограничителей LLM и продуктовой аналитики [![CI](https://github.com/beava-dev/beava/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/beava-dev/beava/actions)
* [fluvio](https://github.com/fluvio-community/fluvio) - Программируемая платформа потоковой передачи данных [![CI](https://github.com/fluvio-community/fluvio/actions/workflows/ci.yml/badge.svg)](https://github.com/fluvio-community/fluvio/actions)
* [iggy](https://github.com/apache/iggy) [[iggy](https://crates.io/crates/iggy)] - Платформа потоковой передачи сообщений с постоянным хранением, поддерживающая транспортные протоколы QUIC, TCP и HTTP [![CI](https://github.com/apache/iggy/actions/workflows/test.yml/badge.svg)](https://github.com/apache/iggy/actions/workflows/test.yml)
* [wingfoil](https://github.com/wingfoil-io/wingfoil) - Фреймворк потоковой обработки, основанный на графах [![CI](https://github.com/wingfoil-io/wingfoil/actions/workflows/rust.yml/badge.svg)](https://github.com/wingfoil-io/wingfoil/actions/workflows/rust.yml)

### Структуры данных

* [alrevuelta/rs-merkle-tree](https://github.com/alrevuelta/rs-merkle-tree) - Реализация дерева Меркла на Rust с настраиваемыми хранилищами и функциями хеширования. Только фиксированная глубина и инкрементальный режим. Оптимизирована для быстрой генерации доказательств.
* [ashvardanian/NumKong](https://github.com/ashvardanian/NumKong) - Функции расстояний и схожести векторов с ускорением SIMD для x86 AVX2 и AVX-512, а также Arm NEON [![crates.io](https://img.shields.io/crates/v/simsimd.svg)](https://crates.io/crates/simsimd)
* [becheran/grid](https://github.com/becheran/grid) [[grid](https://crates.io/crates/grid)] - Двумерная структура данных, простая в использовании и быстрая. [![build status](https://github.com/becheran/grid/actions/workflows/rust.yml/badge.svg)](https://github.com/becheran/grid/actions)
* [billyevans/tst](https://github.com/billyevans/tst) [[tst](https://crates.io/crates/tst)] - Коллекция в виде троичного дерева поиска
* [contain-rs](https://github.com/contain-rs) - Расширение std::collections из Rust
* [danielpclark/array_tool](https://github.com/danielpclark/array_tool) - Вспомогательные функции для массивов. Наиболее распространённые методы, применяемые к массивам, теперь доступны для векторов. Полиморфные реализации, покрывающие большинство задач.
* [enum-map](https://codeberg.org/sugar700/enum-map) [[enum-map](https://crates.io/crates/enum-map)] - Оптимизированная реализация отображения для перечислений с хранением значений в массиве.
* [fizyk20/generic-array](https://github.com/fizyk20/generic-array) - Хак, позволяющий создавать массивы, размер которых задаётся typenums
* [garro95/priority-queue](https://github.com/garro95/priority-queue)[[priority-queue](https://crates.io/crates/priority-queue)] - Очередь с приоритетом, поддерживающая изменение приоритетов.
* [greyblake/nutype](https://github.com/greyblake/nutype) [[nutype](https://crates.io/crates/nutype)] - Определение newtype-структур с ограничениями валидации. [![build status](https://github.com/greyblake/nutype/actions/workflows/ci.yml/badge.svg)](https://github.com/greyblake/nutype/actions)
* [jeromefroe/lru-rs](https://github.com/jeromefroe/lru-rs) [[lru](https://crates.io/crates/lru)] - Реализация LRU-кэша с операциями `put`, `get`, `get_mut` и `pop` за O(1). [![crates.io](https://img.shields.io/crates/v/lru.svg)](https://crates.io/crates/lru)
* [mikwielgus/undoredo](https://github.com/mikwielgus/undoredo) [[undoredo](https://crates.io/crates/undoredo)] - Реализация паттерна Undo/Redo для произвольных структур данных. Поддерживает undo-redo на основе дельты (разреженных диффов), снимков и команд, а также derive-макросы для пользовательских типов. Совместима с no_std и serde. [![Crates.io](https://img.shields.io/crates/v/undoredo.svg)](https://crates.io/crates/undoredo)
* [mrhooray/kdtree-rs](https://github.com/mrhooray/kdtree-rs) - K-мерное дерево для быстрого геопространственного индексирования и поиска ближайших соседей
* [orium/rpds](https://github.com/orium/rpds) [[rpds](https://crates.io/crates/rpds)] - Персистентные структуры данных. [![build badge](https://github.com/orium/rpds/workflows/CI/badge.svg)](https://github.com/orium/rpds/actions?query=workflow%3ACI)
* [RoaringBitmap/roaring-rs](https://github.com/RoaringBitmap/roaring-rs) - Roaring Bitmaps
* [rust-itertools/itertools](https://github.com/rust-itertools/itertools) - Дополнительные адаптеры итераторов, функции и макросы
* [sorairolake/bit-int](https://github.com/sorairolake/bit-int) [[bit-int](https://crates.io/crates/bit-int)] - Библиотека целых чисел произвольной фиксированной разрядности [![CI](https://github.com/sorairolake/bit-int/actions/workflows/CI.yaml/badge.svg?branch=develop)](https://github.com/sorairolake/bit-int/actions/workflows/CI.yaml)
* [tnballo/scapegoat](https://github.com/tnballo/scapegoat) [[scapegoat](https://crates.io/crates/scapegoat)] - Безопасная альтернатива `BTreeSet` и `BTreeMap` с обработкой ошибок, работающая только на стеке. [![GitHub Actions](https://github.com/tnballo/scapegoat/workflows/test/badge.svg?branch=master)](https://github.com/tnballo/scapegoat/actions)
* [yamafaktory/hypergraph](https://github.com/yamafaktory/hypergraph) [[hypergraph](https://crates.io/crates/hypergraph)] - Hypergraph — библиотека структур данных для построения ориентированных гиперграфов. [![ci](https://github.com/yamafaktory/hypergraph/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yamafaktory/hypergraph/actions/workflows/ci.yml)

### Визуализация данных

* [blitzarx1/egui_graphs](https://github.com/blitzarx1/egui_graphs) [[egui_graphs](https://crates.io/crates/egui_graphs)] - Интерактивный виджет визуализации графов на основе egui и petgraph. [![Crates.io](https://img.shields.io/crates/v/egui_graphs)](https://crates.io/crates/egui_graphs) [![docs.rs](https://img.shields.io/docsrs/egui_graphs)](https://docs.rs/egui_graphs)
* [dataviz-rs/dataviz](https://github.com/dataviz-rs/dataviz) [[dataviz](https://crates.io/crates/dataviz)] - Быстрая библиотека построения графиков с более чем 120 типами диаграмм (статистика, финансы, геномика, карты, 3D), интерактивными окнами, выводом в PNG/SVG/PDF/HTML и привязками к Python, JavaScript и C/C++. [![CI](https://github.com/dataviz-rs/dataviz/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/dataviz-rs/dataviz/actions/workflows/rust.yml)
* [djduque/pgfplots](https://github.com/djduque/pgfplots) [[pgfplots](https://crates.io/crates/pgfplots)] - Библиотека для создания иллюстраций высокого, пригодного для публикаций качества. [![build](https://github.com/DJDuque/pgfplots/actions/workflows/rust.yml/badge.svg)](https://github.com/DJDuque/pgfplots/actions/workflows/rust.yml)
* [mazznoer/colorgrad-rs](https://github.com/mazznoer/colorgrad-rs) [[colorgrad](https://crates.io/crates/colorgrad)] - Библиотека цветовых шкал для визуализации данных, графиков, игр, карт, генеративного искусства и других задач.
* [milliams/plotlib](https://github.com/milliams/plotlib) - Библиотека построения графиков для Rust
* [plotly](https://github.com/plotly/plotly.rs) - Plotly для Rust
* [plotpy](https://crates.io/crates/plotpy) - Библиотека построения графиков на Rust с использованием Python (Matplotlib)
* [plotters](https://github.com/plotters-rs/plotters) - [![build badge](https://github.com/plotters-rs/plotters/workflows/CI/badge.svg)](https://github.com/plotters-rs/plotters/actions)
* [rerun](https://github.com/rerun-io/rerun) - [[rerun](https://crates.io/crates/rerun)] - SDK для логирования данных компьютерного зрения и робототехники (тензоры, облака точек и т. п.) с визуализатором для исследования этих данных во времени.
* [saresend/gust](https://github.com/saresend/Gust) - Небольшой инструмент построения графиков и визуализации, частичная реализация vega
* [shergin/malevich](https://github.com/shergin/malevich) [[malevich](https://crates.io/crates/malevich)] - Терминальное построение графиков: линии, точки, столбцы, гистограммы, тепловые карты, box plot, violin и многое другое с автоматически настраиваемыми осями
* [wangjiawen2013/charton](https://github.com/wangjiawen2013/charton) - Библиотека слойной грамматики графики на Rust. [![Documentation](https://img.shields.io/docsrs/charton/latest)](https://docs.rs/charton) [![Build Status](https://github.com/wangjiawen2013/charton/actions/workflows/ci.yml/badge.svg)](https://github.com/wangjiawen2013/charton/actions)

### Базы данных

[[database](https://crates.io/keywords/database)]

* NoSQL [[nosql](https://crates.io/keywords/nosql)]

  * [ArangoDB](https://arangodb.com)
    * [Aragog](https://gitlab.com/qonfucius/aragog) [[aragog](https://crates.io/crates/aragog)] - Лёгкий объектно-документный, реляционный и графовый маппер для ArangoDB [![pipeline status](https://gitlab.com/qonfucius/aragog/badges/master/pipeline.svg)](https://gitlab.com/qonfucius/aragog/-/commits/master)
    * [Arangors](https://github.com/fMeow/arangors) [[arangors](https://crates.io/crates/arangors)] - Драйвер для ArangoDB
  * [Cassandra](https://cassandra.apache.org/_/index.html) [[cassandra](https://crates.io/keywords/cassandra), [cql](https://crates.io/keywords/cql)]
    * [cassandra-rs](https://github.com/cassandra-rs/cassandra-rs) - Привязки к DataStax C/C++
    * [krojew/cdrs-tokio](https://github.com/krojew/cdrs-tokio) - Высокоуровневый асинхронный клиент Cassandra, написанный на 100% Rust. [![build badge](https://github.com/krojew/cdrs-tokio/actions/workflows/rust.yml/badge.svg)](https://github.com/krojew/cdrs-tokio/actions)
      * [[cassandra-protocol](https://crates.io/crates/cassandra-protocol)] - Реализация протокола Cassandra.
      * [[cdrs-tokio](https://crates.io/crates/cdrs-tokio)] - Готовый к продакшену асинхронный драйвер Apache Cassandra
  * CouchDB [[couchdb](https://crates.io/keywords/couchdb)]
    * [chill-rs/chill](https://github.com/chill-rs/chill) [[couchdb](https://crates.io/crates/chill)] - Клиент для REST API CouchDB
  * [DynamoDB](https://aws.amazon.com/dynamodb/) [[dynamodb](https://crates.io/keywords/dynamodb)]
    * [softprops/dynomite](https://github.com/softprops/dynomite) - Библиотека для типобезопасного и удобного взаимодействия с `rusoto_dynamodb` [![build badge](https://github.com/softprops/dynomite/workflows/Main/badge.svg?branch=master)](https://github.com/softprops/dynomite/actions)
  * Elasticsearch [[elasticsearch](https://crates.io/keywords/elasticsearch)]
    * [benashford/rs-es](https://github.com/benashford/rs-es) [[rs-es](https://crates.io/crates/rs-es)] - Клиент для [Elastic](https://www.elastic.co/) REST API
    * [elastic-rs/elastic](https://github.com/elastic-rs/elastic) [[elastic](https://crates.io/crates/elastic)] - elastic — эффективный модульный API-клиент для Elasticsearch, написанный на Rust [![build badge](https://ci.appveyor.com/api/projects/status/csa78tcumdpnbur2?svg=true)](https://ci.appveyor.com/project/KodrAus/elastic)
  * etcd
    * [jimmycuadra/rust-etcd](https://github.com/jimmycuadra/rust-etcd) [[etcd](https://crates.io/crates/etcd)] - Библиотека-клиент для etcd от CoreOS.
  * [InfluxDB](https://www.influxdata.com/)
    * [driftluo/InfluxDBClient-rs](https://github.com/driftluo/InfluxDBClient-rs) - Интерфейс синхронизации
  * LevelDB
    * [skade/leveldb](https://github.com/skade/leveldb) - Привязки [LevelDB](https://github.com/google/leveldb)
  * [LMDB](https://www.symas.com/lmdb.php) [[lmdb](https://crates.io/keywords/lmdb)]
    * [meilisearch/heed](https://github.com/meilisearch/heed) [[heed](https://crates.io/crates/heed)] - Полностью типизированные обёртки LMDB с минимальными накладными расходами
    * [vhbit/lmdb-rs](https://github.com/vhbit/lmdb-rs) [[lmdb-rs](https://crates.io/crates/lmdb-rs)] - Привязки Rust для LMDB
  * [Minigraf](https://github.com/project-minigraf/minigraf) [[minigraf](https://crates.io/crates/minigraf)] - Встраиваемая графовая база данных без настройки, в одном файле, с би-темпоральными запросами Datalog
  * MongoDB [[mongodb](https://crates.io/keywords/mongodb)]
    * [mongodb/mongo-rust-driver](https://github.com/mongodb/mongo-rust-driver) [[mongodb](https://crates.io/crates/mongodb)] - Привязки [MongoDB](https://www.mongodb.com/)
  * [MongrelDB](https://www.mongreldb.com)
    * [visorcraft/MongrelDB](https://github.com/visorcraft/MongrelDB) [[mongreldb-core](https://crates.io/crates/mongreldb-core)] - Встраиваемая колоночная СУБД с SQL, векторным поиском, полнотекстовым поиском и поиском, ориентированным на AI [![build badge](https://github.com/visorcraft/MongrelDB/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/visorcraft/MongrelDB/actions/workflows/ci.yml)
  * [PickleDB](https://pythonhosted.org/pickleDB/)
    * [seladb/pickledb-rs](https://github.com/seladb/pickledb-rs) - Лёгкое и простое хранилище ключ-значение, вдохновлённое Python-библиотекой PickleDB.
  * [PoloDB](https://www.polodb.org/)
    * [PoloDB](https://github.com/PoloDB/PoloDB) - Встраиваемая база данных на JSON с API, похожим на MongoDB. ![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/PoloDB/PoloDB/rust.yml)
  * [Redb](https://www.redb.org/)
    * [Redb](https://github.com/cberner/redb) - Встраиваемая база данных ключ-значение. Предоставляет интерфейс, похожий на другие встраиваемые хранилища ключ-значение, такие как rocksdb и lmdb. ![GitHub Workflow Status](https://github.com/cberner/redb/actions/workflows/ci.yml/badge.svg)
  * Redis [[redis](https://crates.io/keywords/redis)]
    * [aembke/fred](https://github.com/aembke/fred.rs) [[fred](https://crates.io/crates/fred)] - Высокоуровневый асинхронный [Redis](https://redis.io/) клиент для Rust на Tokio. [![CircleCI](https://circleci.com/gh/aembke/fred.rs/tree/main.svg?style=svg)]([https://circleci.com/gh/aembke/fred.rs/tree/main](https://app.circleci.com/pipelines/github/aembke/fred.rs?branch=main))
    * [redis-rs](https://github.com/redis-rs/redis-rs) - Библиотека [Redis](https://redis.io/) [![Rust](https://github.com/redis-rs/redis-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/redis-rs/redis-rs/actions/workflows/rust.yml)
  * [RocksDB](https://rocksdb.org/)
    * [rust-rocksdb/rust-rocksdb](https://github.com/rust-rocksdb/rust-rocksdb) - Привязки RocksDB [![RocksDB CI](https://github.com/rust-rocksdb/rust-rocksdb/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/rust-rocksdb/rust-rocksdb/actions/workflows/rust.yml)
  * [SurrealDB](https://surrealdb.com/)
    * [surrealdb/surrealdb](https://github.com/surrealdb/surrealdb) - Встраиваемая документно-графовая база данных SurrealDB
  * [UnQLite](https://github.com/symisc/unqlite)
    * [zitsen/unqlite.rs](https://github.com/zitsen/unqlite.rs) - Привязки UnQLite
  * [ZooKeeper](https://zookeeper.apache.org/)
    * [bonifaido/rust-zookeeper](https://github.com/bonifaido/rust-zookeeper) [[zookeeper](https://crates.io/crates/zookeeper)] - Библиотека-клиент для Apache ZooKeeper.
    * [krojew/rust-zookeeper](https://github.com/krojew/rust-zookeeper) [[zookeeper-async](https://crates.io/crates/zookeeper-async)] - Асинхронный клиент Zookeeper на базе tokio.  ![build status](https://github.com/krojew/rust-zookeeper/actions/workflows/rust.yml/badge.svg)
* OGM [[ogm](https://crates.io/keywords/ogm)]
    * [Aragog](https://gitlab.com/qonfucius/aragog) [[aragog](https://crates.io/crates/aragog)] - Лёгкий объектно-документный, реляционный и графовый маппер для ArangoDB [![pipeline status](https://gitlab.com/qonfucius/aragog/badges/master/pipeline.svg)](https://gitlab.com/qonfucius/aragog/-/commits/master)
* ORM [[orm](https://crates.io/keywords/orm)]
  * [ayarotsky/diesel-guard](https://github.com/ayarotsky/diesel-guard) - Линтер для Diesel и SQLx, выявляющий опасные миграции PostgreSQL (блокировки таблиц, перезаписи, блокирующие операции) и предлагающий безопасные альтернативы [![crate](https://img.shields.io/crates/v/diesel-guard.svg)](https://crates.io/crates/diesel-guard)
  * [diesel-rs/diesel](https://github.com/diesel-rs/diesel) - ORM и построитель запросов
  * [ivanceras/rustorm](https://github.com/ivanceras/rustorm) - ORM
  * [njord](https://github.com/njord-rs/njord) - ⛵ Многофункциональный ORM с богатыми возможностями для Rust [![build status](https://github.com/njord-rs/njord/actions/workflows/core.yml/badge.svg)](https://github.com/njord-rs/njord/actions/workflows/core.yml) ![crates.io](https://img.shields.io/crates/v/njord.svg)
  * [rbatis/rbatis](https://github.com/rbatis/rbatis) - Высокопроизводительный ORM-фреймворк (на основе JSON)
  * [SeaQL/sea-orm](https://github.com/SeaQL/sea-orm) - 🐚 Асинхронный и динамический ORM  [![crate](https://img.shields.io/crates/v/sea-orm.svg)](https://crates.io/crates/sea-orm) [![docs](https://img.shields.io/docsrs/sea-orm/latest)](https://docs.rs/sea-orm) [![build status](https://github.com/SeaQL/sea-orm/actions/workflows/rust.yml/badge.svg)](https://github.com/SeaQL/sea-orm/actions/workflows/rust.yml)
  * [SeaQL/seaography](https://github.com/SeaQL/seaography) - 🧭 Фреймворк GraphQL для SeaORM [![crate](https://img.shields.io/crates/v/seaography.svg)](https://crates.io/crates/seaography) [![docs](https://img.shields.io/docsrs/seaography/latest)](https://docs.rs/seaography) [![build status](https://github.com/SeaQL/seaography/actions/workflows/tests.yaml/badge.svg)](https://github.com/SeaQL/seaography/actions/workflows/tests.yaml)
  * [thegenius/taitan-orm](https://github.com/thegenius/taitan-orm) - Передовой ORM для Rust: асинхронный и с генерацией во время компиляции.
* [sfackler/r2d2](https://github.com/sfackler/r2d2) - Универсальный пул соединений
* SQL [[sql](https://crates.io/keywords/sql)]
  * Универсальные
    * [reylosql/reylo](https://github.com/reylosql/reylo) [[reylo](https://crates.io/crates/reylo)] - Выводит типы Rust из SQL на этапе компиляции и выполняет запросы через sqlx для Postgres, MySQL и SQLite [![build status](https://github.com/reylosql/reylo/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/reylosql/reylo/actions/workflows/test.yml)
    * [SeaQL/sea-query](https://github.com/SeaQL/sea-query) - 🔱 Динамический построитель SQL-запросов для MySQL, Postgres и SQLite [![crate](https://img.shields.io/crates/v/sea-query.svg)](https://crates.io/crates/sea-query) [![docs](https://img.shields.io/docsrs/sea-query/latest)](https://docs.rs/sea-query) [![build status](https://github.com/SeaQL/sea-query/actions/workflows/rust.yml/badge.svg)](https://github.com/SeaQL/sea-query/actions/workflows/rust.yml)
    * [SeaQL/sea-schema](https://github.com/SeaQL/sea-schema) - 🌿 Определение и обнаружение SQL-схем [![crate](https://img.shields.io/crates/v/sea-schema.svg)](https://crates.io/crates/sea-schema) [![docs](https://img.shields.io/docsrs/sea-schema/latest)](https://docs.rs/sea-schema) [![build status](https://github.com/SeaQL/sea-schema/actions/workflows/rust.yml/badge.svg)](https://github.com/SeaQL/sea-schema/actions/workflows/rust.yml)
    * [transact-rs/sqlx](https://github.com/transact-rs/sqlx) - Асинхронный пул соединений PostgreSQL/MySQL/SQLite с развитой поддержкой типов [![build badge](https://img.shields.io/github/workflow/status/launchbadge/sqlx/Rust/master?style=flat-square)](https://github.com/transact-rs/sqlx)
  * Microsoft SQL
    * [tiberius-rs/tiberius](https://github.com/tiberius-rs/tiberius) - [![Cargo tests](https://github.com/tiberius-rs/tiberius/actions/workflows/test.yml/badge.svg?branch=master)](https://github.com/tiberius-rs/tiberius/actions/workflows/test.yml)
  * MySql [[mysql](https://crates.io/keywords/mysql)]
    * [AgilData/mysql-proxy-rs](https://github.com/AgilData/mysql-proxy-rs) - Прокси для MySQL [![CircleCI](https://circleci.com/gh/AgilData/mysql-proxy-rs/tree/master.svg?style=svg)](https://app.circleci.com/pipelines/github/AgilData/mysql-proxy-rs?branch=master)
    * [blackbeam/mysql_async](https://github.com/blackbeam/mysql_async) [[mysql_async](https://crates.io/crates/mysql_async)] - Асинхронный драйвер Mysql на базе Tokio. [![CircleCI](https://circleci.com/gh/blackbeam/mysql_async/tree/master.svg?style=shield)](https://app.circleci.com/pipelines/github/blackbeam/mysql_async?branch=master)
    * [blackbeam/rust-mysql-simple](https://github.com/blackbeam/rust-mysql-simple) [[mysql](https://crates.io/crates/mysql)] - Нативный клиент MySql
  * Oracle
    * [kubo/rust-oracle](https://github.com/kubo/rust-oracle) [[oracle](https://crates.io/crates/oracle)] - Драйвер Oracle [![build badge](https://github.com/kubo/rust-oracle/actions/workflows/run-tests.yml/badge.svg?branch=master)](https://github.com/kubo/rust-oracle/actions/workflows/run-tests.yml)
  * PostgreSql [[postgres](https://crates.io/keywords/postgres), [postgresql](https://crates.io/keywords/postgresql)]
    * [c410-f3r/wtx](https://github.com/c410-f3r/wtx) - Быстрая реализация с минимальным набором внешних зависимостей.
    * [isdaniel/pg-walstream](https://github.com/isdaniel/pg-walstream) - Высокопроизводительная асинхронная библиотека CDC (Change Data Capture) для логической и физической репликации с потоковой передачей в PostgreSQL. [![Crates.io Version](https://img.shields.io/crates/v/pg_walstream)](https://crates.io/crates/pg_walstream)
    * [rust-postgres](https://github.com/rust-postgres/rust-postgres) [[postgres](https://crates.io/crates/postgres)] - Нативный клиент [PostgreSQL](https://www.postgresql.org/)
  * Sqlite [[sqlite](https://crates.io/keywords/sqlite)]
    * [rusqlite](https://github.com/rusqlite/rusqlite) - Привязки [Sqlite3](https://sqlite.org/index.html)
* [VennDB](https://venndb.plabayo.tech/) [[venndb](https://github.com/plabayo/venndb)] - База данных в памяти на Rust с добавлением только в конец (append-only) для строк, запрашиваемых по битовым (флаговым) столбцам.

### Дата и время

[[date](https://crates.io/keywords/date), [time](https://crates.io/keywords/time)]

* [arthurhenrique/rusti-cal](https://github.com/arthurhenrique/rusti-cal) [[rusti-cal](https://crates.io/crates/rusti-cal)] - Клон cal(1), молниеносно быстрый ~ более 9999 лет ~ Написан на Rust.
* [burntSushi/jiff](https://github.com/BurntSushi/jiff) - Библиотека даты и времени для Rust, которая побуждает вас шагнуть в яму успеха. [![Build status](https://github.com/BurntSushi/jiff/workflows/ci/badge.svg)](https://github.com/BurntSushi/jiff/actions)
* [chronotope/chrono](https://github.com/chronotope/chrono) - Библиотека даты и времени
* [JinyangWang27/lunar-lite-rs](https://github.com/JinyangWang27/lunar-lite-rs) [[lunar-lite](https://crates.io/crates/lunar-lite)] - Библиотека китайского лунного календаря: двустороннее преобразование дат, високосные месяцы, годы по стволам-ветвям и четыре столпа [![CI](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml)
* [Mnwa/ms](https://github.com/Mnwa/ms) [[ms-converter](https://crates.io/crates/ms-converter)] - Библиотека для преобразования времени в понятном человеку формате в миллисекунды [![build badge](https://github.com/Mnwa/ms/workflows/build/badge.svg?branch=master)](https://github.com/Mnwa/ms/actions?query=workflow%3Abuild)
* [sorairolake/dos-date-time](https://github.com/sorairolake/dos-date-time) [[dos-date-time](https://crates.io/crates/dos-date-time)] - Библиотека даты и времени MS-DOS [![CI](https://github.com/sorairolake/dos-date-time/actions/workflows/CI.yaml/badge.svg?branch=develop)](https://github.com/sorairolake/dos-date-time/actions/workflows/CI.yaml)
* [sorairolake/nt-time](https://github.com/sorairolake/nt-time) [[nt-time](https://crates.io/crates/nt-time)] - Библиотека файлового времени Windows. [![CI](https://github.com/sorairolake/nt-time/workflows/CI/badge.svg?branch=develop)](https://github.com/sorairolake/nt-time/actions?query=workflow%3ACI)
* [time-rs/time](https://github.com/time-rs/time) - [![build badge](https://github.com/time-rs/time/workflows/Build/badge.svg)](https://github.com/time-rs/time/actions)

### Распределённые системы

* Antimony
  * [antimonyproject/antimony](https://github.com/antimonyproject/antimony) [[antimony](https://crates.io/crates/antimony)] - Платформа потоковой обработки и распределённых вычислений
* Apache Kafka
  * [fede1024/rust-rdkafka](https://github.com/fede1024/rust-rdkafka) [[rdkafka](https://crates.io/crates/rdkafka)] - Привязки [librdkafka](https://github.com/confluentinc/librdkafka)
  * [gklijs/schema_registry_converter](https://github.com/gklijs/schema_registry_converter) [[schema_registry_converter](https://crates.io/crates/schema_registry_converter)] - для интеграции с [confluent schema registry](https://www.confluent.io/product/confluent-platform/data-compatibility/)
  * [kafka-rust/kafka-rust](https://github.com/kafka-rust/kafka-rust) - Клиент Rust для Apache Kafka
* HDFS
  * [hyunsik/hdfs-rs](https://github.com/hyunsik/hdfs-rs) [[hdfs](https://crates.io/crates/hdfs)] - Привязки libhdfs
* Прочее
  * [build-trust/ockam](https://github.com/build-trust/ockam) [[ockam](https://crates.io/crates/ockam)] - Сквозное шифрование, взаимная аутентификация и ABAC для распределённых приложений [![build badge](https://github.com/build-trust/ockam/workflows/Rust/badge.svg)](https://github.com/build-trust/ockam)
  * [zannis/shove](https://github.com/zannis/shove) [[shove](https://crates.io/crates/shove)] - Типобезопасный асинхронный pub/sub с единым API поверх RabbitMQ, Kafka, NATS JetStream, AWS SNS/SQS и Redis Streams, с повторами, маршрутизацией DLQ и автомасштабированием групп потребителей [![CI](https://github.com/zannis/shove/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/zannis/shove/actions/workflows/ci.yml)

### Доменно-ориентированное проектирование

  * [serverlesstechnology/cqrs](https://github.com/serverlesstechnology/cqrs) [[cqrs-es](https://crates.io/crates/cqrs-es)] - Фреймворк для CQRS и event sourcing с [руководством пользователя](https://doc.rust-cqrs.org/)

### eBPF

* [aya/aya-rs](https://github.com/aya-rs/aya) - Создана с упором на удобство разработки и эксплуатацию.
* [libbpf/libbpf-rs](https://github.com/libbpf/libbpf-rs) - Минималистичный eBPF-инструментарий с чёткой позицией.

### Электронная почта

[[email](https://crates.io/keywords/email), [imap](https://crates.io/keywords/imap), [smtp](https://crates.io/keywords/smtp)]

* [duesee/imap-codec](https://github.com/duesee/imap-codec) [[imap-codec](https://crates.io/crates/imap-codec)] - Надёжный и полный кодек для IMAP [![Build & Test](https://github.com/duesee/imap-codec/actions/workflows/build_and_test.yml/badge.svg)](https://github.com/duesee/imap-codec/actions/workflows/build_and_test.yml)
* [endoze/send_with_us](https://github.com/endoze/send_with_us) [[send_with_us](https://crates.io/crates/send_with_us)] - Асинхронный клиент для API транзакционной почты SendWithUs [![CI](https://github.com/endoze/send_with_us/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/endoze/send_with_us/actions/workflows/ci.yml)
* [gsquire/sendgrid-rs](https://github.com/gsquire/sendgrid-rs) - Библиотека для API SendGrid
* [jdrouet/catapulte](https://github.com/jdrouet/catapulte) - Микросервис для отправки писем с использованием шаблонов [MRML](https://github.com/jdrouet/mrml).
* [jdrouet/jolimail](https://github.com/jdrouet/jolimail) - Веб-приложение для создания шаблонов [MRML](https://github.com/jdrouet/mrml).
* [jdrouet/mrml](https://github.com/jdrouet/mrml) - Библиотека для создания красивых шаблонов писем, работающих в любом почтовом клиенте.
* [lettre/lettre](https://github.com/lettre/lettre) - SMTP-библиотека [![CI](https://github.com/lettre/lettre/actions/workflows/test.yml/badge.svg?branch=master)](https://github.com/lettre/lettre/actions/workflows/test.yml)
* [meli/meli](https://github.com/meli/meli) - 🐝 Почтовый клиент для терминала
* [reacherhq/check-if-email-exists](https://github.com/reacherhq/check-if-email-exists) [[check-if-email-exists](https://crates.io/crates/check-if-email-exists)] - Проверка существования адреса электронной почты без отправки писем: валидация SMTP, определение одноразовых адресов и проверка catch-all [![Actions Status](https://github.com/reacherhq/check-if-email-exists/workflows/pr/badge.svg)](https://github.com/reacherhq/check-if-email-exists/actions)
* [rustmailer/bichon](https://github.com/rustmailer/bichon) - Лёгкий высокопроизводительный архиватор писем с полнотекстовым поиском и WebUI.
* [staktrace/mailparse](https://github.com/staktrace/mailparse) [[mailparse](https://crates.io/crates/mailparse)] - Библиотека для разбора реальных файлов писем
* [stalwartlabs/mail-auth](https://github.com/stalwartlabs/mail-auth) [[mail-auth](https://crates.io/crates/mail-auth)] - Библиотека аутентификации сообщений DKIM, ARC, SPF и DMARC [![build badge](https://github.com/stalwartlabs/mail-auth/actions/workflows/rust.yml/badge.svg)](https://github.com/stalwartlabs/mail-auth/actions/workflows/rust.yml)
* [stalwartlabs/mail-parser](https://github.com/stalwartlabs/mail-parser) [[mail-parser](https://crates.io/crates/mail-parser)] - Быстрая и надёжная библиотека разбора почты с полной поддержкой MIME [![build badge](https://github.com/stalwartlabs/mail-parser/actions/workflows/rust.yml/badge.svg)](https://github.com/stalwartlabs/mail-parser/actions/workflows/rust.yml)
* [stalwartlabs/mail-send](https://github.com/stalwartlabs/mail-send) [[mail-send](https://crates.io/crates/mail-send)] - Конструктор писем и библиотека SMTP-клиента с поддержкой DKIM [![build badge](https://github.com/stalwartlabs/mail-send/actions/workflows/rust.yml/badge.svg)](https://github.com/stalwartlabs/mail-send/actions/workflows/rust.yml)
* [Stranger6667/css-inline](https://github.com/Stranger6667/css-inline) [[css-inline](https://crates.io/crates/css-inline)] - Быстрая вставка CSS в HTML-письма [![ci](https://github.com/Stranger6667/css-inline/actions/workflows/build.yml/badge.svg?branch=master)](https://github.com/Stranger6667/css-inline/actions/workflows/build.yml)
* [tweedegolf/mailcrab](https://github.com/tweedegolf/mailcrab) - Тестовый почтовый сервер для разработки.
* [zerobounce/zerobounce-rust-api](https://github.com/zerobounce/zerobounce-rust-api) [[zero-bounce](https://crates.io/crates/zero-bounce)] - Клиент API ZeroBounce для проверки, оценки и поиска адресов электронной почты [![SDK CI](https://github.com/zerobounce/zerobounce-rust-api/actions/workflows/sdk_ci.yml/badge.svg?branch=main)](https://github.com/zerobounce/zerobounce-rust-api/actions/workflows/sdk_ci.yml)

### Кодирование

[[encoding](https://crates.io/keywords/encoding)]

* ASN.1
  * [alex/rust-asn1](https://github.com/alex/rust-asn1) - Сериализатор ASN.1 (DER)
* Штрихкоды
  * [rxing-core/rxing](https://github.com/rxing-core/rxing) [[rxing](https://crates.io/crates/rxing)] - Порт библиотеки штрихкодов zxing на Rust. [![Rust](https://github.com/rxing-core/rxing/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/rxing-core/rxing/actions/workflows/rust.yml)
* Двоичные данные
  * [bincode](https://crates.io/crates/bincode) - Двоичный кодер/декодер
  * [bincode-next](https://crates.io/crates/bincode-next) - Двоичный кодер/декодер, преемник больше не поддерживаемого bincode
  * [jamesmunns/postcard](https://github.com/jamesmunns/postcard) [[postcard](https://crates.io/crates/postcard)] - Postcard — сериализатор и десериализатор для Serde, ориентированный на #![no_std].
  * [m4b/goblin](https://github.com/m4b/goblin) [[goblin](https://crates.io/crates/goblin)] - Кроссплатформенный разбор бинарных данных без копирования и с учётом порядка байтов
* BSON
  * [mongodb/bson-rust](https://github.com/mongodb/bson-rust) - Поддержка кодирования и декодирования BSON
* Обмен байтами
  * [BurntSushi/byteorder](https://github.com/BurntSushi/byteorder) - Поддерживает порядок байтов big-endian, little-endian и системный
* Cap'n Proto
  * [capnproto/capnproto-rust](https://github.com/capnproto/capnproto-rust) - Cap'n Proto — система типов для распределённых систем
* CBOR
  * [serde_cbor](https://crates.io/crates/serde_cbor) - Поддержка CBOR для serde
* Кодирование символов
  * [hsivonen/encoding_rs](https://github.com/hsivonen/encoding_rs) [[encoding_rs](https://crates.io/crates/encoding_rs)] - Реализация стандарта кодирования, ориентированная на Gecko
  * [lifthrasiir/rust-encoding](https://github.com/lifthrasiir/rust-encoding) - Поддержка кодирования символов в Rust. (также известен как rust-encoding) Основан на стандарте кодирования WHATWG и предоставляет расширенный интерфейс для обнаружения и восстановления после ошибок.
* CRC
  * [mrhooray/crc-rs](https://github.com/mrhooray/crc-rs) - Реализация CRC(16, 32, 64) на Rust с поддержкой различных стандартов
* CSV
  * [BurntSushi/rust-csv](https://github.com/BurntSushi/rust-csv) - Быстрый и гибкий инструмент чтения и записи CSV с поддержкой Serde
* Data Matrix
  * [jannschu/datamatrix-rs](https://github.com/jannschu/datamatrix-rs) [[datamatrix](https://crates.io/crates/datamatrix)] - Декодирование и кодирование Data Matrix (ECC 200) с оптимизирующим кодировщиком [![CI](https://github.com/jannschu/datamatrix-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/jannschu/datamatrix-rs/actions/workflows/ci.yml)
* EDN
  * [edn-rs](https://github.com/naomijub/edn-rs) [[edn-rs](https://crates.io/crates/edn-rs)] - crate для разбора формата EDN и преобразования его в типы Rust.
* [FlatBuffers](https://flatbuffers.dev/)
  * [frol/flatc-rust](https://github.com/frol/flatc-rust) - Интеграция компилятора FlatBuffers (flatc) в скрипты сборки Cargo
* HAR
  * [mandrean/har-rs](https://github.com/mandrean/har-rs) [[har](https://crates.io/crates/har)] - Библиотека сериализации и десериализации формата HTTP Archive (HAR)
* HTML
  * [servo/html5ever](https://github.com/servo/html5ever) - Высокопроизводительный HTML5-парсер уровня браузера
* JSON
  * [cloudwego/sonic-rs](https://github.com/cloudwego/sonic-rs) [[sonic-rs](https://crates.io/crates/sonic-rs)] - Быстрая JSON-библиотека для Rust на основе SIMD.
  * [importcjj/rust-ajson](https://github.com/importcjj/rust-ajson) [[ajson](https://crates.io/crates/ajson)] - Быстрое получение значений JSON
  * [jcs-admit](https://github.com/probityai/agent-evidence-vectors/tree/main/crates/jcs-admit) [[jcs-admit](https://crates.io/crates/jcs-admit)] - Отклоняет JSON с неоднозначной канонизацией (дублирующиеся поля, небезопасные целые числа, избыточная вложенность) до канонизации по RFC 8785, если эти байты будут подписываться или хешироваться.
  * [rustadopt/jzon-rs](https://github.com/rustadopt/jzon-rs/) [[jzon](https://crates.io/crates/jzon)] - Реализация JSON
  * [serde-rs/json](https://github.com/serde-rs/json) [[serde\_json](https://crates.io/crates/serde_json)] - Поддержка JSON для фреймворка [Serde](https://github.com/serde-rs/serde)
  * [simd-lite/simd-json](https://github.com/simd-lite/simd-json) [[simd-json](https://crates.io/crates/simd-json)] - Высокопроизводительный JSON-парсер на основе порта simdjson
  * [vcschapp/bufjson](https://github.com/vcschapp/bufjson) [[bufjson](https://crates.io/crates/bufjson)] - Потоковый JSON-парсер и лексер без копирования и аллокаций, необязательная потоковая оценка JSON Pointer
* MsgPack
  * [3Hren/msgpack-rust](https://github.com/3Hren/msgpack-rust) - Низко- и высокоуровневая реализация MessagePack
* NetCDF
  * [georust/netcdf](https://github.com/georust/netcdf) [[netcdf](https://crates.io/crates/netcdf)] - Среднеуровневые привязки netCDF, позволяющие легко читать и записывать массивоподобные структуры в файл.
* PEM
  * [jcreekmore/pem-rs](https://github.com/jcreekmore/pem-rs) [[pem](https://crates.io/crates/pem)] - Разбор и кодирование данных в формате PEM
* ProtocolBuffers
  * [stepancheg/rust-protobuf](https://github.com/stepancheg/rust-protobuf) - Реализация Google protocol buffers на Rust
  * [tokio-rs/prost](https://github.com/tokio-rs/prost) - [![continuous integration](https://github.com/tokio-rs/prost/workflows/continuous%20integration/badge.svg?branch=master)](https://github.com/tokio-rs/prost/actions)
* QR-код
  * [magiclen/qrcode-generator](https://github.com/magiclen/qrcode-generator) [[qrcode-generator](https://crates.io/crates/qrcode-generator)] - Генерирует символы QR Code и Micro QR Code по ISO/IEC 18004 и символы rMQR по ISO/IEC 23941 на чистом Rust, затем отрисовывает их как изображения в оттенках серого, PNG и SVG. [![CI](https://github.com/magiclen/qrcode-generator/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/magiclen/qrcode-generator/actions/workflows/ci.yml)
  * [sorairolake/qrcode-rust2](https://github.com/sorairolake/qrcode-rust2) [[qrcode2](https://crates.io/crates/qrcode2)] - Библиотека кодирования QR-кодов [![CI](https://github.com/sorairolake/qrcode-rust2/actions/workflows/CI.yaml/badge.svg?branch=main)](https://github.com/sorairolake/qrcode-rust2/actions/workflows/CI.yaml)
  * [WanzenBug/rqrr](https://github.com/WanzenBug/rqrr) [[rqrr](https://crates.io/crates/rqrr)] - Обнаружение и чтение QR-кодов из любого источника изображений [![CI](https://github.com/WanzenBug/rqrr/actions/workflows/CI.yaml/badge.svg?branch=master)](https://github.com/WanzenBug/rqrr/actions/workflows/CI.yaml)
* rkyv
  * [rkyv/rkyv](https://github.com/rkyv/rkyv) [[rkyv](https://crates.io/crates/rkyv)] - rkyv (archive) — фреймворк десериализации без копирования
* RON (Rusty Object Notation)
  * [https://github.com/ron-rs/ron](https://github.com/ron-rs/ron) - Rusty Object Notation
* Serde
  * [iddm/serde-aux](https://github.com/iddm/serde-aux/) - Дополнительные инструменты для использования с библиотекой serde. [![CI](https://github.com/iddm/serde-aux/actions/workflows/ci.yml/badge.svg)](https://github.com/iddm/serde-aux/actions/workflows/ci.yml) [![Crates badge](https://img.shields.io/crates/v/serde-aux.svg)](https://crates.io/crates/serde-aux)
* TOML
  * [tamasfe/taplo](https://github.com/tamasfe/taplo) [[taplo](https://crates.io/crates/taplo)] - Набор инструментов для TOML [![CI](https://github.com/tamasfe/taplo/workflows/Continuous%20integration/badge.svg)](https://github.com/tamasfe/taplo/actions?query=workflow%3A%22Continuous+integration%22)
  * [toml-rs/toml](https://github.com/toml-rs/toml) - [![CI](https://github.com/toml-rs/toml/actions/workflows/ci.yml/badge.svg)](https://github.com/toml-rs/toml/actions/workflows/ci.yml)
* [vitiral/stfu8](https://github.com/vitiral/stfu8) [[stfu8](https://crates.io/crates/stfu8)] - Sorta Text Format in UTF-8
* XML
  * [Florob/RustyXML](https://github.com/Florob/RustyXML) - XML-парсер
  * [netvl/xml-rs](https://github.com/netvl/xml-rs) - Потоковая XML-библиотека
  * [shepmaster/sxd-document](https://github.com/shepmaster/sxd-document) - XML-библиотека
  * [shepmaster/sxd-xpath](https://github.com/shepmaster/sxd-xpath) - XPath-библиотека
  * [tafia/quick-xml](https://github.com/tafia/quick-xml) - Высокопроизводительный XML pull-считыватель/записыватель
  * [yaserde](https://github.com/luminvent/yaserde) - Ещё один сериализатор/десериализатор, специализированный на XML
* YAML
  * [chyh1990/yaml-rust](https://github.com/chyh1990/yaml-rust) - Недостающая реализация YAML 1.2.
  * [recursive-ai-oss/oneyaml-rust](https://github.com/recursive-ai-oss/oneyaml-rust) [[oneyaml](https://crates.io/crates/oneyaml)] - Поддержка serde и бесшовное редактирование YAML 1.2 с сохранением комментариев — всё одним парсером [![CI](https://github.com/recursive-ai-oss/oneyaml-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/recursive-ai-oss/oneyaml-rust/actions/workflows/ci.yml)
  * [saphyr](https://github.com/saphyr-rs/saphyr) - Набор crate для разбора YAML.
  * [serde-saphyr](https://github.com/bourumir-wyngs/serde-saphyr) - Сериализатор/десериализатор YAML для Serde с упором на разбор без паник и понятные сообщения об ошибках [![crates.io](https://img.shields.io/crates/d/serde-saphyr.svg)](https://crates.io/crates/serde-saphyr)

### Файловая система

[[filesystem](https://crates.io/keywords/filesystem)]
* Операции
  * [Camino](https://github.com/camino-rs/camino) [[camino](https://crates.io/crates/camino)] - Подобен std::path::Path из Rust, но в UTF-8.
  * [dmtrKovalenko/fff](https://github.com/dmtrKovalenko/fff) [[fff-search](https://crates.io/crates/fff-search)] - Библиотека поиска файлов и содержимого, устойчивая к опечаткам, с рейтингом frecency, учётом git в аннотациях, фоновым наблюдателем и лёгким индексом содержимого в памяти. Предоставляет MCP-сервер, Node/Bun SDK, C-библиотеку и плагин для Neovim.
  * [dnbln/dir-structure](https://github.com/dnbln/dir-structure) [[dir-structure](https://crates.io/crates/dir-structure)] - Моделирование деревьев файловой системы с помощью простых структур Rust. [![Tests](https://github.com/dnbln/dir-structure/actions/workflows/test-dir-structure.yml/badge.svg?branch=trunk)](https://github.com/dnbln/dir-structure/actions/workflows/test-dir-structure.yml)
  * [OpenDAL](https://github.com/apache/opendal) [[opendal](https://crates.io/crates/opendal)] - Единый слой доступа к данным, позволяющий легко и эффективно получать данные из различных хранилищ. [![build](https://img.shields.io/github/actions/workflow/status/apache/opendal/ci_core.yml?branch=main)](https://github.com/apache/opendal/actions?query=branch%3Amain)
  * [ParthJadhav/Rust_Search](https://github.com/ParthJadhav/Rust_Search) [[rust_search](https://crates.io/crates/rust_search)] - Сверхбыстрая библиотека поиска файлов.
  * [pop-os/dbus-udisks2](https://github.com/pop-os/dbus-udisks2) [[dbus-udisks2](https://crates.io/crates/dbus-udisks2)] - UDisks2 DBus API
  * [pop-os/sys-mount](https://github.com/pop-os/sys-mount) [[sys-mount](https://crates.io/crates/sys-mount)] - Высокоуровневая абстракция для системных вызовов `mount` / `umount2`.
  * [vitiral/path_abs](https://github.com/vitiral/path_abs) [[path_abs](https://crates.io/crates/path_abs)] - Абсолютные сериализуемые типы путей и связанные с ними методы.
  * [webdesus/fs_extra](https://github.com/webdesus/fs_extra) - расширение возможностей стандартных библиотек std::fs и std::io
* Временные файлы
  * [Stebalien/tempfile](https://github.com/Stebalien/tempfile) - Библиотека временных файлов
  * [Stebalien/xattr](https://github.com/Stebalien/xattr) [[xattr](https://crates.io/crates/xattr)] - просмотр и изменение расширенных атрибутов файлов в Unix

### Финансы

* [0xArchiveIO/0xarchive-quant](https://github.com/0xArchiveIO/0xarchive-quant) - Бэктестинг-движок на Rust для бессрочных контрактов Hyperliquid с привязками на Python ![Engine CI](https://github.com/0xArchiveIO/0xarchive-quant/actions/workflows/engine.yml/badge.svg?branch=main)
* [avhz/RustQuant](https://github.com/avhz/RustQuant) [[RustQuant](https://crates.io/crates/RustQuant)] - Библиотека количественных финансов. ![GitHub Workflow Status (with event)](https://img.shields.io/github/actions/workflow/status/avhz/RustQuant/build.yml)
* [d-e-s-o/apca](https://github.com/d-e-s-o/apca) [[apca](https://crates.io/crates/apca)] - Продуманные и комплексные привязки к [Alpaca API](https://alpaca.markets/) для торговли акциями и многого другого. ![GitHub Workflow Status](https://github.com/d-e-s-o/apca/actions/workflows/test.yml/badge.svg?branch=main)
* [kand-ta/kand](https://github.com/kand-ta/kand) [[kand](https://crates.io/crates/kand)] - Современная высокопроизводительная библиотека технического анализа на Rust, Python и JS/TS (WASM). [![image](https://img.shields.io/crates/v/kand.svg)](https://crates.io/crates/kand)
* [rust-dd/stochastic-rs](https://github.com/rust-dd/stochastic-rs) [[stochastic-rs](https://crates.io/crates/stochastic-rs)] - Количественные финансы: 130+ стохастических процессов, ценообразование и калибровка опционов, поверхности волатильности и копулы, ускорение SIMD/GPU, привязки на Python. ![GitHub Workflow Status](https://github.com/rust-dd/stochastic-rs/actions/workflows/rust.yml/badge.svg?branch=main)
* [sigmafieldlabs/finalytics](https://github.com/sigmafieldlabs/finalytics) [[finalytics](https://crates.io/crates/finalytics)] - Оптимизация портфеля, декомпозиция рисков, мультивалютная атрибуция доходности и планирование целей методом Монте-Карло на Rust с привязками на Python и WebAssembly. [![CI](https://github.com/sigmafieldlabs/finalytics/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sigmafieldlabs/finalytics/actions/workflows/ci.yml)
* [TA-Lib/ta-lib](https://github.com/TA-Lib/ta-lib) [[ta-lib](https://crates.io/crates/ta-lib)] - Библиотека технического анализа на чистом Rust: 200+ функций, включая свечные паттерны, с пакетными и потоковыми API [![CI](https://github.com/TA-Lib/ta-lib/actions/workflows/main-nightly-tests.yml/badge.svg?branch=main)](https://github.com/TA-Lib/ta-lib/actions/workflows/main-nightly-tests.yml)
* [wickra-lib/wickra](https://github.com/wickra-lib/wickra) [[wickra](https://crates.io/crates/wickra)] - Технический анализ с упором на потоки: 514 индикаторов с обновлениями O(1) на тик, ядро на Rust с нативными привязками для Python, Node.js и WASM, а также C ABI-хаб для C, C++, C#, Go, Java и R. [![CI](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)

### Функциональное программирование

[[functional programming](https://crates.io/keywords/fp)]
* Преамбула
  * [JasonShin/fp-core.rs](https://github.com/JasonShin/fp-core.rs) - Библиотека для функционального программирования
  * [myrrlyn/tap](https://github.com/myrrlyn/tap) - Поведение конвейера в позиции суффикса

### Разработка игр

См. также [Are we game yet?](https://arewegameyet.rs)
* Allegro
  * [SiegeLord/RustAllegro](https://github.com/SiegeLord/RustAllegro) - Привязки к [Allegro 5](https://liballeg.org/)
* [Awesome Quads](https://github.com/ozkriff/awesome-quads) - Подборка ссылок на код и ресурсы, связанные с miniquad/macroquad
* [Awesome wgpu](https://github.com/rofrol/awesome-wgpu) - Подборка ссылок на код и ресурсы, связанные с wgpu
* bracket-lib (ранее RLTK)
  * [bracket-lib](https://github.com/amethyst/bracket-lib) [[bracket-lib](https://crates.io/crates/bracket-lib)] - Набор инструментов для разработки roguelike (RLTK). [![Rust](https://github.com/amethyst/bracket-lib/actions/workflows/rust.yml/badge.svg)](https://github.com/amethyst/bracket-lib/actions/workflows/rust.yml)
* Challonge
  * [iddm/challonge-rs](https://github.com/iddm/challonge-rs) [[challonge](https://crates.io/crates/challonge)] - Библиотека-клиент для REST API Challonge. Помогает организовывать турниры. [![CI](https://github.com/iddm/challonge-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/iddm/challonge-rs/actions/workflows/ci.yml)
* Системы «сущность-компонент» (ECS)
  * [amethyst/specs](https://github.com/amethyst/specs) - Параллельная ECS Specs
  * [legion](https://github.com/amethyst/legion) - Высокопроизводительная ECS-библиотека с богатыми возможностями и минимальным количеством шаблонного кода [![build badge](https://github.com/amethyst/legion/workflows/CI/badge.svg?branch=master)](https://github.com/amethyst/legion/actions)
* Игровые движки
  * [AscendingCreations/AscendingGraphics](https://github.com/AscendingCreations/AscendingGraphics) - 2D-фреймворк рендеринга на WGPU и Winit. - [![Crates.io](https://img.shields.io/crates/v/ascending_graphics.svg)](https://crates.io/crates/ascending_graphics) [![license](https://img.shields.io/crates/l/ascending_graphics.svg)](https://github.com/AscendingCreations/AscendingGraphics/blob/main/LICENSE.MIT) [![Crates.io](https://img.shields.io/crates/d/ascending_graphics.svg)](https://crates.io/crates/ascending_graphics)
  * [Balaur](https://github.com/balaurengine/balaur) - Детерминированный 2D- и 3D-игровой движок со скриптингом на Rune, физикой Rapier и встроенным редактором [![Test](https://github.com/balaurengine/balaur/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/balaurengine/balaur/actions/workflows/test.yml)
  * [Bevy](https://github.com/bevyengine/bevy) - это освежающе простой data-driven игровой движок. - [![Crates.io](https://img.shields.io/crates/v/bevy.svg)](https://crates.io/crates/bevy) [![Crates.io](https://img.shields.io/crates/d/bevy.svg)](https://crates.io/crates/bevy)
  * [dimforge/rapier](https://github.com/dimforge/rapier) [[rapier2d](https://crates.io/crates/rapier2d)] [[rapier3d](https://crates.io/crates/rapier3d)] - Быстрые 2D- и 3D-движки физики для игр, анимации и робототехники.
  * [euv-dev/euv](https://github.com/euv-dev/euv/tree/v0.37.15/engine) [[euv-engine](https://crates.io/crates/euv-engine)] - Устаревший crate 2D-игрового движка для euv 0.37.x с ECS, циклом с фиксированным шагом времени, canvas-рендерингом, физикой, обнаружением столкновений, анимацией спрайтов и звуком; в современный euv используйте актуальные API `euv-core::game`.
  * [Fyrox](https://fyrox.rs/) - 3D-игровой движок [![Crates.io](https://img.shields.io/crates/v/fyrox.svg)](https://crates.io/crates/fyrox) [![license](https://img.shields.io/crates/l/fyrox.svg)](https://github.com/FyroxEngine/Fyrox/blob/master/LICENSE.md) [![Crates.io](https://img.shields.io/crates/d/fyrox.svg)](https://crates.io/crates/fyrox)
  * [ggez](https://github.com/ggez/ggez) - Лёгкий фреймворк для создания 2D-игр с минимальным трением - [![Crates.io](https://img.shields.io/crates/v/ggez.svg)](https://crates.io/crates/ggez) [![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/ggez/ggez/blob/master/LICENSE) [![Crates.io](https://img.shields.io/crates/d/ggez.svg)](https://crates.io/crates/ggez)
  * [Kiss3d](https://github.com/dimforge/kiss3d) - 3D-графический движок по принципу Keep It Simple, Stupid [![Crates.io](https://img.shields.io/crates/d/kiss3d.svg)](https://crates.io/crates/kiss3d)
  * [not-fl3/macroquad](https://github.com/not-fl3/macroquad) [[macroquad](https://crates.io/crates/macroquad)] - Кроссплатформенный игровой движок на Rust.
  * [oxidator](https://github.com/Ruddle/oxidator) - Стратегия в реальном времени (игра/движок) с поддержкой WebGPU
  * [Piston](https://www.piston.rs/) - [![Crates.io](https://img.shields.io/crates/v/piston.svg?style=flat-square)](https://crates.io/crates/piston) [![Crates.io](https://img.shields.io/crates/l/piston.svg)](https://github.com/PistonDevelopers/piston/blob/master/LICENSE) [![Crates.io](https://img.shields.io/crates/d/piston.svg)](https://crates.io/crates/piston)
  * [Unrust](https://github.com/unrust/unrust) - Игровой движок для Webgl 2.0 / нативных платформ
* Игровые серверы
  * [gamedig/rust-gamedig](https://github.com/gamedig/rust-gamedig) [[gamedig](https://crates.io/crates/gamedig)] - Запрос к игровым серверам о таких сведениях, как название, число игроков онлайн, максимальное число игроков и т. д. [![Crates.io](https://img.shields.io/crates/v/gamedig.svg)](https://crates.io/crates/gamedig) [![Crates.io](https://img.shields.io/crates/d/gamedig.svg)](https://crates.io/crates/gamedig)
* [Godot](https://godotengine.org/)
  * [adalinesimonian/gdvm](https://github.com/adalinesimonian/gdvm) - Менеджер версий Godot для CLI [![CI](https://github.com/adalinesimonian/gdvm/actions/workflows/build-and-test.yml/badge.svg)](https://github.com/adalinesimonian/gdvm/actions/workflows/build-and-test.yml)
  * [godot-rust/gdext](https://github.com/godot-rust/gdext) [[godot](https://crates.io/crates/godot)] - Привязки к игровому движку Godot 4+ [![CI](https://github.com/godot-rust/gdext/actions/workflows/full-ci.yml/badge.svg)](https://github.com/godot-rust/gdext/actions/workflows/full-ci.yml)
* Minecraft
  * [bedrock-crustaceans/bedrock-rs](https://github.com/bedrock-crustaceans/bedrock-rs) - Универсальный набор инструментов для разработки под Minecraft Bedrock Edition на Rust. [![GitHub stars](https://img.shields.io/github/stars/bedrock-crustaceans/bedrock-rs)](https://github.com/bedrock-crustaceans/bedrock-rs) [![CI](https://github.com/bedrock-crustaceans/bedrock-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/bedrock-crustaceans/bedrock-rs/actions/workflows/ci.yml)
  * [FerrumC](https://github.com/ferrumc-rs/ferrumc) - Улучшенная версия оригинального Minecraft-сервера на Rust [![build badge](https://github.com/ferrumc-rs/ferrumc/actions/workflows/rust.yml/badge.svg)]
  * [Pumpkin](https://github.com/pumpkin-mc/pumpkin) - Высокопроизводительный Minecraft-сервер, полностью написанный на Rust
  * [SteelMC](https://github.com/Steel-Foundation/SteelMC) - Minecraft-сервер на Rust, созданный с приоритетом производительности и паритета
* [Raylib](https://www.raylib.com/)
  * [deltaphc/raylib-rs](https://github.com/deltaphc/raylib-rs) [[raylib](https://crates.io/crates/raylib)] - Привязки к raylib
* [rornic/ochre](https://github.com/rornic/ochre) - Техническая демо-версия воксельного мира с 64-километровым рельефом, сформированным эрозией (реки, озёра и моря), с потоковой подгрузкой через октродеревья LOD до 32 км
* [SDL](https://www.libsdl.org/) [[sdl](https://crates.io/keywords/sdl)]
  * [brson/rust-sdl](https://github.com/brson/rust-sdl) - Привязки к SDL1
  * [Rust-SDL2/rust-sdl2](https://github.com/Rust-SDL2/rust-sdl2) - Привязки к SDL2
* SFML
  * [jeremyletang/rust-sfml](https://github.com/jeremyletang/rust-sfml) - Привязки к [SFML](https://www.sfml-dev.org/)
* Skillratings
  * [atomflunder/skillratings](https://github.com/atomflunder/skillratings) [[skillratings](https://crates.io/crates/skillratings)] - Коллекция алгоритмов оценки мастерства для многопользовательских игр, таких как Elo, Glicko-2, TrueSkill и др. [![crates.io badge](https://img.shields.io/crates/v/skillratings)](https://crates.io/crates/skillratings) [![CI](https://github.com/atomflunder/skillratings/actions/workflows/ci.yml/badge.svg)](https://github.com/atomflunder/skillratings/actions/workflows/ci.yml)
* Tatami
  * [giraffekey/tatami](https://github.com/giraffekey/tatami) [[tatami](https://crates.io/crates/tatami-dungeon)] - Алгоритм генерации подземелий в жанре roguelike.
* Toornament-rs
  * [iddm/toornament-rs](https://github.com/iddm/toornament-rs) - Привязки к API Toornament.com. [![CI](https://github.com/iddm/toornament-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/iddm/toornament-rs/actions/workflows/ci.yml) [![Crates badge](https://img.shields.io/crates/v/toornament.svg)](https://crates.io/crates/toornament)
* Victorem
  * [VictoremWinbringer/Victorem](https://github.com/VictoremWinbringer/Victorem) [[Victorem](https://crates.io/crates/Victorem)] - Простой фреймворк для UDP-игрового сервера и UDP-клиента, позволяющий создавать простые прототипы 2D- и 3D-онлайн-игр

### Геопространственные данные

[[geo](https://crates.io/keywords/geo), [gis](https://crates.io/keywords/gis)]

* [apache/sedona-db](https://github.com/apache/sedona-db) - Библиотека геопространственных DataFrame, написанная на Rust.
* [Georust](https://github.com/georust) - геопространственные инструменты и библиотеки
* [georust/geojson](https://github.com/georust/geojson) [[geojson](https://crates.io/crates/geojson)] - Библиотека для сериализации и десериализации векторного GIS-формата файлов GeoJSON.
* [MapLibre/Martin](https://github.com/maplibre/martin) - Сервер тайлов карты с поддержкой PostGIS, MBTiles, PMTiles и спрайтов. [![CI build](https://github.com/maplibre/martin/actions/workflows/ci.yml/badge.svg)](https://github.com/maplibre/martin/actions)[![crates.io version](https://img.shields.io/crates/v/martin.svg)](https://crates.io/crates/martin)[![Book](https://img.shields.io/badge/docs-Book-informational)](https://maplibre.org/martin/)
* [open-geocode-rs/open-geocode](https://github.com/open-geocode-rs/open-geocode) [[open-geocode](https://crates.io/crates/open-geocode)] - Быстрый, лёгкий геокодинг с самохостингом на чистом Rust.
* [rust-reverse-geocoder](https://github.com/gx0r/rrgeo) - Быстрый офлайн-обратный геокодер, вдохновлённый [thampiman/reverse-geocoder](https://github.com/thampiman/reverse-geocoder)
* [vlopes11/geomorph](https://github.com/vlopes11/geomorph) [[geomorph](https://crates.io/crates/geomorph)] - преобразование координат между UTM, LatLon и MGRS

### Графовые алгоритмы

* [neo4j-labs/graph](https://github.com/neo4j-labs/graph) - Библиотека высокоэффективных графовых алгоритмов [![graph CI status](https://img.shields.io/github/workflow/status/neo4j-labs/graph/CI/main?label=CI)](https://github.com/neo4j-labs/graph/actions/workflows/rust.yml)
* [petgraph/petgraph](https://github.com/petgraph/petgraph) - Библиотека графовых структур данных. [![graph CI status](https://github.com/petgraph/petgraph/workflows/Continuous%20integration/badge.svg?branch=master)](https://github.com/petgraph/petgraph/actions/workflows/ci.yml)

### Графика

[[graphics](https://crates.io/keywords/graphics)]

* [emgyrz/colorsys.rs](https://github.com/emgyrz/colorsys.rs) [[colorsys](https://crates.io/crates/colorsys)] - Преобразование и работа с цветами: RGB, HSL, CMYK и ANSI 256, hex- и CSS-строки, no_std [![CI](https://github.com/emgyrz/colorsys.rs/actions/workflows/tests.yml/badge.svg?branch=master)](https://github.com/emgyrz/colorsys.rs/actions/workflows/tests.yml)
* Шрифты
  * [harfbuzz/harfrust](https://github.com/harfbuzz/harfrust) [[harfrust](https://crates.io/crates/harfrust)] - Порт движка форматирования текста HarfBuzz на Rust
  * [redox-os/rusttype](https://github.com/redox-os/rusttype) - Альтернатива таким библиотекам, как FreeType
* [gfx-rs/gfx](https://github.com/gfx-rs/gfx) - Высокопроизводственный графический API с bindless-доступом.
* [gfx-rs/wgpu](https://github.com/gfx-rs/wgpu) - Нативная реализация WebGPU на основе gfx-hal. [![build badge](https://github.com/gfx-rs/wgpu/workflows/CI/badge.svg?branch=master)](https://github.com/gfx-rs/wgpu/actions)
* OpenGL [[opengl](https://crates.io/keywords/opengl)]
  * [gl-rs](https://github.com/rust-windowing/gl-rs) - Загрузчик указателей на функции OpenGL
  * [glium/glium](https://github.com/glium/glium) - Безопасная обёртка для OpenGL.
  * [glutin](https://crates.io/crates/glutin) - Альтернатива [GLFW](https://www.glfw.org/)
  * [PistonDevelopers/glfw-rs](https://github.com/PistonDevelopers/glfw-rs) - Привязки GLFW3 и идиоматичная обёртка
* PDF
  * [bastibense/libharu_ng](https://github.com/bastibense/libharu_ng) [[libharu_ng](https://crates.io/crates/libharu_ng)] - Простое создание PDF в вашем приложении на Rust.
  * [fschutt/printpdf](https://github.com/fschutt/printpdf) - Библиотека записи PDF
  * [fullbleed-engine/fullbleed-official](https://github.com/fullbleed-engine/fullbleed-official) [[fullbleed](https://crates.io/crates/fullbleed)] - Движок HTML/CSS в PDF с упором на печать, с переиспользуемыми шаблонами, генерацией данных с переменными значениями и Python-привязками. [![CI](https://github.com/fullbleed-engine/fullbleed-official/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/fullbleed-engine/fullbleed-official/actions/workflows/ci.yml)
  * [gastongouron/ironpress](https://github.com/gastongouron/ironpress) [[ironpress](https://crates.io/crates/ironpress)] - Конвертер HTML/CSS/Markdown в PDF на чистом Rust со встроенным движком вёрстки и без зависимостей от браузера или системы. [![CI](https://github.com/gastongouron/ironpress/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gastongouron/ironpress/actions/workflows/ci.yml)
  * [hayro](https://github.com/LaurenzV/hayro) - Интерпретатор и рендерер PDF на чистом Rust
  * [J-F-Liu/lopdf](https://github.com/J-F-Liu/lopdf) - Работа с документами PDF
  * [kaj/rust-pdf](https://github.com/kaj/rust-pdf) - Генерация файлов PDF на чистом Rust
  * [nerdy-pro/dxpdf](https://github.com/nerdy-pro/dxpdf) [[dxpdf](https://crates.io/crates/dxpdf)] - Быстрый конвертер DOCX в PDF на основе Skia.
  * [yfedoseev/pdf_oxide](https://github.com/yfedoseev/pdf_oxide) [[pdf_oxide](https://crates.io/crates/pdf_oxide)] - Быстрое извлечение, создание и редактирование текста PDF с Python-привязками
* [UverseLabs/crater](https://github.com/UverseLabs/crater) [[crater-mesh](https://crates.io/crates/crater-mesh)] - Быстрый движок геометрии мешей с точными булевыми операциями, восстановлением, упрощением и запросами на CPU, GPU (wgpu) и в браузере. [![CI](https://github.com/UverseLabs/crater/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/UverseLabs/crater/actions/workflows/ci.yml)
* [Vulkan](https://www.vulkan.org/) [[vulkan](https://crates.io/keywords/vulkan)]
  * [erupt](https://gitlab.com/Friz64/erupt) [[erupt](https://crates.io/crates/erupt)] - [![build badge](https://gitlab.com/Friz64/erupt/badges/main/pipeline.svg)](https://gitlab.com/Friz64/erupt/-/pipelines)
  * [vulkano](https://github.com/vulkano-rs/vulkano) [[vulkano](https://crates.io/crates/vulkano)] - Безопасная и богатая возможностями обёртка Rust над API Vulkan

### GUI

[[gui](https://crates.io/keywords/gui)]

* [artemtsitronov/glacex](https://github.com/artemtsitronov/glacex) [[glacex](https://crates.io/crates/glacex)] - Библиотека UI немедленного режима с отрисовкой на GPU, рендерингом SDF и постоянным состоянием виджетов.
* [autopilot-rs/autopilot-rs](https://github.com/autopilot-rs/autopilot-rs) - Простая кроссплатформенная библиотека автоматизации GUI.
* Cocoa
  * [servo/core-foundation-rs](https://github.com/servo/core-foundation-rs) - Привязки Rust к Core Foundation и другим библиотекам низкого уровня в Mac OS X и iOS
* [DioxusLabs/dioxus](https://github.com/dioxuslabs/dioxus) - Переносимый, производительный и эргономичный фреймворк для создания кроссплатформенных пользовательских интерфейсов на Rust. ![rust ci](https://github.com/dioxuslabs/dioxus/actions/workflows/main.yml/badge.svg)
* [emilk/egui](https://github.com/emilk/egui) - Простая, быстрая и высокопортативная библиотека GUI немедленного режима. egui работает в вебе, нативно и в вашей любимой игровой движке. [![Build Status](https://github.com/emilk/egui/workflows/CI/badge.svg)](https://github.com/emilk/egui/actions?workflow=CI)
* [emoon/rust_minifb](https://github.com/emoon/rust_minifb) - minifb — кроссплатформенное создание окон с опциональной отрисовкой растровой графики. Также предоставляет простой ввод с мыши и клавиатуры. В основном предназначена для прототипирования.
* [euv-dev/euv](https://github.com/euv-dev/euv) [[euv](https://crates.io/crates/euv)] - Кроссплатформенный UI-фреймворк Rust для десктопа, мобильных устройств и веба со сценным графом retained-типа без VDOM, тонкогранулярными сигналами, типизированными макросами `view!`/`style!`, 2D/3D PBR-графикой, горячо обновляемым WASM и поддержкой Web Canvas/WebGPU/WebGL2. [![CI](https://github.com/euv-dev/euv/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/euv-dev/euv/actions/workflows/rust.yml?query=branch%3Amaster)
  * [euv-dev/euv](https://github.com/euv-dev/euv) [[euv-ui](https://crates.io/crates/euv-ui)] - Библиотека компонентов и дизайн-система из 17 схем для euv с адаптивными контролами, темами, хуками, маршрутизацией, оверлеями, границами ошибок и отрисовкой Markdown. [![CI](https://github.com/euv-dev/euv/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/euv-dev/euv/actions/workflows/rust.yml?query=branch%3Amaster)
* [FerrisMind/shadcn-rs](https://github.com/FerrisMind/shadcn-rs) [[iced-shadcn](https://crates.io/crates/iced-shadcn)] - Набор компонентов для iced и egui в эстетике shadcn/ui; включает [egui-shadcn](https://crates.io/crates/egui-shadcn).
* [FLTK](https://www.fltk.org/)
  * [fltk-rs](https://github.com/fltk-rs/fltk-rs) - Привязки FLTK [![Build](https://github.com/fltk-rs/fltk-rs/workflows/Build/badge.svg?branch=master)](https://github.com/fltk-rs/fltk-rs/actions)
* [Flutter](https://flutter.dev/)
  * [cunarist/rinf](https://github.com/cunarist/rinf) - Rust как бэкенд для Flutter, Flutter как фронтенд для Rust [![Build Test](https://github.com/cunarist/rinf/actions/workflows/build_test.yaml/badge.svg)](https://github.com/cunarist/rinf/actions/workflows/build_test.yaml?query=branch%3Amain)
  * [flutter-rs](https://github.com/flutter-rs/flutter-rs) - Сборка настольного приложения Flutter на Dart и Rust.
  * [fzyzcjy/flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge) - Генератор безопасных с точки зрения памяти привязок высокого уровня для Flutter/Dart <-> Rust
* [fschutt/azul](https://github.com/fschutt/azul) - Свободный функциональный GUI-фреймворк с упором на IMGUI для быстрой разработки настольных приложений на Rust на основе движка рендеринга Mozilla WebRender.
* [GTK+](https://www.gtk.org/) [[gtk](https://crates.io/keywords/gtk)]
  * [gtk-rs/gtk4-rs](https://github.com/gtk-rs/gtk4-rs) - Привязки GTK4 ![CI](https://github.com/gtk-rs/gtk4-rs/workflows/CI/badge.svg)
  * [relm](https://github.com/antoyo/relm) - Асинхронная GUI-библиотека на основе GTK+, вдохновлённая Elm
* [iced-rs/iced](https://github.com/iced-rs/iced) [[iced](https://crates.io/crates/iced)] - Кроссплатформенная библиотека GUI, ориентированная на простоту и типобезопасность. Вдохновлена Elm.
* [ImGui](https://github.com/ocornut/imgui)
  * [imgui-rs](https://github.com/imgui-rs/imgui-rs) - Привязки для ImGui [![Build Status](https://github.com/imgui-rs/imgui-rs/workflows/ci/badge.svg?branch=master)](https://github.com/imgui-rs/imgui-rs/actions)
* [ivanceras/sauron-native](https://github.com/ivanceras/sauron-native) - По-настоящему нативная и кроссплатформенная библиотека GUI. Один универсальный код может работать как нативный GUI, веб на HTML и TUI.
* [Kiss-ui](https://github.com/KISS-UI/kiss-ui) - Простой UI-фреймворк на основе IUP
* [libui](https://github.com/andlabs/libui)
  * [rust-native-ui/libui-rs](https://github.com/rust-native-ui/libui-rs) - Привязки libui.
* [linebender/xilem](https://github.com/linebender/xilem) [[xilem](https://crates.io/crates/xilem)] - Экспериментальный реактивный UI-фреймворк для Rust, вдохновлённый React, SwiftUI и Elm. Построен на Masonry, Vello/wgpu, Parley и AccessKit с веб- и нативными бэкендами. [![CI](https://img.shields.io/github/actions/workflow/status/linebender/xilem/ci.yml?logo=github&label=CI)](https://github.com/linebender/xilem/actions)
* [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit) [[gpui-component](https://crates.io/crates/gpui-component)] - UI-компоненты для настольных приложений на GPUI. [![CI](https://github.com/longbridge/gpui-kit/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/longbridge/gpui-kit/actions/workflows/ci.yml)
* [makepad/makepad](https://github.com/makepad/makepad) [[makepad-widgets](https://crates.io/crates/makepad-widgets)] - Makepad — платформа креативной разработки ПО, которая компилируется в wasm/webGL, osx/metal, windows/dx11 и linux/opengl.
* [mlm-games/repose](https://github.com/mlm-games/repose) [[repose-core](https://crates.io/crates/repose-core)] - Декларативный UI в стиле Jetpack Compose для десктопа, Android и веба (рендерится через wgpu, без WebView)
* [Nuklear](https://github.com/Immediate-Mode-UI/Nuklear)
  * [nuklear-rust](https://github.com/snuk182/nuklear-rust) - Привязки для Nuklear
* [OrbTk](https://github.com/redox-os/orbtk) - Orbital Widget Toolkit — мультиплатформенный (G)UI-тулкит на основе SDL2 [![Build and test](https://github.com/redox-os/orbtk/workflows/build/badge.svg?branch=develop)](https://github.com/redox-os/orbtk/actions)
* [PistonDevelopers/conrod](https://github.com/PistonDevelopers/conrod/) - Простая в использовании 2D GUI-библиотека немедленного режима
* [project-blinc/Blinc](https://github.com/project-blinc/Blinc) [[blinc_app](https://crates.io/crates/blinc_app)] - Кроссплатформенный UI-фреймворк с ускорением на GPU, API-билдер в стиле GPUI, эффекты glassmorphism, анимации на пружинной физике и нативная отрисовка на десктопе, Android и iOS.
* [Qt](https://doc.qt.io)
  * [cyndis/qmlrs](https://github.com/cyndis/qmlrs) - Привязки QtQuick
  * [rust-qt](https://github.com/rust-qt) - Привязки Qt для Rust
  * [woboq/qmetaobject-rs](https://github.com/woboq/qmetaobject-rs) - Интеграция Qml и Rust посредством построения QMetaObject на этапе компиляции.
* [Ribir](https://github.com/RibirX/Ribir) - Ribir — это GUI-фреймворк на Rust, который помогает создавать красивые и нативные мультиплатформенные приложения из единой базы кода.
* [rise-ui](https://github.com/rise-ui/rise) - Простой кроссплатформенный GUI-тулкит на основе компонентов для разработки красивых и удобных интерфейсов.
* [sauravsc/nfd-rs](https://github.com/sauravsc/nfd-rs) - Привязки [nativefiledialog](https://github.com/mlabbe/nativefiledialog)
* [Sciter](https://sciter.com/)
  * [sciter-sdk/rust-sciter](https://github.com/sciter-sdk/rust-sciter) - Привязки Sciter [![build badge](https://ci.appveyor.com/api/projects/status/github/sciter-sdk/rust-sciter?svg=true)](https://ci.appveyor.com/project/sciter-sdk/rust-sciter)
* [slint-ui/slint](https://github.com/slint-ui/slint) [slint](https://crates.io/crates/slint) - [Slint](https://slint.dev/) — это тулкит для эффективной разработки плавных графических интерфейсов для встраиваемых устройств и настольных приложений. [![Build Status](https://github.com/slint-ui/slint/workflows/CI/badge.svg?branch=master)](https://github.com/slint-ui/slint/actions?query=workflow%3ACI)
* [smithay](https://github.com/Smithay/smithay) - [[smithay](https://crates.io/crates/smithay)] — безопасная и хорошо документированная библиотека, предоставляющая строительные блоки для создания композиторов Wayland
* [tauri-apps/tauri](https://github.com/tauri-apps/tauri) - Создавайте более компактные, быстрые и безопасные настольные приложения с веб-фронтендом на основе [WRY](https://github.com/tauri-apps/wry). [![test library](https://img.shields.io/github/workflow/status/tauri-apps/tauri/test%20library?label=test%20library)](https://github.com/tauri-apps/tauri/actions?query=workflow%3A%22test+library%22)
* [tauri-apps/wry](https://github.com/tauri-apps/wry) - Библиотека рендеринга Webview.
* [xilem](https://github.com/linebender/xilem) - Преемник тулкита проектирования UI [druid](https://github.com/linebender/druid) с подходом data-first.

### Умный дом

* [mihai-dinculescu/tapo](https://github.com/mihai-dinculescu/tapo) [[tapo](https://crates.io/crates/tapo)] - Клиент для умных устройств TP-Link Tapo (розетки, лампы, хабы, датчики и камеры) с Python-привязками и MCP-сервером [![Tapo Rust](https://github.com/mihai-dinculescu/tapo/actions/workflows/tapo-rs.yml/badge.svg?branch=main)](https://github.com/mihai-dinculescu/tapo/actions/workflows/tapo-rs.yml)

### Обработка изображений

* [abonander/img_hash](https://github.com/abonander/img_hash) - Перцептуальное хеширование и сравнение изображений на равенство и сходство.
* [Enet4/dicom-rs](https://github.com/Enet4/dicom-rs) - Чистая реализация стандарта DICOM на Rust, позволяющая работать с объектами DICOM и взаимодействовать с DICOM-приложениями; при этом она быстрая, безопасная и удобна в использовании.
* [image-rs/image](https://github.com/image-rs/image) - Основные функции и методы обработки изображений для преобразования между форматами изображений
* [image-rs/imageproc](https://github.com/image-rs/imageproc) - Библиотека обработки изображений на основе библиотеки `image`.
* [marekm4/dominant_color](https://github.com/marekm4/dominant_color) [[dominant_color](https://crates.io/crates/dominant_color)] - Извлечение доминирующего цвета ![build badge](https://github.com/marekm4/dominant_color/actions/workflows/rust.yml/badge.svg?branch=master)
* [Remade-With-Rust/rusty_dds](https://github.com/Remade-With-Rust/rusty_dds) [[rusty_dds](https://crates.io/crates/rusty_dds)] - Набор инструментов для текстур DDS на чистом Rust: разбор контейнера, декодирование, кодирование и планы загрузки в GPU.
* [Remade-With-Rust/rusty_jpeg](https://github.com/Remade-With-Rust/rusty_jpeg) [[rusty_jpeg](https://crates.io/crates/rusty_jpeg)] - Декодер и кодер JPEG/MJPEG на чистом Rust.
* [rust-cv/cv](https://github.com/rust-cv/cv) - Реализации алгоритмов, абстракций и систем компьютерного зрения. `#[no_std]` поддерживается там, где это возможно. ![build badge](https://github.com/rust-cv/cv/workflows/tests/badge.svg)
* [teovoinea/steganography](https://github.com/teovoinea/steganography) [[steganography](https://crates.io/crates/steganography)] - Простая библиотека стеганографии
* [twistedfall/opencv-rust](https://github.com/twistedfall/opencv-rust) - Привязки для OpenCV

### Спецификация языка

* [shnewto/bnf](https://github.com/shnewto/bnf) - Библиотека для разбора контекстно-свободных грамматик в форме Бэкуса — Наура.

### Лицензирование

* [WyvernIXTL/license-fetcher](https://github.com/WyvernIXTL/license-fetcher) [[license-fetcher](https://crates.io/crates/license-fetcher)] - Загружает лицензии зависимостей на этапе сборки и встраивает их в вашу программу.

### Логирование

[[log](https://crates.io/keywords/log)]

* [donnie4w/tklog](https://github.com/donnie4w/tklog "donnie4w/tklog") - лёгкая и эффективная структурированная библиотека логов на Rust с поддержкой уровней логирования, сегментации файлов и сжатого архивирования.
* [estk/log4rs](https://github.com/estk/log4rs) - высоконастраиваемый фреймворк логирования, созданный по образцу Java-библиотек Logback и log4j [![CircleCI](https://circleci.com/gh/estk/log4rs.svg?style=shield)](https://app.circleci.com/pipelines/github/estk/log4rs)
* [fast/logforth](https://github.com/fast/logforth) - Универсальный, расширяемый и простой в использовании фреймворк логирования для приложений на Rust. Позволяет настроить несколько диспетчеров, фильтров и аппендеров, чтобы адаптировать логирование под свои задачи.
* [rbatis/fast_log](https://github.com/rbatis/fast_log) - Async log — высокопроизводительное асинхронное логирование
* [rust-lang/log](https://github.com/rust-lang/log) - Реализация логирования
* [seanmonstar/pretty-env-logger](https://github.com/seanmonstar/pretty-env-logger) - Красивый и простой в использовании логгер.
* [slog-rs/slog](https://github.com/slog-rs/slog) - Структурированное композируемое логирование
* [tokio-rs/tracing](https://github.com/tokio-rs/tracing) - Фреймворк трассировки уровня приложения для структурированного логирования с учётом асинхронности, обработки ошибок, метрик и многого другого [![Build Status](https://github.com/tokio-rs/tracing/workflows/CI/badge.svg?branch=master)](https://github.com/tokio-rs/tracing/actions?query=workflow%3ACI)

### Макросы

* cute
  * [mattgathu/cute](https://github.com/mattgathu/cute) - Макрос для списковых включений в духе Python.
* [elastio/bon](https://github.com/elastio/bon) [[bon](https://crates.io/crates/bon)] - Генерация билдеров с проверкой на этапе компиляции для структур и функций; поддерживает частичное применение, необязательные и именованные параметры функций и методов. [![build status](https://github.com/elastio/bon/actions/workflows/ci.yml/badge.svg)](https://github.com/elastio/bon/actions)
* [Linq-in-Rust](https://github.com/StardustDL/Linq-in-Rust) - Макросы и методы для выражений, подобных LINQ в C#. [![CI](https://github.com/StardustDL/Linq-in-Rust/workflows/CI/badge.svg?branch=master)](https://github.com/StardustDL/Linq-in-Rust/actions?query=workflow%3ACI)
* [usagi/tia](https://github.com/usagi/tia) [[tia](https://crates.io/crates/tia)] - Процедурный макрос, создающий геттеры, сеттеры и аксессоры полей на основе trait для структур [![CI](https://github.com/usagi/tia/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/usagi/tia/actions/workflows/ci.yml)

### Языки разметки

* [bruits/satteri](https://github.com/bruits/satteri) [[satteri](https://crates.io/crates/satteri)] - Высокопроизводительная обработка Markdown и MDX. Разбор и компиляция выполняются на Rust, плагины запускаются на JavaScript. Включает парсер CommonMark с расширениями MDX, операции с деревьями MDAST/HAST и NAPI-привязки для взаимодействия с JavaScript.
* CommonMark
  * [pulldown-cmark/pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) - Парсер [CommonMark](https://commonmark.org/)
* [insomnimus/tidier](https://github.com/insomnimus/tidier) [[tidier](https://crates.io/crates/tidier)] - Библиотека для форматирования документов HTML, XHTML и XML. [![build badge](https://github.com/insomnimus/tidier/actions/workflows/main.yml/badge.svg?branch=main)](https://github.com/insomnimus/tidier/actions)

### Управление памятью

* [Remade-With-Rust/rusty_alloc](https://github.com/Remade-With-Rust/rusty_alloc) [[rusty_alloc](https://crates.io/crates/rusty_alloc)] - Аллокатор на чистом Rust (переделка mimalloc) с ядром no_std. [![build badge](https://github.com/Remade-With-Rust/rusty_alloc/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Remade-With-Rust/rusty_alloc/actions/workflows/ci.yml)

### Мобильные

* Android / iOS
  * [ivnsch/rust_android_ios](https://github.com/ivnsch/rust_android_ios) - Пример использования общей библиотеки для Android и iOS с помощью rust-swig и cbindgen соответственно.
* Общие
  * [Geal/rust_on_mobile](https://github.com/Geal/rust_on_mobile) - iOS CocoaPods / Android JNI
  * [redbadger/crux](https://github.com/redbadger/crux) [[crux_core](https://crates.io/crates/crux_core)] - Кроссплатформенная разработка приложений. Crux помогает разделить бизнес-логику и поведение приложения между мобильными платформами (iOS/Android) и вебом — в виде единого переиспользуемого ядра. [![Build status](https://img.shields.io/github/actions/workflow/status/redbadger/crux/build.yaml)](https://github.com/redbadger/crux/actions)
* iOS
  * [TimNN/cargo-lipo](https://github.com/TimNN/cargo-lipo) - Подкоманда cargo lipo, которая автоматически создаёт универсальную библиотеку для использования в вашем iOS-приложении.

### Сетевое программирование

* Bluetooth
  * [bluez/bluer](https://github.com/bluez/bluer) [[bluer](https://crates.io/crates/bluer)] - Официальные биндинги BlueZ. [![build badge](https://github.com/bluez/bluer/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/bluez/bluer/actions/workflows/rust.yml)
* CoAP
  * [Covertness/coap-rs](https://github.com/Covertness/coap-rs) - Библиотека [Constrained Application Protocol(CoAP)](https://datatracker.ietf.org/doc/html/rfc7252).
* DNS
  * [kweonminsung/bind9_rndc_rust](https://github.com/kweonminsung/bind9_rndc_rust) [[rndc](https://crates.io/crates/rndc)] - Реализация протокола BIND9 RNDC для Rust [![CI](https://github.com/kweonminsung/bind9_rndc_rust/actions/workflows/ci.yml/badge.svg)](https://github.com/kweonminsung/bind9_rndc_rust/actions/workflows/ci.yml)
* Docker
  * [fussybeaver/bollard](https://github.com/fussybeaver/bollard) - API демона Docker
* FTP
  * [mattnenterprise/rust-ftp](https://github.com/mattnenterprise/rust-ftp) - клиент [FTP](https://en.wikipedia.org/wiki/File_Transfer_Protocol)
* gRPC
  * [grpc/grpc-rust](https://github.com/grpc/grpc-rust) - Нативная реализация клиента и сервера gRPC с поддержкой async/await [![Crates.io](https://img.shields.io/crates/v/tonic)](https://crates.io/crates/tonic)
  * [tikv/grpc-rs](https://github.com/tikv/grpc-rs) - Библиотека gRPC, построенная на C Core и futures
* HTTP
  * [deboa](https://crates.io/crates/deboa) - Удобный HTTP-клиент поверх hyper с несколькими дополнениями, форматами сериализации и макросами. [![Crates.io](https://img.shields.io/crates/v/deboa)]
  * [Hurl](https://github.com/Orange-OpenSource/hurl) - Запуск и тестирование HTTP-запросов с помощью обычного текста и libcurl [![CI](https://github.com/Orange-OpenSource/hurl/workflows/CI/badge.svg)](https://github.com/Orange-OpenSource/hurl/actions)
* IPNetwork
  * [achanda/ipnetwork](https://github.com/achanda/ipnetwork) - Библиотека для работы с IP-сетями
  * [candrew/netsim](https://github.com/canndrew/netsim) - Библиотека для моделирования и тестирования сетей
  * [yanet-platform/netip](https://github.com/yanet-platform/netip) [[netip](https://crates.io/crates/netip)] - Быстрые операции с множествами IPv4/IPv6-сетей с поддержкой произвольных масок, без зависимостей и без аллокатора. [![CI](https://github.com/yanet-platform/netip/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yanet-platform/netip/actions/workflows/ci.yml)
* Низкоуровневое
  * [actix/actix](https://github.com/actix/actix) - Библиотека акторов
  * [dylanmckay/protocol](https://github.com/dylanmckay/protocol) - Определения пользовательских протоколов TCP/UDP
  * [libpnet/libpnet](https://github.com/libpnet/libpnet) - Кроссплатформенная низкоуровневая сетевая библиотека
  * [smoltcp-rs/smoltcp](https://github.com/smoltcp-rs/smoltcp) - Автономный событийный стек TCP/IP, предназначенный для систем реального времени без операционной системы (bare-metal)
* message-io
  * [lemunozm/message-io](https://github.com/lemunozm/message-io) - Событийная библиотека сообщений для простого и быстрого создания сетевых приложений. Поддерживает TCP, UDP и WebSockets. [![build badge](https://img.shields.io/github/workflow/status/lemunozm/message-io/message-io%20ci)](https://github.com/lemunozm/message-io/actions?query=workflow%3A%22message-io+ci%22)
* MQTT
  * [bytebeamio/rumqtt](https://github.com/bytebeamio/rumqtt) - Библиотека для разработки приложений, общающихся с [протоколом MQTT](https://mqtt.org) по TCP и WebSockets, с TLS или без него. [![Build and Test](https://github.com/bytebeamio/rumqtt/actions/workflows/build.yml/badge.svg)](https://github.com/bytebeamio/rumqtt/actions/workflows/build.yml)
  * [rmqtt/rmqtt](https://github.com/rmqtt/rmqtt) - MQTT Server/MQTT Broker — масштабируемый распределённый MQTT-брокер сообщений для IoT в эпоху 5G
* NanoMsg
  * [thehydroimpulse/nanomsg.rs](https://github.com/thehydroimpulse/nanomsg.rs) - Биндинги [nanomsg](https://nanomsg.org/)
* NATS
  * [nats-io/nats.rs](https://github.com/nats-io/nats.rs) - Клиент для NATS — облачной системы обмена сообщениями. [![Build Status](https://github.com/nats-io/nats.rs/workflows/Rust/badge.svg?branch=master)](https://github.com/nats-io/nats.rs/actions)
* NetworkManager
  * [freedesktop-rs/nmrs](https://github.com/freedesktop-rs/nmrs) [[nmrs](https://crates.io/crates/nmrs)] - Биндинги NetworkManager поверх D-Bus: Wi-Fi, VPN, сохранённые профили, агент секретов, мониторинг. [![CI](https://github.com/freedesktop-rs/nmrs/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/freedesktop-rs/nmrs/actions/workflows/ci.yml)
* Nng
  * [neachdainn/nng-rs](https://gitlab.com/neachdainn/nng-rs) [[Nng](https://crates.io/crates/nng)] - Биндинги [Nng (nanomsg v2)](https://nng.nanomsg.org/index.html) [![build badge](https://gitlab.com/neachdainn/nng-rs/badges/master/pipeline.svg)](https://gitlab.com/neachdainn/nng-rs/-/pipelines)
* NNTP
  * [mattnenterprise/rust-nntp](https://github.com/mattnenterprise/rust-nntp) [[nntp](https://crates.io/crates/nntp)] - клиент [NNTP](https://en.wikipedia.org/wiki/Network_News_Transfer_Protocol)
* P2P
  * [libp2p/rust-libp2p](https://github.com/libp2p/rust-libp2p) - Реализация сетевого стека libp2p. [![Circle CI](https://circleci.com/gh/libp2p/rust-libp2p.svg?style=svg)](https://app.circleci.com/pipelines/github/libp2p/rust-libp2p)
  * [n0-computer/iroh](https://github.com/n0-computer/iroh) [[iroh](https://crates.io/crates/iroh)] - crate для построения прямых соединений между устройствами [![CI](https://github.com/n0-computer/iroh/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/n0-computer/iroh/actions/workflows/ci.yml)
* POP3
  * [mattnenterprise/rust-pop3](https://github.com/mattnenterprise/rust-pop3) [[pop3](https://crates.io/crates/pop3)] - Клиент [POP3](https://en.wikipedia.org/wiki/Post_Office_Protocol)
* QUIC
  * [aws/s2n-quic](https://github.com/aws/s2n-quic) - Реализация протокола IETF QUIC ![ci](https://img.shields.io/github/actions/workflow/status/aws/s2n-quic/ci.yml?branch=main)
  * [cloudflare/quiche](https://github.com/cloudflare/quiche) - Реализация транспортного протокола QUIC и HTTP/3 от cloudflare ![build](https://img.shields.io/github/actions/workflow/status/cloudflare/quiche/stable.yml?branch=master)
  * [mozilla/neqo](https://github.com/mozilla/neqo) - Реализация QUIC
  * [quinn-rs/quinn](https://github.com/quinn-rs/quinn) - Реализация QUIC на основе futures [![build badge](https://dev.azure.com/dochtman/Projects/_apis/build/status/Quinn?branchName=master)](https://dev.azure.com/dochtman/Projects/_build)
  * [tencent/tquic](https://github.com/Tencent/tquic) - Высокопроизводительная, лёгкая и кроссплатформенная библиотека QUIC [![Build Status](https://img.shields.io/github/actions/workflow/status/tencent/tquic/rust.yml)](https://github.com/Tencent/tquic/actions/workflows/rust.yml)
* RPC
  * [remoc-rs/remoc](https://github.com/remoc-rs/remoc) [[remoc](https://crates.io/crates/remoc)] - Remoc предоставляет каналы (broadcast, mpsc, oneshot, watch), аналогичные каналам Tokio, и вызовы трейтов по любому удалённому транспорту. [![build badge](https://github.com/remoc-rs/remoc/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/remoc-rs/remoc/actions/workflows/rust.yml)
  * [smallnest/rpcx-rs](https://github.com/smallnest/rpcx-rs) - Библиотека RPC для простой и удобной разработки микросервисов.
* SIP
  * [eisenzopf/rvoip](https://github.com/eisenzopf/rvoip) [[rvoip](https://crates.io/crates/rvoip)] - SIP/VoIP-стек с поддержкой RTP/SRTP, WebRTC и AI-голосовых агентов [![build badge](https://github.com/eisenzopf/rvoip/actions/workflows/main-ci.yml/badge.svg?branch=main)](https://github.com/eisenzopf/rvoip/actions/workflows/main-ci.yml)
  * [restsend/rsipstack](https://github.com/restsend/rsipstack) - SIP-стек, соответствующий RFC 3261
* Socket.io
  * [1c3t3a/rust-socketio](https://github.com/1c3t3a/rust-socketio) [[rust_socketio](https://crates.io/crates/rust_socketio)] - реализация клиента [socket.io](https://socket.io), написанная на Rust.
* SSH
  * [rust-lang/ssh2-rs](https://github.com/rust-lang/ssh2-rs) - Биндинги [libssh2](https://libssh2.org/)
  * [Thrussh](https://pijul.org/thrussh) [[thrussh](https://crates.io/crates/thrussh)] - Библиотека SSH на основе [libsodium](https://libsodium.gitbook.io/doc)
* Stomp
  * [zslayton/stomp-rs](https://github.com/zslayton/stomp-rs) - Реализация клиента [STOMP 1.2](http://stomp.github.io/stomp-specification-1.2.html)
* VPN
  * [defguard/wireguard-rs](https://github.com/DefGuard/wireguard-rs) - Мультиплатформенная библиотека, предоставляющая единый высокоуровневый API для управления интерфейсами WireGuard с использованием родного ядра ОС и пользовательских реализаций протокола WireGuard
* Zenoh
  * [eclipse-zenoh-flow/zenoh-flow](https://github.com/eclipse-zenoh-flow/zenoh-flow) - Декларативный фреймворк для вычислений, простирающихся от *облака* до *устройства*
  * [eclipse-zenoh/zenoh](https://github.com/eclipse-zenoh/zenoh) - Zero Overhead Network Protocol
* ZeroMQ
  * [erickt/rust-zmq](https://github.com/erickt/rust-zmq) - Биндинги [ZeroMQ](https://zeromq.org/)

### Парсинг

  * [0xlane/pe-sign](https://github.com/0xlane/pe-sign) [[pe-sign]](https://crates.io/crates/pe-sign) - Кроссплатформенная no-std библиотека на Rust для проверки и извлечения информации о подписи из файлов PE. [![crates.io](https://img.shields.io/crates/v/pe-sign)](https://crates.io/crates/pe-sign) [![build](https://github.com/0xlane/pe-sign/actions/workflows/rust.yml/badge.svg)](https://github.com/0xlane/pe-sign/actions/workflows/rust.yml)
  * [AlixANNERAUD/nanoexpr](https://github.com/AlixANNERAUD/nanoexpr) [[nanoexpr](https://crates.io/crates/nanoexpr)] - Быстрый парсер и вычислитель математических выражений `no_std` без выделений в куче: переменные, функции, f32/f64/целые или точные десятичные числа — для микроконтроллеров, WebAssembly и C. [![build badge](https://github.com/AlixANNERAUD/nanoexpr/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/AlixANNERAUD/nanoexpr/actions/workflows/rust.yml)
  * [comex/rust-shlex](https://github.com/comex/rust-shlex) [[shlex](https://crates.io/crates/shlex)] - Разбиение строки на слова shell, как в shlex из Python. [![build badge](https://github.com/comex/rust-shlex/actions/workflows/test.yml/badge.svg?branch=master)](https://github.com/comex/rust-shlex/actions/workflows/test.yml)
  * [Eliah-Lakhin/lady-deirdre](https://github.com/Eliah-Lakhin/lady-deirdre) - Фреймворк для создания новых языков программирования и LSP-серверов.
  * [firecrawl/pdf-inspector](https://github.com/firecrawl/pdf-inspector) - Быстрая библиотека на Rust для классификации PDF и извлечения текста.
  * [Folyd/robotstxt](https://github.com/Folyd/robotstxt) - Порт C++-библиотеки парсера и сопоставителя robots.txt от Google
  * [freestrings/jsonpath](https://github.com/freestrings/jsonpath) - Движок [JsonPath](https://goessner.net/articles/JsonPath/). Также поддерживает WebAssembly и Javascript
  * [hmeyer/stl_io](https://crates.io/crates/stl_io) - Парсер файлов STL (STereoLithography)
  * [igumnoff/shiva](https://github.com/igumnoff/shiva) - Библиотека Shiva: реализация на Rust парсера и генератора документов любого типа (простой текст, Markdown, HTML, PDF и т. д.)
  * [kevinmehall/rust-peg](https://github.com/kevinmehall/rust-peg) - Генератор парсеров Parsing Expression Grammar (PEG)
  * [lalrpop/lalrpop](https://github.com/lalrpop/lalrpop) - Генератор парсеров LR(1)
  * [m4rw3r/chomp](https://github.com/m4rw3r/chomp) - Быстрый комбинатор парсеров в монадическом стиле
  * [Marwes/combine](https://github.com/Marwes/combine) - Библиотека комбинаторов парсеров
  * [mazznoer/csscolorparser-rs](https://github.com/mazznoer/csscolorparser-rs) [[csscolorparser](https://crates.io/crates/csscolorparser)] - Библиотека парсера цветов CSS [![CI](https://github.com/mazznoer/csscolorparser-rs/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/mazznoer/csscolorparser-rs/actions/workflows/rust.yml)
  * [mohamadzoh/phonelib](https://github.com/mohamadzoh/phonelib) [[phonelib](https://crates.io/crates/phonelib)] - Библиотека на Rust без зависимостей для парсинга, проверки, форматирования и нормализации международных номеров телефонов.
  * [nrc/zero](https://github.com/nrc/zero) [[zero](https://crates.io/crates/zero/)] - Парсинг двоичных данных без выделения памяти
  * [nullbadger/wavefront_rs](https://github.com/nullbadger/wavefront_rs) - Парсер формата Wavefront OBJ. [![crates.io](https://img.shields.io/crates/v/wavefront_rs.svg)](https://crates.io/crates/wavefront_rs) [![crates.io](https://img.shields.io/crates/d/wavefront_rs?label=crates.io%20downloads)](https://crates.io/crates/wavefront_rs) [![build badge](https://github.com/nullbadger/wavefront_rs/workflows/pipeline/badge.svg?branch=master)](https://github.com/nullbadger/wavefront_rs/actions)
  * [ophi-dev/antlr-rust-runtime](https://github.com/ophi-dev/antlr-rust-runtime) [[antlr-rust-runtime](https://crates.io/crates/antlr-rust-runtime)] - Рантайм ANTLR v4 с генератором парсеров на чистом Rust: генерирует парсеры напрямую из грамматик `.g4` (Java не требуется), проверен на официальном наборе тестов соответствия ANTLR. [![build badge](https://github.com/ophi-dev/antlr-rust-runtime/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ophi-dev/antlr-rust-runtime/actions/workflows/ci.yml)
  * [oxc-project/oxc](https://github.com/oxc-project/oxc) [[oxc](https://crates.io/crates/oxc)] - Высокопроизводительный парсер, трансформер, минификатор и резолвер JavaScript/TypeScript на Rust. На нём работают Rolldown, Nuxt, Nova и другие. [![Build Status](https://github.com/oxc-project/oxc/actions/workflows/ci.yml/badge.svg?event=push&branch=main)](https://github.com/oxc-project/oxc/actions/workflows/ci.yml)
  * [pest-parser/pest](https://github.com/pest-parser/pest) - Элегантный парсер
  * [ptal/oak](https://github.com/ptal/oak) - Типизированный генератор парсеров PEG (плагин компилятора)
  * [run-llama/liteparse](https://github.com/run-llama/liteparse) [[liteparse](https://crates.io/crates/liteparse)] - Быстрая и лёгкая библиотека парсинга PDF с пространственным извлечением текста, рамками ограничения (bounding boxes), гибким OCR (Tesseract/HTTP-серверы) и привязками к нескольким языкам (Rust, Node.js, Python, WASM). Построена на PDFium, с CLI-инструментом `lit`. [![CI](https://github.com/run-llama/liteparse/actions/workflows/ci.yml/badge.svg)](https://github.com/run-llama/liteparse/actions/workflows/ci.yml)
  * [rust-bakery/nom](https://github.com/rust-bakery/nom) - Библиотека комбинаторов парсеров
  * [s-panferov/queryst](https://github.com/s-panferov/queryst) - Библиотека парсинга строки запросов, вдохновлённая [gs](https://github.com/ljharb/qs#readme)
  * [slimreaper35/dockerfile-parser-rs](https://github.com/slimreaper35/dockerfile-parser-rs) [[dockerfile-parser-rs](https://crates.io/crates/dockerfile-parser-rs)] - Библиотека парсинга Dockerfile и CLI-инструмент
  * [softdevteam/grmtools](https://github.com/softdevteam/grmtools/) - LR-парсер с улучшенной коррекцией ошибок
  * [tree-sitter/tree-sitter](https://github.com/tree-sitter/tree-sitter) - Инструмент генерации парсеров и библиотека инкрементального парсинга, ориентированные на инструменты для программистов
  * [winnow-rs/winnow](https://github.com/winnow-rs/winnow) [[winnow](https://crates.io/crates/winnow)] - Библиотека комбинаторов парсеров, работающая с байтами и без копирования (zero-copy). [![Build status](https://github.com/winnow-rs/winnow/workflows/CI/badge.svg)](https://github.com/winnow-rs/winnow/actions)
  * [xberg-io/tree-sitter-language-pack](https://github.com/xberg-io/tree-sitter-language-pack) [[tree-sitter-language-pack](https://crates.io/crates/tree-sitter-language-pack)] - Готовые грамматики tree-sitter для более чем 300 языков с единым API парсера и привязками для 14 языков.

### Периферийные устройства

* [AprilNEA/OpenLogi/crates/openlogi-hidpp](https://github.com/AprilNEA/OpenLogi/tree/main/crates/openlogi-hidpp) [[openlogi-hidpp](https://crates.io/crates/openlogi-hidpp)] - Форк crate hidpp от OpenLogi, встроенный в проект, с поддержкой протокола Logitech HID++.
* [esp-rs/esp-hal](https://github.com/esp-rs/esp-hal) [[esp-hal](https://crates.io/crates/esp-hal)] - БезОСный (bare-metal) слой абстракции оборудования `no_std` для устройств Espressif ESP32 (ESP32, ESP32-C2/C3/C5/C6/C61, ESP32-H2, ESP32-P4, ESP32-S2/S3). Предоставляет безопасные API Rust для GPIO, I2C, SPI, UART, таймеров, DMA и многого другого. [![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/esp-rs/esp-hal/ci.yml?labelColor=1C2C2E&label=CI&logo=github&style=flat-square)](https://github.com/esp-rs/esp-hal/actions/workflows/ci.yml)
* Сканер отпечатков пальцев
  * [alvaroparker/libfprint-rs](https://github.com/alvaroparker/libfprint-rs) [[libfprint-rs](https://crates.io/crates/libfprint-rs)] - Libfprint-rs — обёртка над библиотекой libfprint для Linux.
* [Michael-A-Kuykendall/crabcamera](https://github.com/Michael-A-Kuykendall/crabcamera) [[crabcamera](https://crates.io/crates/crabcamera)] - Плагин Tauri для доступа к веб-камере компьютера с автоматической проверкой качества и аппаратным управлением.
* Последовательный порт
  * [serialport/serialport-rs](https://github.com/serialport/serialport-rs) [[serialport](https://crates.io/crates/serialport)] - Кроссплатформенная библиотека для доступа к последовательному порту

### Платформозависимое

* Кроссплатформенные
  * [iddm/thread-priority](https://github.com/iddm/thread-priority/) - Простое управление приоритетами потоков на разных платформах. [![CI](https://github.com/iddm/thread-priority/actions/workflows/ci.yml/badge.svg)](https://github.com/iddm/thread-priority/actions/workflows/ci.yml) [![Crates badge](https://img.shields.io/crates/v/thread-priority.svg)](https://crates.io/crates/thread-priority)
  * [svartalf/rust-battery](https://crates.io/crates/battery) - Кроссплатформенная информация о батареях ноутбуков
* FreeBSD
  * [fubarnetes/libjail-rs](https://github.com/fubarnetes/libjail-rs/) [[jail](https://crates.io/crates/jail)] - Библиотека FreeBSD jail
* Linux
  * [hannobraun/inotify-rs](https://github.com/hannobraun/inotify-rs) - Биндинги [inotify](https://en.wikipedia.org/wiki/Inotify) [![Rust](https://github.com/hannobraun/inotify-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/hannobraun/inotify-rs/actions/workflows/rust.yml)
  * [pop-os/distinst](https://github.com/pop-os/distinst/) - Установщик дистрибутивов Linux
  * [yaa110/rust-iptables](https://github.com/yaa110/rust-iptables) [[iptables](https://crates.io/crates/iptables)] - Биндинги [iptables](https://www.netfilter.org/projects/iptables/index.html)
* Unix-подобные
  * [nix-rust/nix](https://github.com/nix-rust/nix) - Биндинги Unix-подобного API [![CI](https://github.com/nix-rust/nix/actions/workflows/ci.yml/badge.svg)](https://github.com/nix-rust/nix/actions/workflows/ci.yml)
  * [rustix](https://github.com/bytecodealliance/rustix) - Безопасные биндинги системных вызовов POSIX/Unix/Linux/Winsock2 [![Actions Status](https://github.com/bytecodealliance/rustix/workflows/CI/badge.svg)](https://github.com/bytecodealliance/rustix/actions?query=workflow%3ACI)
  * [zargony/fuse-rs](https://github.com/zargony/fuse-rs) - Биндинги [FUSE](https://github.com/libfuse/libfuse)
* Windows
  * [microsoft/windows-rs](https://github.com/microsoft/windows-rs) - Rust for Windows [![Actions Status](https://github.com/microsoft/windows-rs/workflows/CI/badge.svg)](https://github.com/microsoft/windows-rs/actions)
  * [retep998/winapi-rs](https://github.com/retep998/winapi-rs) - Биндинги Windows API [![Rust](https://github.com/retep998/winapi-rs/actions/workflows/rust.yml/badge.svg?branch=dev)](https://github.com/retep998/winapi-rs/actions/workflows/rust.yml)

### Реверс-инжиниринг

* [binlex](https://github.com/c3rb3ru5d3d53c/binlex) - Фреймворк бинарного анализа и реверс-инжиниринга с фингерпринтингом функций и сопоставлением по сходству.
* [idalib](https://github.com/idalib-rs/idalib) [[idalib](https://crates.io/crates/idalib)] - Биндинги Rust для IDA SDK, позволяющие создавать автономные инструменты анализа на основе idalib из IDA v9.0
* [objdiff](https://github.com/encounter/objdiff) - Локальный инструмент сравнения (diff) для проектов декомпиляции
* [wakaru](https://github.com/pionxzh/wakaru) [[wakaru](https://crates.io/crates/wakaru)] - Декомпилятор JavaScript: распаковывает бандлы webpack/esbuild/Metro/Browserify в модули и восстанавливает из выхода минификатора и Babel/TypeScript читаемый код [![CI](https://github.com/pionxzh/wakaru/actions/workflows/rust-ci.yml/badge.svg?branch=main)](https://github.com/pionxzh/wakaru/actions/workflows/rust-ci.yml)

### Скриптовые языки

[[scripting](https://crates.io/keywords/scripting)]

* [3body-lang](https://github.com/rustq/3body-lang) - The Three Body Language
* [boa-dev/boa](https://github.com/boa-dev/boa) [[boa_engine](https://crates.io/crates/boa_engine)] - Экспериментальный лексер, парсер и интерпретатор JavaScript, написанный на Rust.
* [cel-rust](https://github.com/cel-rust/cel-rust) [[cel-interpreter](https://crates.io/crates/cel-interpreter)] - Парсер и интерпретатор языка Common Expression Language
* [cmccomb/mocktave](https://github.com/cmccomb/mocktave) [[mocktave](https://crates.io/crates/mocktave)] - Запуск кода Octave или MATLAB из Rust в нативном и встроенном (bundled) режимах
* [duckscript](https://crates.io/crates/duckscript) - [Простой, расширяемый и встраиваемый скриптовый язык.](https://github.com/sagiegurari/duckscript) [![build badge](https://github.com/sagiegurari/duckscript/workflows/CI/badge.svg?branch=master)](https://github.com/sagiegurari/duckscript/actions)
* [fleabitdev/gamelisp](https://github.com/fleabitdev/glsp) - Скриптовый язык в духе Lisp для разработки игр
* [giraffekey/xylo](https://github.com/giraffekey/xylo) [[xylo-lang](https://crates.io/crates/xylo-lang)] - Функциональный язык программирования для процедурного искусства. [![build badge](https://github.com/giraffekey/xylo/actions/workflows/rust.yml/badge.svg)](https://github.com/giraffekey/xylo/actions)
* [gluon-lang/gluon](https://github.com/gluon-lang/gluon) - Небольшой статически типизированный функциональный язык программирования
* [kcl](https://github.com/kcl-lang/kcl) - Язык на основе ограничений и записей с функциональными возможностями, применяемый в основном в сценариях конфигураций и политик.
* [kyren/piccolo](https://github.com/kyren/piccolo) [[piccolo](https://crates.io/crates/piccolo)] - Экспериментальная безстековая Lua VM, реализованная на чистом Rust, с инкрементальным GC с обнаружением циклов, возможностями песочницы и безопасными привязками Rust <-> Lua. [![crates.io](https://img.shields.io/crates/v/piccolo)](https://crates.io/crates/piccolo)
* [meta/starlark-rust](https://github.com/meta/starlark-rust) - Небольшой детерминированный потокобезопасный язык с синтаксисом Python
* [metacall/core](https://github.com/metacall/core) [[metacall](https://crates.io/crates/metacall)] - Кроссплатформенный полиглотный рантайм, поддерживающий NodeJS, JavaScript, TypeScript, Python, Ruby, C#, Wasm, Java, Cobol и другие. [![build badge](https://gitlab.com/metacall/core/badges/master/pipeline.svg)](https://gitlab.com/metacall/core)
* [mun](https://github.com/mun-lang/mun) - Компилируемый статически типизированный скриптовый язык с полноценной поддержкой горячей перезагрузки кода
* [murarth/ketos](https://github.com/murarth/ketos) - Функциональный язык в диалекте Lisp, используемый как скриптовый и расширяемый язык для Rust
* [PistonDevelopers/dyon](https://github.com/PistonDevelopers/dyon) - Динамически типизированный скриптовый язык в духе Rust
* [rhaiscript/rhai](https://github.com/rhaiscript/rhai) - Крошечный и быстрый встраиваемый скриптовый язык, напоминающий сочетание JavaScript и Rust [![build badge](https://github.com/rhaiscript/rhai/workflows/Build/badge.svg)](https://github.com/rhaiscript/rhai/actions)
* [rune-rs/rune](https://github.com/rune-rs/rune) - Встраиваемый динамический язык программирования
* [trynova/nova](https://github.com/trynova/nova) - Движок JavaScript, целиком написанный на Rust

### Моделирование

[[simulation](https://crates.io/keywords/simulation)]

* [nyx-space](https://crates.io/crates/nyx-space) - Высокоточная, быстрая, надёжная и валидированная библиотека инструментов астродинамики для проектирования миссий космических аппаратов и определения орбит [![Build Status](https://gitlab.com/nyx-space/nyx/badges/master/pipeline.svg)](https://gitlab.com/nyx-space/nyx/-/pipelines)
* [rsasaki0109/rust_robotics](https://github.com/rsasaki0109/rust_robotics) [[rust_robotics](https://crates.io/crates/rust_robotics)] - Реализации на Rust алгоритмов робототехники, вдохновлённые PythonRobotics: планирование пути, локализация, SLAM и управление, с поддержкой no_std и примерами для ROS 2 [![CI](https://github.com/rsasaki0109/rust_robotics/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rsasaki0109/rust_robotics/actions/workflows/ci.yml)

### Социальные сети

* Telegram
  * [tdilb-rs](https://github.com/FedericoBruzzone/tdlib-rs) [[tdilb-rs](https://crates.io/crates/tdlib-rs)] - Кроссплатформенная обёртка на Rust вокруг Telegram Database Library (TDLib) [![CI Linux](https://github.com/FedericoBruzzone/tdlib-rs/actions/workflows/ci-linux.yml/badge.svg)](https://github.com/FedericoBruzzone/tdlib-rs/actions/workflows/ci-linux.yml) [![CI macOS](https://github.com/FedericoBruzzone/tdlib-rs/actions/workflows/ci-macos.yml/badge.svg)](https://github.com/FedericoBruzzone/tdlib-rs/actions/workflows/ci-macos.yml) [![CI Windows](https://github.com/FedericoBruzzone/tdlib-rs/actions/workflows/ci-windows.yml/badge.svg)](https://github.com/FedericoBruzzone/tdlib-rs/actions/workflows/ci-windows.yml)

### Система

* [ardaku/whoami](https://github.com/ardaku/whoami) [[whoami](https://crates.io/crates/whoami)] - crate для получения текущего пользователя и окружения. [![build badge](https://github.com/ardaku/whoami/actions/workflows/ci.yml/badge.svg?branch=stable)](https://github.com/ardaku/whoami/actions/workflows/ci.yml)
* [GuillaumeGomez/sysinfo](https://github.com/GuillaumeGomez/sysinfo) [[sysinfo](https://crates.io/crates/sysinfo)] - Кроссплатформенная библиотека для получения системной информации [![build badge](https://github.com/GuillaumeGomez/sysinfo/actions/workflows/CI.yml/badge.svg?branch=master)](https://github.com/GuillaumeGomez/sysinfo/actions/workflows/CI.yml)
* [navidys/procsys](https://github.com/navidys/procsys) [[procsys](https://crates.io/crates/procsys)] - Библиотека для получения метрик системы, ядра и процессов из псевдофайловых систем /proc и /sys.
* [Phate6660/nixinfo](https://github.com/Phate6660/nixinfo) [[nixinfo](https://crates.io/crates/nixinfo)] - Библиотечный crate для сбора системной информации: CPU, дистрибутив, окружение, ядро и т. д.
* [sorairolake/sysexits-rs](https://github.com/sorairolake/sysexits-rs) [[sysexits](https://crates.io/crates/sysexits)] - Коды выхода системы, определённые в [`<sysexits.h>`](https://man.openbsd.org/sysexits). [![CI](https://github.com/sorairolake/sysexits-rs/workflows/CI/badge.svg?branch=develop)](https://github.com/sorairolake/sysexits-rs/actions?query=workflow%3ACI)

### Планирование задач

* [delay-timer](https://github.com/BinChengZhao/delay-timer) - Менеджер отложенных задач. Подобен crontab, но поддерживает асинхронные задачи. [![Build](https://github.com/BinChengZhao/delay-timer/actions/workflows/rust.yml/badge.svg)]( https://github.com/BinChengZhao/delay-timer/actions)
* [persistent-scheduler](https://github.com/rustmailer/persistent-scheduler) [[persistent-scheduler](https://crates.io/crates/persistent-scheduler)] - Высокопроизводительная система планирования задач на Tokio с сохранением задач, повторяющимися задачами и планированием по Cron для надёжных операций по расписанию.

### Шаблонизаторы

* Handlebars
  * [sunng87/handlebars-rust](https://github.com/sunng87/handlebars-rust) - Шаблонизатор Handlebars с поддержкой наследования и пользовательских хелперов.
  * [zzau13/yarte](https://github.com/zzau13/yarte) - Yarte — это **Y**et **A**nother **R**ust **T**emplate **E**ngine, самый быстрый шаблонизатор.
* HTML
  * [askama](https://github.com/askama-rs/askama) - Движок рендеринга шаблонов на основе Jinja
  * [kaj/ructe](https://github.com/kaj/ructe) - Система HTML-шаблонов
  * [Keats/tera](https://github.com/Keats/tera) - Шаблонизатор на основе Jinja2 и языка шаблонов Django. [![Actions Status](https://github.com/Keats/tera/workflows/ci/badge.svg?branch=master)](https://github.com/Keats/tera/actions)
  * [lambda-fairy/maud](https://github.com/lambda-fairy/maud) - HTML-шаблоны времени компиляции
  * [mitsuhiko/minijinja](https://github.com/mitsuhiko/minijinja) [[minijinja](https://crates.io/crates/minijinja)] - Шаблонизатор на основе Jinja2 с минимальными зависимостями. [![Tests](https://img.shields.io/github/actions/workflow/status/mitsuhiko/minijinja/tests.yml?branch=main&logo=github)](https://github.com/mitsuhiko/minijinja/actions/workflows/tests.yml)
  * [rshtml/rshtml](https://github.com/rshtml/rshtml) [[rshtml](https://crates.io/crates/rshtml)] - RsHtml: лёгкий типобезопасный шаблонизатор времени компиляции, встраивающий Rust в HTML и HTML в Rust.
  * [Stebalien/horrorshow-rs](https://github.com/Stebalien/horrorshow-rs) - HTML-шаблоны времени компиляции
* Mustache
  * [rustache/rustache](https://github.com/rustache/rustache) - Реализация спецификации Mustache на Rust

### Обработка текста

* [becheran/wildmatch](https://github.com/becheran/wildmatch) [[wildmatch](https://crates.io/crates/wildmatch)] - Простое сопоставление строк с подстановочными знаками «?» и «*» [![Actions Status](https://github.com/becheran/wildmatch/workflows/Build/badge.svg?branch=master)](https://github.com/becheran/wildmatch/actions)
* [BurntSushi/suffix](https://github.com/BurntSushi/suffix) - Построение суффиксного массива за линейное время (с поддержкой Unicode)
* [BurntSushi/tabwriter](https://github.com/BurntSushi/tabwriter) - Эластичные табличные позиции (то есть выравнивание текстовых столбцов)
* [cmccomb/human_regex](https://github.com/cmccomb/human_regex) [[human_regex](https://crates.io/crates/human_regex)] - Составление читаемых регулярных выражений с помощью удобного fluent API [![tests](https://github.com/cmccomb/human_regex/actions/workflows/tests.yml/badge.svg?branch=master)](https://github.com/cmccomb/human_regex/actions/workflows/tests.yml)
* [cmccomb/rust-stop-words](https://github.com/cmccomb/rust-stop-words) [[stop-words](https://crates.io/crates/stop-words)] - Распространённые стоп-слова на многих языках
* [cpc](https://github.com/kasper9n/cpc) - Разбирает и вычисляет математические выражения с поддержкой единиц измерения и их пересчёта — от `1+2` до `1% of round(1 lightyear / 14!s to km/h)`.
* [Daniel-Liu-c0deb0t/triple_accel](https://github.com/Daniel-Liu-c0deb0t/triple_accel) [[triple_accel](https://crates.io/crates/triple_accel)] - Ускоренные с помощью SIMD процедуры вычисления расстояния редактирования на Rust; поддерживаются быстрые вычисления расстояний Хэмминга, Левенштейна, ограниченного Дамерау—Левенштейна и т. д., а также поиск строк [![build badge](https://github.com/Daniel-Liu-c0deb0t/triple_accel/workflows/Test/badge.svg?branch=master)](https://github.com/Daniel-Liu-c0deb0t/triple_accel/actions)
* [fancy-regex/fancy-regex](https://github.com/fancy-regex/fancy-regex) [[fancy-regex](https://crates.io/crates/fancy-regex)] - Реализация регулярных выражений, рассчитанная на относительно широкий набор возможностей, таких как просмотр вокруг (look-around) и возврат (backtracking). [![crates](https://img.shields.io/crates/v/fancy-regex.svg)](https://crates.io/crates/fancy-regex) [![build badge](https://github.com/fancy-regex/fancy-regex/workflows/ci/badge.svg)](https://github.com/fancy-regex/fancy-regex/actions/workflows/ci.yml)
* [greyblake/whatlang-rs](https://github.com/greyblake/whatlang-rs) - Библиотека определения естественного языка на основе триграмм
* [Lucretiel/joinery](https://github.com/Lucretiel/joinery) [[joinery](https://crates.io/crates/joinery)] - Обобщённое объединение строк и итерируемых последовательностей
* [mgeisler/textwrap](https://github.com/mgeisler/textwrap) [[textwrap](https://crates.io/crates/textwrap)] - Перенос текста по словам (с поддержкой переноса по слогам)
* [null8626/decancer](https://github.com/null8626/decancer) [[decancer](https://crates.io/crates/decancer)] - Небольшой пакет, удаляющий из строк распространённые юникод-символы-двойники (confusables и гомоглифы). [![crates](https://img.shields.io/crates/v/decancer.svg)](https://crates.io/crates/decancer) [![build badge](https://github.com/null8626/decancer/workflows/CI/badge.svg)](https://github.com/null8626/decancer/actions/workflows/CI.yml)
* [ps1dr3x/easy_reader](https://github.com/ps1dr3x/easy_reader) - Читалка, позволяющая перемещаться вперёд, назад и в случайном порядке по строкам огромных файлов без расходования итераторов
* [pwoolcoc/ngrams](https://github.com/pwoolcoc/ngrams) [[ngrams](https://crates.io/crates/ngrams)] - Построение [n-грамм](https://en.wikipedia.org/wiki/N-gram) из произвольных итераторов
* [rust-lang/regex](https://github.com/rust-lang/regex) - Регулярные выражения (в стиле RE2)
* [strsim-rs](https://crates.io/crates/strsim) - Метрики сходства строк
* [usagi/strip_bom](https://github.com/usagi/strip_bom) [[strip_bom](https://crates.io/crates/strip_bom)] - Удаление байтовых отметок порядка байтов (BOM) UTF-8, UTF-16 и UTF-32 из строк и срезов байтов [![CI](https://github.com/usagi/strip_bom/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/usagi/strip_bom/actions/workflows/ci.yml)
* [xberg-io/html-to-markdown](https://github.com/xberg-io/html-to-markdown) [[html-to-markdown-rs](https://crates.io/crates/html-to-markdown-rs)] - Быстрый преобразователь HTML в Markdown, соответствующий CommonMark, с ядром на Rust и привязками для 12 языков.
* [xberg-io/xberg](https://github.com/xberg-io/xberg) [[xberg](https://crates.io/crates/xberg)] - Библиотека интеллектуальной обработки документов, извлекающая текст, таблицы и метаданные из 97+ форматов (PDF, Office, изображения с OCR, HTML, электронная почта, архивы), с привязками для 11 языков.
* [yaa110/rake-rs](https://github.com/yaa110/rake-rs) [[rake](https://crates.io/crates/rake)] - Многоязычная реализация алгоритма RAKE на Rust

### Поиск по тексту

* [andylokandy/simsearch](https://github.com/andylokandy/simsearch) [[simsearch](https://crates.io/crates/simsearch)] - Простой и лёгкий нечёткий поисковик, работающий в памяти и ищущий похожие строки
* [BurntSushi/fst](https://github.com/BurntSushi/fst) [[fst](https://crates.io/crates/fst)] - быстрая реализация упорядоченных множеств и отображений на основе конечных автоматов
* [CurrySoftware/perlin](https://github.com/CurrySoftware/perlin) [[perlin](https://crates.io/crates/perlin)] - Ленивая, не требующая аллокаций и не зависящая от формата данных библиотека информационного поиска
* [infino-ai/infino](https://github.com/infino-ai/infino) [[infino](https://crates.io/crates/infino)] - Встраиваемая библиотека поиска по BM25, векторного поиска и SQL, индекс которой хранится внутри файла Parquet — на локальном диске или в объектном хранилище [![CI](https://github.com/infino-ai/infino/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/infino-ai/infino/actions/workflows/ci.yml)
* [LEVOGNE/airust](https://github.com/LEVOGNE/airust) [[airust](https://crates.io/crates/airust)] - Поисковый движок в памяти с поиском по BM25 и TF-IDF, необязательным гибридным семантическим поиском, переранжированием и сервером MCP с доступом только на чтение для AI-агентов [![Build Status](https://github.com/LEVOGNE/airust/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/LEVOGNE/airust/actions/workflows/ci.yml)
* [meilisearch/MeiliSearch](https://github.com/meilisearch/MeiliSearch) - Ультрарелевантный, мгновенный и устойчивый к опечаткам API полнотекстового поиска. [![Build Status](https://github.com/meilisearch/MeiliSearch/workflows/Cargo%20test/badge.svg?branch=master)](https://github.com/meilisearch/MeiliSearch/actions)
* [pg_search](https://github.com/paradedb/paradedb/tree/dev/pg_search) - Расширение PostgreSQL, обеспечивающее полнотекстовый поиск по SQL-таблицам с помощью алгоритма BM25 — передовой функции ранжирования для полнотекстового поиска.
* [SeekStorm](https://github.com/SeekStorm/SeekStorm) [[SeekStorm](https://crates.io/crates/seekstorm)] - библиотека полнотекстового поиска с задержкой менее миллисекунды и сервер с поддержкой мультитенантности на Rust
* [tantivy](https://github.com/quickwit-oss/tantivy) [[tantivy](https://crates.io/crates/tantivy)] - Библиотека полнотекстового поисковика «конской» скорости, написанная на Rust. [![Build Status](https://github.com/quickwit-oss/tantivy/actions/workflows/test.yml/badge.svg)](https://github.com/quickwit-oss/tantivy/actions/workflows/test.yml)

### Unsafe

* [zerocopy](https://crates.io/crates/zerocopy) - "Zerocopy делает работу с памятью без накладных расходов лёгкой. Мы пишем `unsafe`, чтобы вам этого не приходилось делать."

### Видео

* [ffmpeg-sidecar](https://github.com/nathanbabcock/ffmpeg-sidecar) - Обёртка над отдельным бинарником FFmpeg с интуитивным интерфейсом Iterator. [![Build Status](https://github.com/nathanbabcock/ffmpeg-sidecar/actions/workflows/ci.yml/badge.svg)](https://github.com/nathanbabcock/ffmpeg-sidecar/actions)
* [Remade-With-Rust/remade_ffmpeg_rs](https://github.com/Remade-With-Rust/remade_ffmpeg_rs) [[rff-core](https://crates.io/crates/rff-core)] - Созданная с нуля на Rust переработка FFmpeg для декодирования, кодирования, транскодирования, мультиплексирования и анализа потоков. [![build badge](https://github.com/Remade-With-Rust/remade_ffmpeg_rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Remade-With-Rust/remade_ffmpeg_rs/actions/workflows/ci.yml)
* [Remade-With-Rust/rusty_h264](https://github.com/Remade-With-Rust/rusty_h264) [[rusty_h264](https://crates.io/crates/rusty_h264)] - Кодировщик и декодировщик H.264 на чистом Rust. [![build badge](https://github.com/Remade-With-Rust/rusty_h264/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Remade-With-Rust/rusty_h264/actions/workflows/ci.yml)
* [Remade-With-Rust/rusty_h265](https://github.com/Remade-With-Rust/rusty_h265) [[rusty_h265](https://crates.io/crates/rusty_h265)] - Декодировщик видео HEVC / H.265 на чистом Rust. [![build badge](https://github.com/Remade-With-Rust/rusty_h265/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Remade-With-Rust/rusty_h265/actions/workflows/ci.yml)
* [screencapturekit-rs](https://github.com/doom-fish/screencapturekit-rs) [[screencapturekit](https://crates.io/crates/screencapturekit)] - Безопасные привязки Rust к фреймворку Apple ScreenCaptureKit для захвата экрана и звука в macOS [![Build Status](https://github.com/doom-fish/screencapturekit-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/doom-fish/screencapturekit-rs/actions)

### Виртуализация

* [beneills/quantum](https://github.com/beneills/quantum) - Продвинутый симулятор квантового компьютера
* [bytecodealliance/wasmtime](https://github.com/bytecodealliance/wasmtime) - Автономная среда выполнения для WebAssembly [![Build Status](https://github.com/bytecodealliance/wasmtime/workflows/CI/badge.svg)](https://github.com/bytecodealliance/wasmtime/actions?query=workflow%3ACI)
* [capsule](https://github.com/capsulerun/runtime) - Среда выполнения WebAssembly с песочницей для запуска недоверенного кода
* [chromium/chromiumos/platform/crosvm](https://chromium.googlesource.com/chromiumos/platform/crosvm/) - CrOSVM позволяет Chrome OS запускать Linux-приложения в быстрой безопасной виртуализированной среде
* [oxidecomputer/propolis](https://github.com/oxidecomputer/propolis) - Программа пространства пользователя для модулей ядра bhyve в illumos
* [sauravsc/hypervisor-rs](https://github.com/sauravsc/hypervisor-rs) - Аппаратно ускоренная виртуализация в OS X
* [smol-machines/smolvm](https://github.com/smol-machines/smolvm) - Переносимые песочницы microVM на libkrun с copy-on-write клонированием работающих виртуальных машин
* [wasmi-labs/wasmi](https://github.com/wasmi-labs/wasmi) - Лёгкая среда выполнения для WebAssembly

### Веб-программирование

См. также [Are we web yet?](https://www.arewewebyet.org) и [Rust web framework comparison](https://github.com/flosse/rust-web-framework-comparison).
* Бэкенд
  * [actix/actix-web](https://github.com/actix/actix-web) - Лёгкий асинхронный веб-фреймворк с поддержкой WebSocket
  * [Anansi](https://github.com/saru-tora/anansi) - Простой full-stack веб-фреймворк
  * [loco-rs/loco](https://github.com/loco-rs/loco) [[loco-rs](https://crates.io/crates/loco-rs)] - Фреймворк «на одного человека» на Rust для побочных проектов и стартапов, вдохновлённый Rails. [![Build](https://github.com/loco-rs/loco/actions/workflows/ci.yml/badge.svg)](https://github.com/loco-rs/loco/actions)
  * [Proa-Labs/proa](https://github.com/Proa-Labs/proa) [[proa_framework_axum](https://crates.io/crates/proa_framework_axum)] - Веб-фреймворк с типизированными компонентами, потоковым серверным рендерингом, интеграцией с Axum и целями рендеринга HTML/Markdown. [![CI](https://github.com/Proa-Labs/proa/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Proa-Labs/proa/actions/workflows/ci.yml)
  * [Rocket](https://github.com/rwf2/Rocket) - Rocket — веб-фреймворк, ориентированный на простоту использования, выразительность и скорость
  * [summer-rs](https://github.com/summer-rs/summer-rs) - summer-rs — фреймворк приложений на Rust, вдохновлённый Spring Boot от Java.
  * [tako](https://github.com/rust-dd/tako) [[tako-rs](https://crates.io/crates/tako-rs)] - Многотранспортный веб-фреймворк: HTTP/1.1, HTTP/2, HTTP/3, WebSocket, SSE, gRPC, TCP/UDP и Unix-сокеты за единым роутером, на Tokio или Compio. [![CI](https://github.com/rust-dd/tako/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rust-dd/tako/actions/workflows/ci.yml)
  * [tokio-rs/axum](https://github.com/tokio-rs/axum) - Эргономичный модульный веб-фреймворк, построенный на Tokio, Tower и Hyper [![Build badge](https://github.com/tokio-rs/axum/actions/workflows/CI.yml/badge.svg?branch=main)](https://github.com/tokio-rs/axum/actions/workflows/CI.yml)
  * [tokio-rs/topcoat](https://github.com/tokio-rs/topcoat) [[topcoat](https://crates.io/crates/topcoat)] - Модульный full-stack веб-фреймворк для Rust «из коробки». Поддерживает серверный рендеринг, реактивность на клиенте без WASM, модульный роутинг и встроенную сборку Tailwind/ассетов. [![Build Status](https://img.shields.io/github/actions/workflow/status/tokio-rs/topcoat/ci.yml?branch=main&style=flat-square)](https://github.com/tokio-rs/topcoat/actions)
  * [trillium](https://github.com/trillium-rs/trillium) [[trillium](https://crates.io/crates/trillium)] - Набор композируемых инструментов для создания интернет-приложений на асинхронном Rust.
* Клиентская часть / WASM
  * [cargo-web](https://crates.io/crates/cargo-web) - Подкоманда Cargo для клиентской части Web
  * [leptos](https://github.com/leptos-rs/leptos) - Leptos — full-stack изоморфный веб-фреймворк, использующий тонкозернистую реактивность для построения декларативных пользовательских интерфейсов.[![crate](https://img.shields.io/crates/v/create-rust-app.svg)](https://crates.io/crates/leptos)
  * [sauron](https://github.com/ivanceras/sauron) - Клиентский веб-фреймворк, строго следующий The Elm Architecture.
  * [seed](https://github.com/seed-rs/seed) - Фреймворк для создания веб-приложений
  * [stdweb](https://crates.io/crates/stdweb) - Стандартная библиотека для клиентской части Web
  * [synphonyte/leptos-use](https://github.com/synphonyte/leptos-use) [[leptos-use](https://crates.io/crates/leptos-use)] - Коллекция базовых утилит для Leptos, вдохновлённая React-Use и VueUse, с поддержкой SSR [![Build Status](https://github.com/synphonyte/leptos-use/actions/workflows/cd.yml/badge.svg)](https://github.com/synphonyte/leptos-use/actions/workflows/cd.yml)
  * [thaw-ui/thaw](https://github.com/thaw-ui/thaw) [[thaw](https://crates.io/crates/thaw)] - Простая в использовании библиотека компонентов Leptos на основе Fluent Design
  * [tinyweb](https://github.com/LiveDuo/tinyweb) - Минималистичный веб-фреймворк на Rust для wasm в 800 строк кода
  * [yew](https://crates.io/crates/yew) - Фреймворк для создания клиентских веб-приложений
* HTTP-клиент
  * [0x676e67/wreq](https://github.com/0x676e67/wreq) - Эргономичный HTTP-клиент на Rust с TLS-отпечатком. [![CI](https://github.com/0x676e67/wreq/actions/workflows/ci.yml/badge.svg)](https://github.com/0x676e67/wreq/actions/workflows/ci.yml) [![crates.io](https://img.shields.io/crates/v/wreq.svg?logo=rust)](https://crates.io/crates/wreq)
  * [async-graphql](https://github.com/async-graphql/async-graphql) - Библиотека сервера GraphQL [![Build Status](https://dev.azure.com/graphql-rust/GraphQL%20Rust/_apis/build/status/graphql-rust.juniper)](https://dev.azure.com/graphql-rust/GraphQL%20Rust/_build/latest?definitionId=1)
  * [c410-f3r/wtx](https://github.com/c410-f3r/wtx) - Фреймворк HTTP/2-клиента
  * [DoumanAsh/yukikaze](https://gitlab.com/Douman/yukikaze) [[yukikaze](https://crates.io/crates/yukikaze)] - Красивый и изящный Yukikaze — небольшая библиотека HTTP-клиента на основе hyper. [![build badge](https://gitlab.com/Douman/yukikaze/badges/master/pipeline.svg)](https://gitlab.com/Douman/yukikaze)
  * [ducaale/xh](https://github.com/ducaale/xh) - Удобный и быстрый инструмент для отправки HTTP-запросов [![crate](https://img.shields.io/crates/v/create-rust-app.svg)](https://crates.io/crates/xh) [![GitHub actions Status](https://github.com/ducaale/xh/workflows/CI/badge.svg?branch=master)](https://github.com/ducaale/xh/actions)
  * [graphql-client](https://github.com/graphql-rust/graphql-client) - Типизированные корректные запросы и ответы GraphQL. [![GitHub actions Status](https://github.com/graphql-rust/graphql-client/workflows/CI/badge.svg?branch=master)](https://github.com/graphql-rust/graphql-client/actions)
  * [hyperium/hyper](https://github.com/hyperium/hyper) - реализация HTTP [![CI](https://github.com/hyperium/hyper/workflows/CI/badge.svg?branch=master)](https://github.com/hyperium/hyper/actions?query=workflow%3ACI)
  * [plabayo/rama](https://github.com/plabayo/rama) - Модульный сервисный фреймворк для передачи и преобразования сетевых пакетов; помимо прочего, им можно собирать клиенты с имитацией отпечатков TLS, JA3/JA4, H2 и QUIC/H3
  * [sagebind/curl-rust](https://github.com/sagebind/curl-rust) - Привязки к [libcurl](https://curl.se/libcurl/)
  * [seanmonstar/reqwest](https://github.com/seanmonstar/reqwest) - эргономичный HTTP-клиент.
* HTTP-сервер
  * [branca](https://crates.io/crates/branca) - Реализация Branca для аутентифицированных и шифрованных API-токенов.
  * [c410-f3r/wtx](https://github.com/c410-f3r/wtx) - HTTP/2-сервер с низко- и высокоуровневым API
  * [carllerche/tower-web](https://github.com/carllerche/tower-web) [[tower-web](https://crates.io/crates/tower-web)] - Быстрый веб-фреймворк без шаблонного кода
  * [Cot](https://github.com/cot-rs/cot) - Веб-фреймворк на Rust для ленивых разработчиков.
  * [GildedHonour/frank_jwt](https://github.com/GildedHonour/frank_jwt) - Реализация JSON Web Token.
  * [Gotham](https://github.com/gotham-rs/gotham) - Гибкий веб-фреймворк, не идущий на компромисс в вопросах надёжности, защиты и скорости.
  * [Graphul](https://github.com/graphul-rs/graphul) - Веб-фреймворк, вдохновлённый Express. [![crate](https://img.shields.io/crates/v/create-rust-app.svg)](https://crates.io/crates/graphul)
  * [handlebars-rust](https://github.com/sunng87/handlebars-rust) - Middleware для веб-фреймворка Iron.
  * [hyperium/hyper](https://github.com/hyperium/hyper) - реализация HTTP [![CI](https://github.com/hyperium/hyper/workflows/CI/badge.svg?branch=master)](https://github.com/hyperium/hyper/actions?query=workflow%3ACI)
  * [Iron](https://github.com/iron/iron) - Серверный фреймворк на основе middleware
  * [Juniper](https://github.com/graphql-rust/juniper) - Библиотека сервера GraphQL
  * [miketang84/sapper](https://github.com/miketang84/sapper) - Лёгкий веб-фреймворк на основе асинхронного hyper.
  * [Nickel](https://github.com/nickel-org/nickel.rs/) - вдохновлён [Express](https://expressjs.com/)
  * [plabayo/rama](https://github.com/plabayo/rama) - Модульный сервисный фреймворк для передачи и преобразования сетевых пакетов; им также можно определять отпечатки входящих клиентов
  * [poem-web/poem](https://github.com/poem-web/poem) - Функциональный и простой в использовании веб-фреймворк. [![CI](https://github.com/poem-web/poem/actions/workflows/ci.yml/badge.svg)](https://github.com/poem-web/poem/actions/workflows/ci.yml)
  * [Rustless](https://github.com/rustless/rustless) - Микрофреймворк для REST-подобного API, вдохновлённый [Grape](https://github.com/ruby-grape/grape) и [Hyper](https://github.com/hyperium/hyper)
  * [Salvo](https://github.com/salvo-rs/salvo) - простой в использовании веб-фреймворк на основе hyper и tokio. [![build build](https://github.com/salvo-rs/salvo/actions/workflows/release.yml/badge.svg)](https://github.com/salvo-rs/salvo/actions)
  * [Saphir](https://github.com/richerarc/saphir) - Прогрессивный веб-фреймворк с низкоуровневым управлением и без боли от этого.
  * [seanmonstar/warp](https://github.com/seanmonstar/warp) - Суперпростой композируемый фреймворк веб-сервера на скорости warp. [![crate](https://img.shields.io/crates/v/create-rust-app.svg)](https://crates.io/crates/warp)
  * [tiny-http](https://github.com/tiny-http/tiny-http) - Библиотека низкоуровневого HTTP-сервера
  * [tomaka/rouille](https://github.com/tomaka/rouille) - Веб-фреймворк
  * [Zino](https://github.com/zino-rs/zino) - Фреймворк следующего поколения для композируемых приложений
* Разное
  * [cargonauts](https://github.com/cargonauts-rs/cargonauts) - Веб-фреймворк для создания поддерживаемых и хорошо структурированных веб-приложений.
  * [endoze/axum-frontend](https://github.com/endoze/axum-frontend) [[axum-frontend](https://crates.io/crates/axum-frontend)] - Раздача фронтенда Vite из axum: встройте собранную SPA в бинарник, раздавайте её из каталога или настройте reverse-proxy к dev-серверу [![CI](https://github.com/endoze/axum-frontend/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/endoze/axum-frontend/actions/workflows/ci.yml)
  * [endoze/axum-rails-cookie](https://github.com/endoze/axum-rails-cookie) [[axum-rails-cookie](https://crates.io/crates/axum-rails-cookie)] - Извлечение и расшифровка сессионных cookie Rails в приложениях на axum [![CI](https://github.com/endoze/axum-rails-cookie/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/endoze/axum-rails-cookie/actions/workflows/ci.yml)
  * [Goldziher/spikard](https://github.com/Goldziher/spikard) [[spikard](https://crates.io/crates/spikard)] - Многоязычный веб-набор инструментов с ядром на Rust и привязками для Python, TypeScript, Ruby и PHP.
  * [hominee/dyer](https://github.com/hominee/dyer) [[dyer](https://crates.io/crates/dyer)] - dyer создан для надёжных, гибких и быстрых служб, построенных на модели «запрос — ответ», включая обработку данных, веб-краулинг и т. п., и предоставляет удобные, гибкие и полные возможности без ущерба для скорости.
  * [pwoolcoc/soup](https://gitlab.com/pwoolcoc/soup) [[soup](https://crates.io/crates/soup)] - Библиотека, похожая на BeautifulSoup в Python, для быстрого и простого редактирования и запросов к HTML-документам. [![Build Status](https://gitlab.com/pwoolcoc/soup/badges/master/pipeline.svg)](https://gitlab.com/pwoolcoc/soup/badges/master/pipeline.svg)
  * [pyrossh/rust-embed](https://pyrossh.dev/repos/rust-embed) [[rust-embed](https://crates.io/crates/rust-embed)] - Макрос для встраивания статических ресурсов в бинарник на Rust
  * [rust-scraper/scraper](https://github.com/rust-scraper/scraper) [[scraper](https://crates.io/crates/scraper)] - Разбор и запросы к HTML с помощью CSS-селекторов. [![Build Status](https://github.com/rust-scraper/scraper/actions/workflows/test.yml/badge.svg?branch=master)](https://github.com/rust-scraper/scraper/actions)
  * [serenity-rs/serenity](https://github.com/serenity-rs/serenity) [[serenity](https://crates.io/crates/serenity)] - Библиотека для Discord API
  * [softprops/openapi](https://github.com/softprops/openapi) - Библиотека для обработки файлов спецификации OpenAPI
  * [spider-rs/spider](https://github.com/spider-rs/spider) [[spider](https://crates.io/crates/spider)] - Параллельный веб-краулер и скрейпер, передающий страницы по мере получения и выполняющий JavaScript только на тех страницах, где это нужно [![Rust](https://github.com/spider-rs/spider/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/spider-rs/spider/actions/workflows/rust.yml)
  * [svix/svix-webhooks](https://github.com/svix/svix-webhooks) [[svix](https://crates.io/crates/svix)] - Библиотека для отправки вебхуков и проверки подписей.
  * [tbot](https://gitlab.com/SnejUgal/tbot) [[tbot](https://crates.io/crates/tbot)] - Легко создавайте крутых Telegram-ботов [![pipeline status](https://gitlab.com/SnejUgal/tbot/badges/master/pipeline.svg)](https://gitlab.com/SnejUgal/tbot/-/commits/master)
  * [teloxide/teloxide](https://github.com/teloxide/teloxide/) - Изящный фреймворк для Telegram-ботов [![Build Status](https://github.com/teloxide/teloxide/actions/workflows/ci.yml/badge.svg)](https://github.com/teloxide/teloxide/actions)
  * [thepartly/reflectapi](https://github.com/thepartly/reflectapi) [[reflectapi](https://crates.io/crates/reflectapi)] - Описание веб-API в виде обычных функций Rust и генерация типизированных клиентов для TypeScript, Python и Rust, включая типизированные потоки [![CI](https://github.com/thepartly/reflectapi/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/thepartly/reflectapi/actions/workflows/ci.yaml)
  * [tu6ge/valitron](https://github.com/tu6ge/valitron) [[valitron](https://crates.io/crates/valitron)] - Эргономичный, функциональный и настраиваемый валидатор
  * [utkarshkukreti/select.rs](https://github.com/utkarshkukreti/select.rs) [[select](https://crates.io/crates/select)] - Библиотека для извлечения полезных данных из HTML-документов, подходящая для веб-скрейпинга.
  * [Utoipa](https://github.com/juhaku/utoipa) - Простая, быстрая, реализуемая через код и генерируемая на этапе компиляции документация OpenAPI [![crates.io](https://img.shields.io/crates/v/utoipa.svg?label=crates.io&color=orange&logo=rust)](https://crates.io/crates/utoipa) [![Utoipa build](https://github.com/juhaku/utoipa/actions/workflows/build.yaml/badge.svg)](https://github.com/juhaku/utoipa/actions/workflows/build.yaml)
  * [Utoipauto](https://github.com/ProbablyClem/utoipauto) - Макросы Rust для автоматического добавления Paths/Schemas в Utoipa [![crates.io](https://img.shields.io/crates/v/utoipauto.svg?label=crates.io&color=orange&logo=rust)](https://crates.io/crates/utoipauto)
  * [xberg-io/crawlberg](https://github.com/xberg-io/crawlberg) [[crawlberg](https://crates.io/crates/crawlberg)] - Высокопроизводительный движок веб-краулинга и скрейпинга с преобразованием HTML в Markdown, резервным режимом headless Chrome и привязками для 11 языков.
* Обратный прокси
  * [sozu-proxy/sozu](https://github.com/sozu-proxy/sozu) [[sozu](https://crates.io/crates/sozu)] - Обратный HTTP-прокси. [![CI](https://github.com/sozu-proxy/sozu/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sozu-proxy/sozu/actions/workflows/ci.yml)
* Генераторы статических сайтов
  * [cobalt-org/cobalt.rs](https://github.com/cobalt-org/cobalt.rs) - Генератор статических сайтов [![Build Status](https://dev.azure.com/cobalt-org/cobalt-org/_apis/build/status/cobalt.rs?branchName=master)](https://dev.azure.com/cobalt-org/cobalt-org/_build?definitionId=2)
  * [FuGangqiang/mdblog.rs](https://github.com/FuGangqiang/mdblog.rs) [[mdblog](https://crates.io/crates/mdblog)] - Генератор статических сайтов из файлов Markdown.
  * [getzola/zola](https://github.com/getzola/zola) [[zola](https://www.getzola.org/)] - Генератор статических сайтов с жёсткими правилами и всем необходимым из коробки. [![Build Status](https://dev.azure.com/getzola/zola/_apis/build/status/getzola.zola?branchName=master)](https://dev.azure.com/getzola/zola/_build)
  * [grego/blades](https://github.com/grego/blades) [[blades](https://www.getblades.org/)] - Молниеносно быстрый и предельно простой генератор статических сайтов.
  * [leven-the-blog/leven](https://github.com/leven-the-blog/leven) [[leven](https://crates.io/crates/leven)] - Простой параллельный генератор блогов.
  * [rochacbruno/marmite](https://github.com/rochacbruno/marmite/) [[Marmite](https://marmite.blog/)] - Генератор блогов без настройки
  * [zensical/zensical](https://github.com/zensical/zensical) - Современный генератор статических сайтов от команды Material for MkDocs [![Build](https://github.com/zensical/zensical/actions/workflows/build.yml/badge.svg?branch=master)](https://github.com/zensical/zensical/actions/workflows/build.yml)
* [WebSocket](https://datatracker.ietf.org/doc/rfc6455/)
  * [c410-f3r/wtx](https://github.com/c410-f3r/wtx) - Клиент и сервер с поддержкой шифрования.
  * [housleyjk/ws-rs](https://github.com/housleyjk/ws-rs) - лёгкие событийно-ориентированные WebSockets
  * [iddm/urlshortener-rs](https://github.com/iddm/urlshortener-rs) - Очень простая библиотека для сокращения URL. [![CI](https://github.com/iddm/urlshortener-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/iddm/urlshortener-rs/actions/workflows/ci.yml) [![Crates badge](https://img.shields.io/crates/v/urlshortener.svg)](https://crates.io/crates/urlshortener)
  * [ratchet](https://github.com/graphform/ratchet) [[ratchet_rs](https://crates.io/crates/ratchet_rs)] - Ratchet — быстрая, лёгкая и полностью асинхронная реализация протокола WebSocket с поддержкой расширений и Deflate.
  * [rerun-io/ewebsock](https://github.com/rerun-io/ewebsock) [[ewebsock](https://crates.io/crates/ewebsock)] - Простая библиотека WebSocket для Rust, компилирующаяся как в нативный, так и в веб-код (WASM). Поддерживает отправку и получение текстовых и бинарных сообщений с API, удобным для асинхронного кода. [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)
  * [rust-websocket](https://github.com/websockets-rs/rust-websocket) - Фреймворк для работы с соединениями WebSocket (как клиентами, так и серверами)
  * [snapview/tungstenite-rs](https://github.com/snapview/tungstenite-rs) - Лёгкая потоковая реализация WebSocket.
  * [vi/websocat](https://github.com/vi/websocat) - CLI для взаимодействия с WebSockets, сочетающий возможности Netcat, Curl и Socat.

## Реестры

Реестр позволяет публиковать ваши библиотеки Rust в виде пакетов crate и делиться ими с другими — как публично, так и приватно.

* [cenotelie/cratery](https://github.com/cenotelie/cratery) - Лёгкий приватный реестр cargo «с батарейками в комплекте», созданный для организаций, с функциями, подобными [docs.rs](https://docs.rs) и [deps.rs](https://deps.rs). [![CI](https://github.com/cenotelie/cratery/actions/workflows/ci.yml/badge.svg)](https://github.com/cenotelie/cratery/actions/workflows/ci.yml)
* [Cloudsmith :heavy_dollar_sign:](https://cloudsmith.com/product/formats/cargo-registry) - Полностью управляемый SaaS для работы с пакетами с первоклассной поддержкой публичных и приватных реестров Cargo/Rust (и многих других). Бесплатен для проектов с открытым исходным кодом.
* [Crates](https://crates.io) - Официальный публичный реестр для Rust/Cargo.
* [Depot Packages :heavy_dollar_sign:](https://depot.dev/docs/packages/cargo) - Управляемый разреженный (sparse) реестр Cargo для приватных crate со встроенным кэшем crates.io.
* [getnora-io/nora](https://github.com/getnora-io/nora) - Лёгкий реестр артефактов, представляющий собой один бинарный файл, с поддержкой форматов Docker, Maven, npm, PyPI, Cargo, Go и необработанных (raw) данных. Апстрим-прокси с кэшированием и режимом изолированной сети (air-gap).
* [RepoFlow :heavy_dollar_sign:](https://www.repoflow.io) - Простая и современная платформа для репозиториев, которая может размещать репозитории crate на Rust и проксировать crates.io. Также поддерживает другие типы пакетов, такие как Docker, PyPI, Maven, npm и RubyGems. Доступна как облачный сервис или для самостоятельного развёртывания.
* [w4/chartered](https://github.com/w4/chartered) - Приватный аутентифицируемый реестр Cargo с разграничением прав доступа [![CI](https://github.com/w4/chartered/actions/workflows/ci.yml/badge.svg)](https://github.com/w4/chartered/actions/workflows/ci.yml)

## Ресурсы

* [A Brief History of Rust. Part 1](https://medium.com/rustaceans/make-it-mandatory-a-brief-history-of-rust-part-1-805459c60c6b) - От стремления разработчика к стабильности программного обеспечения до проекта, который едва не подорвал своего создателя. [Part 2](https://medium.com/rustaceans/make-it-mandatory-a-brief-history-of-rust-part-2-981d61451aa5). [Part 3](https://medium.com/rustaceans/make-it-mandatory-a-brief-history-of-rust-part-2-b8c0f7a7e781?sk=c0e7fe5fde11a62edc23f284f125aa18).
* [ANSSI-FR/rust-guide](https://github.com/ANSSI-FR/rust-guide) - Рекомендации французского агентства по кибербезопасности (ANSSI) по разработке безопасных приложений на Rust, с генерируемым контрольным списком
* Искусство
  * [🦀 Free Ferris Pack 🦀](https://github.com/MariaLetta/free-ferris-pack) - Набор из 50+ бесплатных иллюстраций Ferris с разными эмоциями, позами и ситуациями в форматах PNG и SVG под лицензией CC0
* Бенчмарки
  * [c410-f3r/wtx-bench](https://github.com/c410-f3r/wtx-bench) - Веб-бенчмарки
  * [TeXitoi/benchmarksgame-rs](https://github.com/TeXitoi/benchmarksgame-rs) - Реализации для [The Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/)
* Доклады и презентации
  * [Learning systems programming with Rust](https://speakerdeck.com/jvns/learning-systems-programming-with-rust) - Докладчик: [Julia Evans](https://x.com/b0rk) @ Rustconf 2016.
  * [Rust: Hack Without Fear!](https://www.youtube.com/watch?v=lO1z-7cuRYI) - Докладчик: [Nicholas Matsakis](https://github.com/nikomatsakis) @ C++Now 2018
  * [Shipping a Solid Rust Crate](https://www.youtube.com/watch?v=t4CyEKb-ywA) - Докладчик: [Michael Gattozzi](https://github.com/mgattozzi) @ RustConf 2017
* Обучение
  * [100 Exercises To Learn Rust](https://rust-exercises.com) - Изучайте Rust с помощью 100 практических упражнений, охватывающих синтаксис, типы и многое другое
  * [An Introduction to Programming using entity-component-systems and existence-based processing in Rust](https://root-11.github.io/intro-book/) - Книга Bjorn Madsen
  * [Aquascope](https://github.com/cognitive-engineering-lab/aquascope) - Интерактивная визуализация Rust на этапе компиляции и во время выполнения
  * [Awesome Rust Streaming](https://github.com/jamesmunns/awesome-rust-streaming) - Список трансляций, создаваемый сообществом.
  * [awesome-rust-mentors](https://rustbeginners.github.io/awesome-rust-mentors/) - Список полезных наставников, готовых брать подопечных и обучать их Rust и программированию.
  * [CIS 198: Rust Programming](http://cis198-2016s.github.io/schedule/) - Курс по программированию на Rust от кафедры компьютерных наук Пенсильванского университета
  * [Coddy Rust Course](https://coddy.tech/landing/rust) - Интерактивный курс по Rust в браузере с 200+ уроками и заданиями по программированию — от основ до трейтов и обобщённых типов
  * [CodeCrafters.io](https://app.codecrafters.io/tracks/rust) - Соберите свой собственный Redis, Git, Docker или SQLite
  * [Comprehensive Rust 🦀](https://google.github.io/comprehensive-rust/) - 3-дневный курс по основам Rust и однодневные курсы по Android, Bare-metal Rust и конкурентности. Доступен на английском, [бразильском португальском](https://google.github.io/comprehensive-rust/pt-BR/) и [корейском](https://google.github.io/comprehensive-rust/ko/).
  * [Easy Rust](https://github.com/Dhghomon/easy_rust) - Изучайте Rust на простом английском.
  * [Embedded Software with Rust](https://www.manning.com/books/embedded-software-with-rust) - Практическое введение в разработку прошивок: быстрых, эффективных и куда более безопасных, чем традиционное встроенное программное обеспечение на C или C++.
  * [exercism.org](https://exercism.org/tracks/rust) - упражнения по программированию, которые помогут освоить новые концепции в Rust.
  * [Hands-on Rust](https://pragprog.com/titles/hwrust/hands-on-rust/) - Практическое руководство по изучению Rust через создание игр — автор [Herbert Wolverson](https://github.com/thebracket/) (платно)
  * [How to Avoid Fighting Rust Borrow Checker](https://qouteall.fun/qouteall-blog/2025/How%20to%20Avoid%20Fighting%20Rust%20Borrow%20Checker) - Руководство о том, как работает заимствование в Rust и как избегать ошибок заимствования — автор [Qouteall](https://github.com/qouteall)
  * [Idiomatic Rust](https://github.com/mre/idiomatic-rust) - Рецензируемая подборка статей, докладов и репозиториев, обучающих идиоматичному Rust.
  * [LabEx Rust Skill Tree](https://labex.io/skilltrees/rust) - Структурированный путь изучения Rust с практическими лабораторными работами, рассчитанный на новичков, чтобы освоить Rust шаг за шагом.
  * [Learn Rust 101](https://rust-lang.guide/) - Руководство, которое поможет вам на пути к тому, чтобы стать Rustacean (разработчиком на Rust)
  * [Learn Rust by 500 lines code](https://github.com/cuppar/rtd) - Изучите Rust на 500 строках кода и создайте Todo-приложение для CLI с нуля.
  * [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) - углублённое изучение правил управления памятью в Rust через реализацию нескольких типов структур списка.
  * [Little Book of Rust Books](https://lborb.github.io/book/) - Отобранный список книг и практических руководств по Rust.
  * [Programming Community Curated Resources for Learning Rust](https://hackr.io/tutorials/learn-rust) - Список рекомендуемых ресурсов, выбранных голосованием сообщества программистов.
  * [Refactoring to Rust](https://www.manning.com/books/refactoring-to-rust) - Книга, знакомящая с языком Rust.
  * [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - коллекция запускаемых примеров, иллюстрирующих различные концепции Rust и стандартные библиотеки.
  * [Rust Cookbook](https://rust-lang-nursery.github.io/rust-cookbook/) - Коллекция простых примеров, демонстрирующих хорошие практики решения типичных задач программирования с использованием crate экосистемы Rust.
  * [Rust Flashcards](https://github.com/ad-si/Coding-Flashcards/tree/main/rust) - Более 550 карточек для изучения Rust с основ.
  * [Rust for professionals](https://overexact.com/rust-for-professionals/) - Краткое введение в Rust для опытных разработчиков.
  * [Rust Gym](https://github.com/warycat/rustgym) - Большая коллекция задач по собеседованиям, решённых на Rust.
  * [Rust in Action](https://www.manning.com/books/rust-in-action) - Практическое руководство по системному программированию на Rust — автор [Tim McNamara](https://github.com/timClicks) (платно)
  * [Rust in Motion](https://www.manning.com/livevideo/rust-in-motion?a_aid=cnichols&a_bid=6a993c2e) - Видеосерия [Carol Nichols](https://github.com/carols10cents) и [Jake Goulding](https://github.com/shepmaster) (платно)
  * [Rust Language Cheat Sheet](https://cheats.rs/) - Шпаргалка по языку Rust
  * [Rust Memory Container Cheat-sheet](https://github.com/usagi/rust-memory-container-cs) - Интерактивная наглядная шпаргалка по умным указателям Rust, внутренней изменяемости и потокобезопасным контейнерам памяти с многоязычным экспортом в SVG/PNG/WebP/PPTX [![CI](https://github.com/usagi/rust-memory-container-cs/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/usagi/rust-memory-container-cs/actions/workflows/ci.yml)
  * [Rust Tiếng Việt](https://rust-tieng-viet.github.io/) - Изучайте Rust на вьетнамском.
  * [rust-how-do-i-start](https://github.com/jondot/rust-how-do-i-start) - Репозиторий, посвящённый ответу на вопрос: «Ну, Rust. Как мне *начать*?». Тщательно отобранные ресурсы и маршрут обучения только для новичков.
  * [rust-learning](https://github.com/ctjhoa/rust-learning) - Коллекция полезных ресурсов для изучения Rust
  * [Rustfinity](https://www.rustfinity.com) - Интерактивная платформа для отработки навыков Rust с помощью практических упражнений и испытаний
  * [Rustlings](https://github.com/rust-lang/rustlings) - небольшие упражнения, чтобы привыкнуть к чтению и написанию кода на Rust
  * [Rusty CS](https://github.com/AbdesamedBendjeddou/Rusty-CS) - Курс компьютерных наук, помогающий отрабатывать полученные академические знания на Rust
  * [stdx](https://github.com/brson/stdx) - Сначала изучите эти crate как расширение std
  * [Tour of Rust](https://tourofrust.com) - Интерактивное пошаговое руководство по возможностям языка программирования Rust.
  * [xtraszone Rust Weekend Course](https://xtraszone.com/courses/rust/) - Платный курс-введение по Rust в выходном формате для опытных программистов, изучающих Rust в качестве второго языка. (платно)
* Производительность
  * [How to avoid bounds checks in Rust (without unsafe!)](https://shnatsel.medium.com/how-to-avoid-bounds-checks-in-rust-without-unsafe-f65e618b4c1e) - Всё, что нужно знать об оптимизации проверок границ
  * [Performance of Rust language](https://raw.githubusercontent.com/yugr/rust-slides/main/EN.pdf) - Обзор ориентированных на производительность возможностей языка Rust
  * [The Rust Performance Book](https://nnethercote.github.io/perf-book/) - Советы по оптимизации программ на Rust
* Подкасты
  * [New Rustacean](https://newrustacean.com) - Подкаст об изучении Rust
  * [Rustacean Station](https://rustacean-station.org/) - Сообщественный проект по созданию подкаст-контента о Rust
* [Rust Design Patterns](https://github.com/rust-unofficial/patterns) - Каталог паттернов, антипаттернов и идиом Rust
* [Rust Guidelines](http://aturon.github.io/) - Блог-посты Aaron Turon о Rust
* [Rust Security Handbook](https://github.com/yevh/rust-security-handbook) - Руководство из 10 глав о написании действительно безопасного кода на Rust: типобезопасность, защита от паник и многое другое.
* [Rust Servers, Services and Apps - MEAP](https://www.manning.com/books/rust-servers-services-and-apps) - Создавайте бэкенд-серверы, сервисы и фронтенды на Rust, чтобы получать быстрые, надёжные и сопровождаемые приложения.
* [Rust Subreddit](https://www.reddit.com/r/rust/) - Сабреддит (форум), где публикуются и обсуждаются вопросы, статьи и ресурсы, связанные с Rust
* [RustBooks](https://github.com/sger/RustBooks) - список книг по Rust
* [RustCamp 2015 Talks](https://www.youtube.com/playlist?list=PLE7tQUdRKcybdIw61JpCoo89i4pWU5f_t) - Записанные доклады с RustCamp 2015
* [RustViz](https://github.com/rustviz/rustviz) - генерирует визуализации на основе простых программ на Rust, чтобы помочь лучше понять механизмы времени жизни и заимствования в Rust.
* [Watch Jon Gjengset Implement BitTorrent in Rust](https://www.youtube.com/watch?v=jf_ddGnum_4) - Реализация (части) клиента BitTorrent на Rust

## Лицензия

[![CC0](https://licensebuttons.net/p/zero/1.0/88x31.png)](https://creativecommons.org/publicdomain/zero/1.0/)
