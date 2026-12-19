# Выпуск игры

## Подготовка

1. Измени package.version в Cargo.toml. Обнови версию в README и заголовке THIRD-PARTY.txt. Выполни cargo check для обновления Cargo.lock.
2. Добавь раздел с точным заголовком `## 0.3.5` в CHANGELOG.md, подставив новую версию. Скрипт берёт текст до следующего заголовка второго уровня.
3. Проверь лицензии и выполни `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` и `cargo test --locked`.
4. Закоммить изменения, отправь ветку и дождись зелёного CI. Публикуй тег только с проверенного коммита.

## Лицензии

THIRD-PARTY.txt содержит полные тексты уведомлений. Для сверки зависимостей установи cargo-license и выгрузи список вне репозитория.

```sh
cargo install cargo-license --locked
cargo license --json > dist-licenses.json
cargo tree --locked --target x86_64-pc-windows-msvc --prefix none
cargo tree --locked --target x86_64-unknown-linux-gnu --prefix none
```

Сопоставь имена и версии обоих деревьев со списком. Для новых или обновлённых пакетов
перенеси название, версию, SPDX, URL и полные LICENSE, COPYING и NOTICE из каталога
Cargo registry/src соответствующего пакета. Сохрани копирайты. Удали временный dist-licenses.json.
Отдельно сверь assets/*.txt, assets/sfx/CREDITS.txt и происхождение PNG в assets/tex.

## Локальная проверка

Python 3.11+ и Rust stable. После `cargo build --release --locked` на Windows выполни
`python scripts/package.py Win64 --tag v0.3.5`, на Linux — `python3 scripts/package.py Linux64 --tag v0.3.5`.
При нестандартной папке сборки укажи --bin-dir. Проверь dist/notes.md и архив в dist/.
Несоответствие тега версии останавливает упаковку.

## Публикация

Подставь версию из Cargo.toml. Отправляй только новый тег, чтобы не опубликовать другие локальные теги.

```sh
git tag v0.3.5
git push origin v0.3.5
```

Дождись Actions → Release. Windows обязателен, Linux опционален. При ошибке Linux проверь
журнал Package Linux64. Публикация использует только готовые архивы. Право contents: write есть
только у задания publish. Скачай ZIP с Releases, проверь файлы и запусти игру из чистой папки.
Проверь звук, F3/F4, продолжение и сохранение в тестовом профиле. Для Linux проверь право запуска
после распаковки tar.gz. Папки dist и builds не добавляй в Git.
