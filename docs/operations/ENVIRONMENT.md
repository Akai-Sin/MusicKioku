# Development environment

Use a Git checkout at the intended revision. Run commands from the repository root. [Cargo.toml](../../Cargo.toml) declares Rust edition 2024. Use stable Rust, Cargo, Clippy and the checked-in lockfiles.

| Target | Setup |
| --- | --- |
| Windows x64 packages | Rust `stable-x86_64-pc-windows-gnu`, PowerShell, MSYS2 UCRT64 with `mingw-w64-ucrt-x86_64-gcc` and `mingw-w64-ucrt-x86_64-pkg-config`. Put the UCRT64 bin directory first on PATH. |
| Ubuntu 22.04 (application tests) | Install `libasound2-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev libdbus-1-dev` and use stable Rust for offline publisher tests. |
| macOS (application tests) | Match the stable Rust toolchain and runner in [CI](../../.github/workflows/ci.yml). |

## Native release runners

[Package builds](../../.github/workflows/unix.yml) use the following native targets. Both Mac runners test the same signed Universal disk image after assembly.

| Platform | Architecture | Runner | Output |
| --- | --- | --- | --- |
| linux | `x86_64` | `ubuntu-24.04` | amd64 DEB and x86_64 portable archive |
| linux | `aarch64` | `ubuntu-24.04-arm` | arm64 DEB and aarch64 portable archive |
| macos | `arm64` | `macos-15` | Apple Silicon executable for the shared DMG |
| macos | `x86_64` | `macos-15-intel` | Intel executable for the shared DMG |

On Ubuntu 24.04 use the development libraries above plus `xvfb xauth libgl1-mesa-dri libxkbcommon-x11-0` for the X11 launch check. Install `dpkg-deb` via the dpkg package. On macOS use Xcode command line tools and the system utilities lipo, codesign, ditto, iconutil and hdiutil. Set `MACOSX_DEPLOYMENT_TARGET=12.0` for both slices. Native jobs use thin LTO and eight codegen units. See [build instructions](BUILD.md#linux-and-macos).

## Checkout checks

Check `git status --short`, `git rev-parse HEAD`, `rustc -Vv` and `cargo -V`. On Windows confirm the GNU host and check `Get-Command gcc`. Optional Last.fm credentials are described in [README](../../README.md#building-from-source). Keep their values private. Continue with [tests](TESTING.md) or [packaging](BUILD.md).

## Profile location and backup

The [application](../../src/main.rs) resolves `YTM_DATA_DIR` first, then a portable installation's `data` directory, then the platform default. [Windows](../../src/windows_paths.rs) normally uses `%APPDATA%\MusicKioku\data` and can fall back to a legacy lowercase directory. Other targets use the platform data directory returned by `ProjectDirs`. Confirm the effective location and installation mode before copying anything. The app stores `app.ron` under this root.

**Recovery rehearsal, unverified end to end.** Exit the app and confirm the process has stopped. Copy the entire effective directory to private protected storage outside the installation and repository. Preserve the matching build, extension revision and folder layout. Compare relative filenames, sizes and hashes privately. Keep the original and a read-only backup untouched. Treat all copies as secrets. Never upload profiles or their contents to CI.

Use a disposable duplicate for the [restore drill](TESTING.md#profile-recovery-drill). No general guarantee of schema downgrade or credential portability has been established.
