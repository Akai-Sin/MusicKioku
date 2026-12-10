# Contributing

Contributions, bug reports, translations, and audio/UX improvements are welcome!

**[MusicKioku](https://github.com/Akai-Sin/MusicKioku)** is a native desktop music client with **Spotify Dual-Platform support**, **Queue Mix Modes**, **Bit-Perfect + Spotify-style AutoMix**, **FLAC lossless stream/download routing**, and an **Extension Repo Store**.

## Before You Start

- Keep commits focused and well-scoped.
- Never commit API keys, cookies (`sp_dc`), extension `storage.json`, runtime `data/` files, or compiled `.exe` / `.zip` binaries.
- All user-visible strings must go through `tr!(...)` keys in [`locales/en-US/`](locales/en-US/) (keep English keys complete so `cargo test i18n` stays green).

## Local Development & Checks (Windows x64)

1. Install [Rust](https://rustup.rs) (`x86_64-pc-windows-gnu` or configured GNU/MSVC toolchain) and [MSYS2 UCRT64](https://www.msys2.org/) (`gcc`, MinGW runtime DLLs).
2. Run the full test suite and linter before opening a pull request:

```powershell
$env:PATH = "C:\msys64\ucrt64\bin;$env:PATH"
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

3. Build Windows Portable `.zip` and Setup `.exe` packages cleanly using:

```powershell
.\scripts\package-win.ps1
```

## License

By contributing to this repository, you agree that your contributions are licensed under **[GPL-3.0-only](LICENSE)**. See [NOTICE.md](NOTICE.md) for upstream copyright and attribution.
