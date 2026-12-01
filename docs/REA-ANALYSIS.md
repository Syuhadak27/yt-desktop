# REA analysis of `refrensi/` → macOS desktop port

This record ties the reverse-engineering evidence to the design of the Rust
macOS application in this repository. The complete REA evidence bundle is at
[`rea-evidence.json`](rea-evidence.json) (import with REA
`import_evidence_bundle` to restore Evidence IDs and history).

## What was inspected

`refrensi/` is the source tree of **SyTube / NewTube**, a phone-only fork of
SmartTube (Android, Kotlin, package `io.github.aleixrodriala.arc`, Media3
1.10.1). There is no assembled APK in the tree, so REA was used on the
compiled artifacts that are present plus the project's build metadata:

| Target | REA operation | Evidence |
|---|---|---|
| `SharedModules/commons-io-2.8.0/pom.xml` | `inspect_maven_gradle_metadata` | `ev_10123f1b…` — vendored `commons-io:2.8.0`, Java 8, test-only deps (JUnit 5.6.2, Mockito 3.5.9). Confirms a vendored-Java build layout, not app behavior. |
| `SharedModules/appupdatechecker2/…/classes.jar` (SHA-256 `327940e7…`) | `open_binary` + `inspect_artifact` + `inspect_analysis_view` | `ev_5f99c9f9…`, `ev_7f584c30…` — 57 archive nodes / 50 file entries, all hashes verified. Class inventory shows `AppUpdateChecker`, `AppUpdateCheckerListener`, `ReleaseNotes`, `UpdateInfo`, `core/AppVersionChecker` + `GetVersionJsonTask`, `core/UpdateManifest`, `core/AppDownloader` + `AppDownloadTask`, `other/SettingsManager`, and an OkHttp-style download manager with progress/stall/metered probes. |
| `SharedModules/j2v8/…/arm64-v8a/libj2v8.so` (SHA-256 `98f4d4bd…`, 32,209,144 bytes) | `inspect_native_exports`, `inspect_elf_notes`, `inspect_binary_hardening` | `ev_2fd8c98e…` — ELF64 AArch64 shared object, 35,641 defined dynamic symbols, `v8::internal`/`v8_inspector` C++ symbols (embedded V8 engine); Android note API 21 / NDK r18; NX enabled, stack protector and fortify signs present, RELRO absent, not stripped. |
| `README.md`, `CLAUDE.md`, `docs/mobile-port/STATUS.md`, `docs/settings/README.md` | normal repository reading (source, not a binary) | Feature inventory and current release state (v1.14.x). |

Limitations observed: REA's Android/JADX route is not configured in this
environment, so DEX decompilation was unavailable; archive inspection reports
ZIP central-directory entries only and does not establish runtime behavior;
native export rows reproduce the dynamic symbol table, not reachability.
Nothing in the reference tree was executed.

## Findings used in the port

1. **Update subsystem shape (directly relevant to the request).** The reference
   updater is a self-contained module: a version-JSON fetch task, a parsed
   update manifest, a downloader with progress/stall handling, release notes,
   a listener, and a settings switch. That is the natural boundary for the
   macOS equivalent. Per the requirement, the Rust port exposes the feature
   in the menu and Preferences as **Coming Soon** and performs **no network
   calls**; `src/updater.rs` documents the intended GitHub Releases design.
2. **Native JS engine is reference-only.** V8/J2V8 is tied to the Android
   player's source resolvers and is not needed for the desktop shell. The Rust
   app therefore links only AppKit/Foundation — no embedded JS runtime, no
   vendored `.so`.
3. **Feature set to preserve** (from README/STATUS/settings docs): account
   sign-in with code, Home/Subscriptions/History/Playlists, background
   playback and PiP, offline saves, SponsorBlock, DeArrow, Return YouTube
   Dislike, casting, subtitles, chapters, speed control, comments, multiple
   accounts, English/Spanish, short settings pages with search, quiet update
   check. The desktop port implements the **mandatory basic desktop shell**
   (native windows, menu bar, About, Preferences, keyboard shortcuts, theme,
   window-state persistence) and marks the online/backend features as
   coming soon rather than faking them.

## Confidence ledger

| Conclusion | Kind | Boundary |
|---|---|---|
| Updater module composition | observed from compiled class names | ZIP inventory only; no bytecode decompilation |
| `libj2v8.so` is an Android V8 build | inferred from demangled symbols + Android note | symbol table does not prove runtime loading |
| App feature list | reported by shipped documentation | docs, not runtime observation |
| Desktop feature status | design decision of this repository | not an REA finding |
