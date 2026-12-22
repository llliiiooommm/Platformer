<a name="top"></a>

# Deep Night / Глубокая ночь

[English](#english) · [Русский](#русский)

![Main menu](docs/menu.png)

---

## English

[Русский](#русский) · [Top](#top)

**Deep Night** is a pixel-art 2D side-scrolling action-platformer written in Rust with Macroquad. Explore the moonlit forest, collect keys, open sealed gates and free the moon from the Moon Keeper.

![Gameplay](docs/game.png)

### Features

[Русский: Возможности](#возможности) · [↑ English](#english)

- Eight connected rooms in three visual zones: Moonwood, Frost Ridge and Amethyst Grotto.
- Pixel-art graphics loaded from the supplied `Deep-Night/Player.png` and `Deep-Night/Tiles-and-Enemies.png` atlases.
- Player animation cycles for running, jumping, pushing and dashing.
- Movement, acceleration, gravity, wall/floor collision, coyote time, jump buffering and variable jump height.
- Gold moon keys, locked gates, healing pumpkins, spikes, pits and checkpoints.
- Push attack instead of a sword attack, matching the available `Push Cycle` animation.
- Push enemies away and reflect incoming projectiles with `J` or left mouse button.
- Optional ordinary encounters and a final Moon Keeper encounter with telegraphed attacks.
- Main menu, Continue, pause, settings, credits, victory and death screens.
- English/Russian localization, fullscreen option, master/music/effects volume controls.
- Versioned profile stored outside the repository in `${XDG_DATA_HOME:-$HOME/.local/share}/deep-night/v1`.
- Procedural PCM sound effects and an atmospheric music loop.

### Controls

[Русский: Управление](#управление) · [↑ English](#english)

| Action | Keys |
|---|---|
| Move left/right | `A` / `D` or arrow keys |
| Jump | `W`, `Space` or `Up` |
| Fast fall | `S` or `Down` |
| Push / reflect | `J` or left mouse button |
| Dash | `K` or `Left Shift` / `Right Shift` |
| Open a gate / confirm | `E` or `Enter` |
| Pause / back | `Escape` |
| Change language in the main menu | `L` |
| Navigate menus | `W/S`, arrow keys; adjust with `A/D` or left/right |

On Linux, the game also maps physical key positions, so the following Russian-layout keys work without switching layouts: `Ф/В/Ц/Ы/У/О/Л/Д` correspond to `A/D/W/S/E/J/K/L`.

### Gameplay loop

[Русский: Игровой цикл](#игровой-цикл) · [↑ English](#english)

1. Start **New Game**.
2. Move through the room and collect every gold moon key.
3. Heal at glowing pumpkins when necessary.
4. Reach the right-hand gate and press `E`.
5. The next room is saved automatically and starts with restored health.
6. In the final room, use Push to hit the Moon Keeper and reflect projectiles.
7. After victory, the Continue entry is cleared; New Game starts a fresh run.

### Build and run

[Русский: Сборка и запуск](#сборка-и-запуск) · [↑ English](#english)

Requirements: Linux x86_64, Rust stable with Cargo, OpenGL, X11/XWayland and ALSA development/runtime libraries.

Build and launch the application with one command from the repository root:

```bash
./deep_night
```

The Bash launcher uses `cargo run --release --locked --bin deep_night`. Cargo rebuilds only what changed. The first build may need network access. If the executable bit was lost when unpacking, run `chmod +x deep_night` once.

To play without Cargo, run the compiled Linux executable (default output path):

```bash
./target/release/deep_night
```

The executable embeds both sprite sheets and the font. You can copy it to another directory and run it as `./deep_night` without the source tree. The Linux runtime libraries and graphical session are still required.

Build without launching:

```bash
cargo build --release --locked --bin deep_night
```

For Debian/Ubuntu-like systems, the usual native dependencies are:

```bash
sudo apt install build-essential libasound2-dev libx11-6 libxi6 libgl1
```

Run the automated checks:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo build --locked
cargo build --release --locked
```

### Project structure

[Русский: Структура проекта](#структура-проекта) · [↑ English](#english)

```text
Platformer/
├── Deep-Night/              # supplied runtime sprite atlases
│   ├── Player.png
│   └── Tiles-and-Enemies.png
├── src/
│   ├── main.rs              # application, scenes, input and UI
│   ├── game.rs              # physics, rooms, keys, AI and combat
│   ├── art.rs               # atlas loading, color-key and pixel rendering
│   ├── audio.rs             # generated PCM effects and music
│   ├── profile.rs           # safe versioned user profile
│   ├── strings.rs           # English/Russian localization
│   └── lib.rs               # pure rules and unit-test helpers
├── tests/route.rs           # collision, combat and full simulated route tests
├── vendor/miniquad/         # local Miniquad patch for physical Linux keys
├── assets/                  # DejaVu Serif and its license notice
├── docs/                    # current menu and gameplay screenshots
├── Cargo.toml / Cargo.lock
├── deep_night                # one-command release build and launcher
├── LICENSE
└── README.md                # this bilingual document
```

### Keyboard implementation note

[Русский: Реализация клавиатуры](#реализация-клавиатуры) · [↑ English](#english)

Macroquad normally receives layout-dependent keysyms on Linux. The project vendors Miniquad 0.4.11 and maps the eight game keys by Linux physical/evdev position before keysym translation. This keeps `A/D/W/S/E/J/K/L` functional when the desktop is using a Russian keyboard layout. The patch is limited to Linux input mapping, Android display replacement is compiled only on Android, and the X11 clipboard buffer uses `Mutex<String>` instead of `static mut`.

### Testing status

[Русский: Статус тестирования](#статус-тестирования) · [↑ English](#english)

- `cargo fmt --all -- --check`: PASS.
- Clippy with `-D warnings`: PASS.
- 24 automated tests: PASS — collision, movement, jump timing, cooldowns, damage, AI, profile I/O, localization, atlas loading, keyboard aliases, key collection, gates, fast fall, projectile reflection and route progression.
- Debug and Release builds: PASS.
- Release window launch and normal exit: PASS.
- Automated route: PASS — all eight rooms and victory reached by simulation.
- Full manual playthrough and audio listening: not verified.

### Assets and licensing

[Русский: Ассеты и лицензии](#ассеты-и-лицензии) · [↑ English](#english)

`Deep-Night/Player.png` and `Deep-Night/Tiles-and-Enemies.png` come from [Deep Night - 8x8 Platformer Assets Tileset](https://v3x3d.itch.io/deep-night?download) by **VEXED**. The itch.io page identifies the pack as **CC0, Free**. Their original files are not modified; the runtime removes the source `#1B1919` background from an in-memory copy and uses nearest-neighbor crops. Keep the source link and author credit when redistributing the project.

DejaVu Serif is bundled for English/Russian UI with its license notice at [DejaVu Serif](assets/LICENSES/LICENSE). Project source code is under the [MIT license](LICENSE). Vendored Miniquad retains [MIT](vendor/miniquad/LICENSE-MIT) and [Apache 2.0](vendor/miniquad/LICENSE-APACHE).

### Known limitations

[Русский: Известные ограничения](#известные-ограничения) · [↑ English](#english)

- The supplied sprite atlases do not contain a sword attack, so the combat action is implemented as a Push Cycle attack.
- The full manual test plan, FPS measurement, ten-minute soak test and audio listening test remain to be performed by a human tester.
- The asset page is identified as CC0; retain the source URL and VEXED credit in future distributions.

---

## Русский

[English](#english) · [В начало](#top)

**«Глубокая ночь»** — пиксельный 2D action-platformer с видом сбоку на Rust и Macroquad. Исследуйте лунный лес, собирайте ключи, открывайте решётки и освободите луну от Хранителя луны.

![Игровой процесс](docs/game.png)

### Возможности

[English: Features](#features) · [↑ Русский](#русский)

- Восемь связанных комнат в трёх зонах: Лунный лес, Ледяной хребет и Аметистовый грот.
- Пиксельная графика из предоставленных атласов `Deep-Night/Player.png` и `Deep-Night/Tiles-and-Enemies.png`.
- Циклы анимации героя: бег, прыжок, толчок и рывок.
- Движение, ускорение, гравитация, коллизии пола и стен, coyote time, jump buffer и переменная высота прыжка.
- Золотые лунные ключи, решётки, лечебные тыквы, шипы, ямы и контрольные точки.
- Толчок вместо атаки мечом — в соответствии с доступной анимацией `Push Cycle`.
- Толчок отбрасывает врагов и отражает летящие снаряды.
- Обычные встречи можно обходить; в финале нужно победить Хранителя луны с телеграфируемыми атаками.
- Главное меню, Continue, пауза, настройки, титры, победа и смерть.
- Локализация RU/EN, полноэкранный режим, настройки общей громкости, музыки и эффектов.
- Версионируемый профиль вне репозитория: `${XDG_DATA_HOME:-$HOME/.local/share}/deep-night/v1`.
- Процедурные PCM-эффекты и атмосферная музыкальная петля.

### Управление

[English: Controls](#controls) · [↑ Русский](#русский)

| Действие | Клавиши |
|---|---|
| Движение влево/вправо | `A` / `D` или стрелки |
| Прыжок | `W`, `Space` или `↑` |
| Быстрое падение | `S` или `↓` |
| Толчок / отражение | `J` или левая кнопка мыши |
| Рывок | `K` или `Left Shift` / `Right Shift` |
| Открыть решётку / подтвердить | `E` или `Enter` |
| Пауза / назад | `Escape` |
| Смена языка в главном меню | `L` |
| Навигация в меню | `W/S`, стрелки; изменение через `A/D` или ←/→ |

На Linux добавлено физическое сопоставление клавиш, поэтому русская раскладка также работает без переключения языка: `Ф/В/Ц/Ы/У/О/Л/Д` соответствуют `A/D/W/S/E/J/K/L`.

### Игровой цикл

[English: Gameplay loop](#gameplay-loop) · [↑ Русский](#русский)

1. Выберите **Новая игра**.
2. Пройдите комнату и соберите все золотые лунные ключи.
3. При необходимости восстановите здоровье у светящихся тыкв.
4. Дойдите до решётки справа и нажмите `E`.
5. Следующая комната сохранится автоматически, здоровье восстановится.
6. В финальной комнате используйте толчок против Хранителя луны и отражайте снаряды.
7. После победы пункт Continue очищается; новая игра начинает прохождение заново.

### Сборка и запуск

[English: Build and run](#build-and-run) · [↑ Русский](#русский)

Требования: Linux x86_64, стабильный Rust с Cargo, OpenGL, X11/XWayland и ALSA.

Соберите и запустите приложение одной командой из корня репозитория:

```bash
./deep_night
```

Скрипт Bash вызывает `cargo run --release --locked --bin deep_night`. Cargo пересобирает только то, что изменилось. При первой сборке может понадобиться интернет. Если после распаковки нет прав на запуск, один раз выполните `chmod +x deep_night`.

Чтобы играть без Cargo, запустите готовый исполняемый файл Linux (путь по умолчанию):

```bash
./target/release/deep_night
```

Спрайты и шрифт встроены в исполняемый файл. Его можно скопировать в другую папку и запускать там командой `./deep_night` без исходников. Системные библиотеки Linux и графический сеанс по-прежнему нужны.

Только собрать приложение без запуска:

```bash
cargo build --release --locked --bin deep_night
```

Для систем Debian/Ubuntu обычно нужны:

```bash
sudo apt install build-essential libasound2-dev libx11-6 libxi6 libgl1
```

Автоматические проверки:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo build --locked
cargo build --release --locked
```

### Структура проекта

[English: Project structure](#project-structure) · [↑ Русский](#русский)

```text
Platformer/
├── Deep-Night/              # предоставленные атласы спрайтов
│   ├── Player.png
│   └── Tiles-and-Enemies.png
├── src/
│   ├── main.rs              # приложение, сцены, ввод и UI
│   ├── game.rs              # физика, комнаты, ключи, AI и бой
│   ├── art.rs               # загрузка атласов и пиксельный рендер
│   ├── audio.rs             # процедурный звук и музыка
│   ├── profile.rs           # безопасный профиль пользователя
│   ├── strings.rs           # локализация RU/EN
│   └── lib.rs               # чистые правила и unit-тесты
├── tests/route.rs           # тесты коллизий, боя и полного маршрута
├── vendor/miniquad/         # локальная правка физических Linux-клавиш
├── assets/                  # DejaVu Serif и уведомление о лицензии
├── docs/                    # актуальные скриншоты меню и игры
├── Cargo.toml / Cargo.lock
├── deep_night                # сборка Release и запуск одной командой
├── LICENSE
└── README.md                # этот двуязычный документ
```

### Реализация клавиатуры

[English: Keyboard implementation note](#keyboard-implementation-note) · [↑ Русский](#русский)

Обычно Macroquad получает в Linux клавиши с учётом текущей раскладки. Проект использует локальную копию Miniquad 0.4.11 и сопоставляет восемь игровых клавиш по физической позиции Linux/evdev до преобразования keysym. Поэтому `A/D/W/S/E/J/K/L` работают и при русской раскладке. Правка ограничена вводом Linux; Android-замена дисплея компилируется только на Android, а буфер обмена X11 использует `Mutex<String>` вместо `static mut`.

### Статус тестирования

[English: Testing status](#testing-status) · [↑ Русский](#русский)

- `cargo fmt --all -- --check`: PASS.
- Clippy с `-D warnings`: PASS.
- 24 автоматических теста: PASS — коллизии, движение, тайминги прыжка, cooldown, урон, AI, сохранение профиля, локализация, загрузка атласов, раскладки клавиатуры, ключи, решётки, быстрое падение, отражение снарядов и прохождение маршрута.
- Debug и Release-сборки: PASS.
- Запуск Release и штатный выход: PASS.
- Автоматический маршрут: PASS — все восемь комнат и победа достигнуты симуляцией.
- Полное ручное прохождение и качество звука не проверены.

### Ассеты и лицензии

[English: Assets and licensing](#assets-and-licensing) · [↑ Русский](#русский)

`Deep-Night/Player.png` и `Deep-Night/Tiles-and-Enemies.png` взяты из набора [Deep Night - 8x8 Platformer Assets Tileset](https://v3x3d.itch.io/deep-night?download), автор **VEXED**. На странице itch.io набор указан как **CC0, Free**. Исходные файлы не изменяются; runtime удаляет фон `#1B1919` из копии в памяти и использует нарезку nearest-neighbor. При распространении сохраняйте ссылку на источник и указание автора.

DejaVu Serif встроен для русского и английского интерфейса; уведомление находится в [DejaVu Serif](assets/LICENSES/LICENSE). Исходный код проекта распространяется по [лицензии MIT](LICENSE). Vendored Miniquad сохраняет [MIT](vendor/miniquad/LICENSE-MIT) и [Apache 2.0](vendor/miniquad/LICENSE-APACHE).

### Известные ограничения

[English: Known limitations](#known-limitations) · [↑ Русский](#русский)

- В предоставленном атласе нет атаки мечом, поэтому боевое действие сделано на основе анимации Push Cycle.
- Полный ручной тест-план, замер FPS, десятиминутный soak-тест и прослушивание звука ещё должен выполнить человек.
- Для PNG указана лицензия CC0; при дальнейших публикациях сохраняйте ссылку на источник и credit VEXED.

[В начало](#top) · [English](#english)