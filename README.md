# «Легенда» на открытии зала: финальный босс курса геймдева

Финальный босс урока 204 курса геймдева школы BatSchool: «Легенда», собранная за этапы 14-30, должна собраться из чистого клона окном с `DefaultPlugins` и для браузера и пройти скрытые тесты репетиции. Условие в школе на странице урока «Финальный босс», этап «Этап 31. Релиз в GitHub CI».

В репозитории воркспейс из двух крейтов, как в `komet-template`:

| Крейт | Что это |
|---|---|
| `legenda` | код игры; в `src/` лежит стартер этапа 14, сюда кладёшь свой `src/` |
| `legenda-app` | окно «Легенды»: карта, герои, HUD, звук и шейдеры урока 171 |

и проверка в CI, `.github/workflows/grade.yml`.

## С чего начать

1. Замени `legenda/src/` своим `src/` из репетиции (этап 30 урока 203) целиком, вместе с `src/game/release.rs`.
2. `legenda/Cargo.toml`, корневые `Cargo.toml` и `Cargo.lock` не трогай и не запускай `cargo update`: грейдер собирает без сети на тех же зависимостях, что у раннера школы.
3. Закоммить и запушь.

## Как работать локально

Нужны Rust 1.97 и системные библиотеки Bevy. На Debian и Ubuntu это:

```sh
sudo apt install pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

```sh
cargo test -p legenda                                       # свои тесты крейта
cargo run -p legenda-app --features stage-28                # игра в окне
LEGENDA_SEED=2024 cargo run -p legenda-app --features stage-28
cargo build -p legenda-app --release --features stage-28    # то же, что ci_build
rustup target add wasm32-unknown-unknown
cargo build -p legenda-app --target wasm32-unknown-unknown --release --features stage-28   # то же, что ci_wasm
```

Флаги `legenda-app` накопительные: `stage-28` включает всё с этапа 15. Без `LEGENDA_SEED` сид мира 7. Шейдеры урока 171 идут без этапа: `cargo run -p legenda-app --example dissolve` и `--example outline`. Бэкенд случайности для браузера `legenda-app` включает сам (`getrandom` с фичей `wasm_js`). В браузере нет файлов, поэтому сохранение на `F5` там не запишется.

## Как проверяется

1. Привяжи свой репозиторий в школе: настройки, блок «Репозитории изделий», строка «Легенда», поле `владелец/репозиторий`, кнопка «Привязать». Владелец репозитория должен совпасть с твоим аккаунтом GitHub. Проверка в CI засчитывается с премиумом.
2. Каждый пуш запускает `.github/workflows/grade.yml`. Он вызывает общий workflow школы `bondiano/py-graders-ci` с `lang: rust-bevy`, тот гоняет образ `ghcr.io/bondiano/bevy-grader-legenda:31` на копии репозитория без сети и отправляет результат в школу. Зелёный прогон засчитывает этап и даёт ранг «хозяин зала». Повторить проверку без нового коммита можно кнопкой «Run workflow» на вкладке Actions.
3. Не меняй `grade.yml`: школа принимает отчёт только от общего workflow на опубликованном теге.

Строки отчёта по порядку:

- `ci_seed > legenda: ...`: `[dependencies]` в `legenda/Cargo.toml` байт в байт как у сида раннера, других таблиц зависимостей нет, у пакетов сида в `Cargo.lock` прежние версии и контрольные суммы;
- `legenda::stages$stage_30::...`: шесть скрытых тестов репетиции; они ложатся поверх `legenda/tests/stages/`, свои тесты держи в других файлах `legenda/tests/`;
- `ci_build > legenda-app: ...`: `cargo build -p legenda-app --release --features stage-28`;
- `ci_wasm > legenda-app: ...`: та же сборка для `wasm32-unknown-unknown`, в сообщении размер `.wasm`.

На тесты у грейдера 5 минут, на каждую сборку 10.

Тот же прогон можно сделать у себя. Образ собран для `linux/amd64` и весит около 1,8 ГБ при скачивании. Грейдер пишет в каталог проекта, поэтому дай ему копию:

```sh
work="$(mktemp -d)" && cp -R . "$work" && rm -rf "$work/.git" "$work/target" && chmod -R a+rwX "$work"
docker run --rm --network none --read-only --tmpfs /tmp \
  --cpus 4 --memory 4g --pids-limit 512 \
  -v "$work:/work" ghcr.io/bondiano/bevy-grader-legenda:31
```

Каждая строка вывода это одна проверка: `"passed": true` или `false` и сообщение.
