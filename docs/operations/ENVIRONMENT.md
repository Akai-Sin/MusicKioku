# Development environment

Use a Git checkout at the intended revision. Run commands from the repository root. [Cargo.toml](../../Cargo.toml) declares Rust edition 2024. Use stable Rust, Cargo, Clippy and the checked-in lockfiles.

| Target | Setup |
| --- | --- |
| Windows x64 packages | Rust `stable-x86_64-pc-windows-gnu`, PowerShell, MSYS2 UCRT64 with `mingw-w64-ucrt-x86_64-gcc` and `mingw-w64-ucrt-x86_64-pkg-config`. Put the UCRT64 bin directory first on PATH. |
| Ubuntu 22.04 | Install `libasound2-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev libdbus-1-dev` and Python 3 for offline publisher tests. |
| macOS | Match the stable Rust toolchain and runner in [CI](../../.github/workflows/ci.yml). |

Check `git status --short`, `git rev-parse HEAD`, `rustc -Vv` and `cargo -V`. On Windows confirm the GNU host and check `Get-Command gcc`. Optional Last.fm credentials are described in [README](../../README.md#building-from-source). Keep their values private. Continue with [tests](TESTING.md) or [packaging](BUILD.md).
