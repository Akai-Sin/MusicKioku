# Windows x64 build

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

The local command omits starter extensions. For a bundled build, use the `vtungo7/ytm-rs-extensions` checkout at the exact revision in [release.yml](../../.github/workflows/release.yml) under `_exts`. Compare `git -C _exts rev-parse HEAD` with the pin and add `-ExtensionsDir "_exts\extensions"` to the packaging command.

Run [the staging helper](../../xtask/src/bundle.rs) through the platform scripts with Cargo and stable Rust. It checks [baseline hashes and versions](../../scripts/default-extensions.json) for Lossless FLAC 1.1.1 and Aura Eclipse · Nuvola 6.0.9. Each directory must contain exactly `manifest.json` and `main.js`. Use the pinned Windows CRLF checkout or Unix LF checkout. Unix conversion is in memory for comparison only. Stage into empty directories. A mismatch stops packaging.

Check the installer tests, the x64 PE header and all three packages in `dist/`. The [release workflow](../../.github/workflows/release.yml) stages those packages in `release-assets/` and generates two more files. `SHA256SUMS.txt` lists the three package hashes. `BUILD.txt` records the desktop and extension revisions and stays in the Actions artifact. Record both revisions and the digests of all four public files. See [release checks](RELEASE.md) before distribution.
