# HymnOS

A fullscreen hymn display application written in **Rust** with **iced**. Designed for churches and congregations, HymnOS puts the current hymn name and page number on a projector or secondary monitor so nobody misses the page turn.

## Features

- **Instant search** — search hymns by name or page number as you type
- **Live 16:9 preview** — preview the hymn rendered on the background with identical scaling before projecting
- **Fullscreen multi-monitor display** — sends the hymn fullscreen to your projector or selected secondary monitor (`Esc` closes the slide)
- **Playlist queue** — build a list of upcoming hymns with one-click `+` buttons, reorder with `↑` / `↓`, navigate with `‹ Prev` / `Next ›` (or `PageUp` / `PageDown`), and remove items via `×`, double-click, or right-click
- **Dark-room Control Desk UI** — two-column booth-friendly Calm Teal dark interface with live `● LIVE` status badges
- **Custom backgrounds** — choose a PNG, JPEG, or BMP background image with bounded decoding limits (or reset to default)
- **CSV import** — load your church's hymn book from a CSV file with instant reload
- **Front & Back pages** — one-click quick-access pills for front and back cover songs
- **Self-contained binary** — default hymn list, background, and icon are embedded directly into the executable

## Requirements

- [Rust](https://rustup.rs/) 1.88+ (`cargo`)

## Running & Testing

```bash
git clone https://github.com/Banjoman221/Hymn-Program-v2.git
cd Hymn-Program-v2
cargo run --release
```

Run tests:

```bash
cargo test
```

## Installing

### Linux

```bash
./install.sh
```

Builds the release binary with `cargo build --release --locked`, installs it to `~/.local/share/HymnOS/hymnos`, and creates a **HymnOS** desktop application menu entry. Set `INSTALL_DIR` to install to another subdirectory.

### Windows

```powershell
.\build.ps1
```

Builds `dist\HymnOS.exe` with the embedded `resources\gospel.ico` icon. If [WiX Toolset](https://wixtoolset.org/) and `cargo-wix` are installed, it also builds an MSI installer with a Desktop shortcut under `dist\`.

## Project Structure

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Application entry point and `iced` daemon launch |
| `src/config.rs` | Per-user `Setting.json` persistence, legacy migration, validation, atomic writes |
| `src/hymns.rs` | Bounded CSV hymn loader, search, and front/back page definitions |
| `src/media.rs` | Bounded PNG/JPEG/BMP image decoder and embedded default assets |
| `src/monitors.rs` | Cross-platform display enumeration and monitor matching |
| `src/state.rs` | Core state machine (search, queue, presentation, shared typography scaling) |
| `src/ui/` | Multi-window UI (`main_window`, `slide_window`, `settings_window`, `slide_render`) |
| `tests/core_tests.rs` | Unit and integration test suite |
| `resources/` | Default background, hymn list CSV, and application icons |

## License

Copyright (C) 2025. All rights reserved.
