# VIPiss — Rust VISE plugin

A best-effort Rust reconstruction of JasonPiss 1.0.0 for the VISE native
plugin ABI. It does not depend on ViceHook. Original package copyright and MIT
license: `LICENSE`.

The plugin recreates the recovered scenario state machine, keyboard controls,
configuration, NPC reactions and police behavior. Natives use the VISE host
vtable on the script tick; keyboard and menu callbacks only queue input changes.
The native hashes and inferred arguments target the GTA VI 1.0.2.1 data in the
local VISE profile. This is reconstructed code, not the original source.
**No game or actual VISE host live test has been performed.**

## Installation

- Download the `VIPiss-VISE-Portable` artifact from a successful GitHub Actions
  run and extract it into the existing VISE directory. It contains
  `plugins/VIPiss.asi`, this README and the license, but not VISE or VISE Menu.
- Windows / Wine VISE host: put `VIPiss.asi` in VISE's `plugins/`. Remove
  the older `JasonPiss-vise.asi` first to avoid loading both copies.
- Native Linux VISE host: `libvipiss.so` is built as an experimental
  target. The current local VISE Linux preload has no keyboard-event dispatch,
  so hotkeys will not work there unless the host supplies those events.
- Do not load this plugin together with either original or reconstructed
  ViceHook JasonPiss: duplicate plugins can both alter the same player/NPCs.
- Install `vise-menu.asi` with menu extension ABI 1.2 or newer. Open VISE Menu
  and select **VIPiss** to change the hotkey and gameplay options. Changes
  take effect on the next script tick and are saved to `VIPiss.json` beside
  the plugin (in the parent directory for `.vise-hot` copies). If the menu is
  loaded later, registration is retried. Without it, saved or default settings
  still work; registration and save errors are reported in the VISE log.
- Default hotkey is N (Windows virtual-key code 78). The menu accepts any
  virtual-key code from 1 to 254; for example F1 = 112 and F12 = 123.
  Defaults: hold to pee off, walk to cancel on, force anywhere off, Jason only
  on, NPC reactions on, and police wanted on. No INI file is read or created.
- The menu can already have copied a callback during plugin shutdown. For safety,
  Windows pins this plugin in memory when connecting to the menu, until process
  exit. Reloads unregister the old rows but each loaded copy stays in memory.
- VISE ABI 1.4 or newer is required, with `script_tick`, `keyboard`, and the
  `natives` capability. The plugin waits for `natives`; errors are logged to
  VISE and stop further plugin ticks.

The game-owned nearby-ped script array is copied during the same tick using the
layout documented by VISE for 1.0.2.1. The memory checks cannot guarantee
against concurrent mapping or game-heap changes. If the native or array is
unavailable, the plugin logs a warning and searches with `GET_CLOSEST_PED`;
this fallback can miss NPCs. Do not assume compatibility with other game builds.

## Build and validate

```sh
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

GitHub Actions runs these checks on Linux and builds and tests natively on
Windows using the MSVC toolchain on pushes and pull requests. The Windows job
uploads the `VIPiss-VISE-Portable` installation artifact.

The Linux output is `target/release/libvipiss.so`; rename the native Windows
output `target/release/vipiss.dll` to `VIPiss.asi`. Cross-compiling from Linux
is also possible with `cargo build --release --target x86_64-pc-windows-gnu`;
this requires the corresponding Rust target and MinGW-w64. A C mock host for
the VISE ABI lives in `tests/host_smoke.c`; it validates registration, one
synthetic key/tick and shutdown, not real native behavior.
`tests/win_menu_smoke.c` provides a Windows mock menu and host to exercise
delayed menu loading, settings persistence and shutdown; neither mock replaces
an in-game test.

The original package and C++ reconstruction under `JasonPiss-1.0.0/`, as well
as the original `README.txt`, are local reference material ignored by Git.
Build outputs in `target/` and `dist/` are also ignored.
