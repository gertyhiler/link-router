# Link Router

**Рабочие ссылки автоматически открываются в рабочем профиле Chrome.** Link Router живёт в строке меню macOS и выбирает профиль Google Chrome для ссылок из почты, мессенджеров и других приложений. Правила можно менять в настройках или в TOML-файле.

[English](README.md) · [Установка](#установка) · [Настройка](#настройка) · [Как внести вклад](CONTRIBUTING.md)

## Как это работает

Рабочая ссылка открывается в `Profile 2` в Chrome. В настройках видно, какое правило сработало, какой профиль используется без совпадения и где проверить URL.

![Демо Link Router с рабочей ссылкой, выбранным профилем Chrome и настройками маршрутизации](docs/media/demo.gif)

[Смотреть или скачать MP4](docs/media/demo.mp4)

## Установка

Для Link Router нужны macOS и Google Chrome.

1. Скачай ZIP для своего Mac в [GitHub Releases](https://github.com/gertyhiler/link-router/releases). До первого релиза можно собрать приложение по инструкции ниже или скачать артефакт успешного [запуска CI](https://github.com/gertyhiler/link-router/actions/workflows/ci.yml), войдя в GitHub.
2. Распакуй архив, перемести **Link Router.app** в папку **Программы** и открой его.
3. Нажми **Make Default Browser** в настройках Link Router и подтверди выбор в macOS. Позже браузер по умолчанию можно поменять в системных настройках.

Чтобы снова открыть настройки, нажми значок цепочки в строке меню и выбери **Settings…**.

## Настройка

1. Открой `chrome://version` в нужном профиле Chrome. Последняя часть поля **Путь к профилю** — имя папки, которое надо указать в Link Router, например `Default` или `Profile 2`.
2. В настройках Link Router выбери профиль по умолчанию и добавь правила для остальных профилей.
3. Вставь ссылку в **Check URL**, чтобы проверить черновик. Чтобы применить правила, нажми **Save Rules**.

Link Router хранит правила в `~/Library/Application Support/Link Router/config.toml`. После ручной правки файла нажми **Reload**, чтобы обновить окно настроек. Пока пользовательского файла нет, встроенный конфиг открывает все ссылки в профиле `Default`.

Пример правила для `work.example` и его поддоменов:

```toml
[browser]
bundle_id = "com.google.Chrome"
default_profile_directory = "Default"

[[rules]]
profile_directory = "Profile 2"
domains = ["work.example"]
```

Link Router применяет первое подходящее правило, а если совпадений нет, использует профиль по умолчанию. [Полный пример конфигурации](config.example.toml)

| Поле | Что совпадает |
| --- | --- |
| `domains` | Домен и все его поддомены |
| `exact_hosts` | Полное имя хоста |
| `host_patterns` | `*` заменяет один или несколько символов в одном сегменте. Префикс `**.` допускает ноль или больше сегментов поддомена. |

При сравнении хостов регистр и завершающая точка игнорируются. Для международных доменов используй Punycode.

## Сборка и проверка

На macOS с установленным [Rustup](https://rustup.rs/):

```sh
make setup
make verify
make package package-check
```

ZIP появится в `output/`. Чтобы собрать для другой архитектуры, добавь соответствующий таргет в Rust и передай `TARGET=aarch64-apple-darwin` или `TARGET=x86_64-apple-darwin`. Сборки используют ad hoc подпись.

Проверить, куда попадёт конкретная ссылка, без запуска Chrome:

```sh
cargo run --locked -- --config config.example.toml check 'https://ca.test-work.example.net/'
```

[Как внести вклад](CONTRIBUTING.md) · [Проверки](docs/TESTING.md) · [Процесс выпуска](docs/workflows/change-delivery.md)

## Лицензия

[MIT](LICENSE). Лицензии включённых скиллов описаны в [уведомлениях о сторонних компонентах](THIRD_PARTY_NOTICES.md).
