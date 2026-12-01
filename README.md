# SyTube Desktop (Rust, macOS Ventura+ universal)

A native macOS desktop shell derived from the **SyTube / NewTube** Android
reference app in [`refrensi/`](refrensi/). The application is written in Rust
against AppKit (no Electron, no embedded browser or JS engine) and shipped as
one universal binary (x86_64 + arm64) built by GitHub Actions.

> **Status:** all desktop features are implemented, including a persistent
> local library, multiple profiles, playlists, watch history, queue, offline
> media, AVFoundation playback (speed/volume/seek/subtitles/mini player),
> SponsorBlock segments, DeArrow titles and dislike counts. **Only the
> GitHub Releases updater is Coming Soon** — see [Feature status](#feature-status).

## Build locally (macOS)

```bash
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
bash scripts/package_macos.sh
# -> build/SyTubeDesktop.app, .zip, .dmg, checksums.txt
```

CI does exactly this on `macos-14` with `MACOSX_DEPLOYMENT_TARGET=13.0` (macOS Ventura and newer, Intel and Apple Silicon) (`.github/workflows/build.yml`), attaches
the archives to a GitHub Release when a `v*` tag is pushed, and publishes
SHA-256 checksums. The `.app` receives an ad-hoc signature so it opens
locally; Developer ID signing and notarization need Apple credentials and are
a later step.

## Basic desktop features (implemented)

| Feature | Notes |
|---|---|
| Native window | Multiple windows (`⌘N`), close/minimize/zoom, persistent frame and selected tab |
| Native menu bar | App, File, View, Window and Help menus with standard macOS key equivalents |
| About panel | Custom panel with app icon, version and credits |
| Preferences (`⌘,`) | Appearance (System/Light/Dark), start screen, default quality, SponsorBlock, DeArrow, remember window position, reset |
| Keyboard shortcuts | `⌘N`, `⌘W`, `⌘M`, `⌘,`, `⌘1`–`⌘4` (tabs), `⌘⇧D` (theme), `⌘Q` |
| Theme | Per-window `NSAppearance`, never writes a global system setting |
| Quit on last window | Standard macOS application behaviour |
| Help links | Opens the SyTube project and its GitHub Releases page |

## Feature status

| Area | Status |
|---|---|
| Desktop shell, menus, About, Preferences, shortcuts | ✅ Implemented |
| Profiles, Home / Subscriptions / History / Playlists / Watch later / Search | ✅ Implemented over a local library (`src/library.rs`) |
| Media library, playlists, queue, offline copies, notes/comments | ✅ Implemented, JSON persisted in Application Support |
| Playback: play/pause, seek, 0.5x–2x, volume, fullscreen, mini player | ✅ Implemented with AVFoundation (`src/player.rs`) |
| Subtitles (.srt), chapters, SponsorBlock segments, DeArrow titles, dislikes | ✅ Implemented as local media data |
| Update from GitHub Release | ⏳ **Coming soon** (menu item and UI row disabled; no network calls) |

The desktop build keeps the reference app's information model locally: account
sign-in is represented by switchable profiles, online feeds by the local
library tabs, and the enhancement services by editable per-video data. There
is no YouTube network backend in this build.

The updater placeholder is in [`src/updater.rs`](src/updater.rs); it documents
the intended GitHub Releases flow (latest-release API → version comparison →
release notes → open download in browser). The reference app's own update
module was inspected with REA — see [`docs/REA-ANALYSIS.md`](docs/REA-ANALYSIS.md).

## Why REA was used

`refrensi/` is mostly Android source, but it contains compiled artifacts.
REA inspected the compiled `appupdatechecker2` classes (update subsystem
composition), the vendored `libj2v8.so` (Android V8 engine, symbols and ELF
properties), and the Maven POM metadata. Those observations defined the
update-feature boundary and confirmed that the desktop shell does **not**
need an embedded JS engine. The retained Evidence bundle is
[`docs/rea-evidence.json`](docs/rea-evidence.json).

## Repository layout

```
src/          Rust AppKit application
assets/       app icon (from the reference project)
scripts/      universal .app/.zip/.dmg packaging
Info.plist    macOS bundle metadata
docs/         REA findings and evidence bundle
refrensi/     original Android reference (untouched)
```

## License

MIT. The reference app is MIT-licensed; the icon is reused from it.
