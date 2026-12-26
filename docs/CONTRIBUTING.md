# Contributing

Contributions, bug reports, translations, and audio/UX improvements are welcome!

**[MusicKioku](https://github.com/Akai-Sin/MusicKioku)** is a native desktop music client with **Spotify Dual-Platform support**, **Queue Mix Modes**, **Bit-Perfect + Spotify-style AutoMix**, **FLAC lossless stream/download routing**, and an **Extension Repo Store**.

## Before You Start

- Keep commits focused and well-scoped.
- Never commit API keys, cookies (`sp_dc`), extension `storage.json`, runtime `data/` files, or compiled `.exe` / `.zip` binaries.
- All user-visible strings must go through `tr!(...)` keys in [`locales/en-US/`](../locales/en-US/) (keep English keys complete so `cargo test i18n` stays green).

## Local Development & Checks (Windows x64)

1. Install [Rust](https://rustup.rs) (`x86_64-pc-windows-gnu` for release packaging) and [MSYS2 UCRT64](https://www.msys2.org/) (`gcc`, MinGW runtime DLLs).
2. Run the full test suite and linter before opening a pull request:

```powershell
$env:PATH = "C:\msys64\ucrt64\bin;$env:PATH"
cargo test --locked
cargo xtask check-docs
cargo test --locked --manifest-path xtask/Cargo.toml
cargo clippy --locked --all-targets -- -D warnings
```

3. Fetch installer dependencies before the offline packaging step. Run from the repository root.

```powershell
cargo fetch --locked --manifest-path installer_win/Cargo.toml
.\scripts\package-win.ps1
```

The script builds the application, runs installer tests and writes packages to `dist/`. The source ZIP uses Git HEAD. Commit intended source changes before packaging so that the archive matches the binaries.

To bundle extensions, pass `-ExtensionsDir` pointing to the extensions directory from the revision pinned in [release.yml](../.github/workflows/release.yml). Without that argument local packages omit starter extensions.

## Release checks

Wait for the previous CI run to finish. Verify Windows, Ubuntu and macOS results in the PR. After the owner approves the change and it merges into `main`, follow the [update matrix](agent/WORKFLOW.md#update-matrix) and record results in [progress](development/PROGRESS.md) and [tasks](development/TASKS.md). For Windows changes, check a fresh profile, an upgrade with a saved level and existing data, and portable mode. Check that extension notices only appear in logs during playback, authentication and settings actions. Native application notifications should remain visible.

Use [Release MusicKioku](../.github/workflows/release.yml) on `main` with `publish=false` for a build only. Inspect `BUILD.txt` and the checksums. Publication requires separate owner authorization. Follow the [release procedure](operations/RELEASE.md) and verify that the existing release is authored by `Akai-Sin` before and after the update.

## License

By contributing to this repository, you agree that your contributions are licensed under **[GPL-3.0-only](../LICENSE)**. See [NOTICE.md](legal/NOTICE.md) for upstream copyright and attribution.
