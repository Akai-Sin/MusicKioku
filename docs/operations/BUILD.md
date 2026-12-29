# Desktop build

## Linux and macOS

Use [the native matrix](../../.github/workflows/unix.yml) for dependencies, compiler settings and extension checkout. On Ubuntu 24.04 x64 or ARM64, install the listed development libraries, Xvfb and libxkbcommon-x11-0. On macOS Intel or Apple Silicon use Xcode command line tools. Run `cargo build --release --locked`, then `bash scripts/package-linux.sh --ext-dir "$PWD/_exts/extensions"` on Linux. For the Mac release, collect both native executables at the same commit and run `lipo -create slices/musickioku-arm64 slices/musickioku-x86_64 -output slices/universal`. Run `bash scripts/package-macos.sh --arch universal --bin slices/universal --ext-dir "$PWD/_exts/extensions"` before testing the resulting DMG on each processor family. CI passes an internal package version based on the workflow run number. For a clean CI checkout run `bash scripts/verify-native.sh` with GITHUB_SHA set to the checkout commit. See [native checks](TESTING.md#release-verification).

## Windows x64 build

Prepare the [environment](ENVIRONMENT.md). The [packager](../../scripts/package-win.ps1) archives Git HEAD for the source ZIP. Ensure the checkout matches the intended source before packaging.

```powershell
$env:MSYS_BIN = "C:\msys64\ucrt64\bin"
$env:PATH = "$env:MSYS_BIN;$env:PATH"
cargo test --locked
if ($LASTEXITCODE) { throw "Tests failed" }
cargo fetch --locked --manifest-path installer_win/Cargo.toml
if ($LASTEXITCODE) { throw "Installer dependencies unavailable" }
.\scripts\package-win.ps1 -MsysBin $env:MSYS_BIN
```

Run the installer fetch with `--locked` in local builds, CI previews and release builds. Installer tests and compilation use `--locked --offline`. A missing cached crate requires another locked fetch. Review a stale lockfile before changing it.

The local command omits starter extensions. For a bundled build, use the `vtungo7/ytm-rs-extensions` checkout at the exact revision in [release.yml](../../.github/workflows/release.yml) under `_exts`. Compare `git -C _exts rev-parse HEAD` with the pin and add `-ExtensionsDir "_exts\extensions"` to the packaging command.

Run [the staging helper](../../xtask/src/bundle.rs) through the platform scripts with Cargo and stable Rust. It checks [baseline hashes and versions](../../scripts/default-extensions.json) for Lossless FLAC 1.1.1 and Aura Eclipse · Nuvola 6.0.9. Each directory must contain exactly `manifest.json` and `main.js`. Use the pinned Windows CRLF checkout or Unix LF checkout. Unix conversion is in memory for comparison only. Stage into empty directories. A mismatch stops packaging.

Check the installer tests, the x64 PE header and all three packages in `dist/`. The [release workflow](../../.github/workflows/release.yml) stages those packages in `release-assets/` and generates two more files. `SHA256SUMS.txt` initially lists the three Windows job outputs. Assembly adds the five native packages. `BUILD.txt` records the desktop and extension revisions and stays in the Actions artifact. Record both revisions and the digests of all nine public files. See [release checks](RELEASE.md) before distribution.

## Rust maintenance tools

Run commands at the repository root so Cargo loads the [xtask alias](../../.cargo/config.toml). The [tool crate](../../xtask/Cargo.toml) has its own [lockfile](../../xtask/Cargo.lock). The alias uses `--locked`. The first build needs the crate dependencies in the Cargo cache or network access. No separate Python installation is required for these tasks.

- `cargo xtask check-docs` validates [documentation and architecture claims](TESTING.md#documentation-checks). Use the [handoff procedure](TESTING.md#resolving-a-discrepancy) to check the main checkpoint.
- `cargo xtask version` reads the desktop version from Cargo metadata for Linux and macOS packaging.
- `cargo xtask package-extensions [--windows] SOURCE DEST...` stages the pinned pair. Use the platform scripts for normal builds. Windows prepares separate Portable and installer folders. Unix packages also receive the initial priority file.
- See [verification](TESTING.md#release-verification) for the read-only archive checks and [publication](RELEASE.md) for the guarded write step.
