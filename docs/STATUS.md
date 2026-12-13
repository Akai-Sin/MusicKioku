# MusicKioku development status

## Desktop maintenance

- Baseline [CI #55](https://github.com/Akai-Sin/MusicKioku/actions/runs/49146138375) passed on `main` at `4ca7c805bd1369c497bf7a1e677f03ec3b251856`. Windows passed 936 tests, Linux 934 and macOS 929. Each skipped 48 ignored tests. The Hi-Res preview job was skipped by design.
- [CI #56](https://github.com/Akai-Sin/MusicKioku/actions/runs/49147018770) passed on `security/glib-gtk3` at `174712b5e3725366295fe47bb67a5b11d0642ad7`. Windows passed 936 tests, Linux 935 and macOS 929. Each ignored 48 tests. The branch-specific preview installer was skipped as expected.
- Linux compiled `vendor/glib` and passed `tray::tests::gtk_variant_string_iteration` through GTK3. All three platforms passed the paused Hi-Res range tests. Windows GNU also passed locally with 936 tests and 48 ignored, including a separate stream run with 24 passed and one ignored.
- GTK3 requires glib 0.18. The [backport](../NOTICE.md#gtk-rs-glib-bindings) changes only the upstream iterator implementation. The crate retains version 0.18.5. Cargo audit omits the registry finding for this path dependency, so use the source comparison and regression test to verify the fix. Dependabot resolution remains unverified.

## Cargo patch updates

- `security/cargo-patch-updates` builds on `security/glib-gtk3`. The follow-up changes only the root lockfile. It updates serde_json, url, form_urlencoded, rustix and tokio and replaces six yanked versions within the existing manifest requirements.
- [CI #57](https://github.com/Akai-Sin/MusicKioku/actions/runs/49147908823) passed at `b3da37e0cb4beeb85b288104f915f5ad0525ea70`. Windows passed 936 tests, Linux 935 and macOS 929 with zero failures and 48 ignored on each. All six Hi-Res stream tests passed on each platform. Linux rebuilt the vendored glib and passed the GTK iterator test. Preview packaging was skipped by design.
- Local Windows GNU tests used an unoptimized test profile. All 936 active tests passed and 48 were ignored. The separate stream run passed 24 tests with one ignored.
- Cargo audit 0.23.0 against RustSec database `9af89d8dc6de67777f9d58b78106c8add835ea2b` reported zero vulnerabilities and eight unmaintained-package warnings in the root lockfile with no ignores. The vendored source was checked separately against the original crate and upstream patch. Linux still reports 34 lifetime and parentheses warnings in the original binding code.
- Next, review the two branches and track upstream replacements for paste, proc-macro-error and the zbus_names / zvariant / zvariant_derive dependencies. Revisit the override when the GTK stack supports a fixed release. Keep main unchanged pending owner approval.

## Combined maintenance preview — awaiting owner test

- [CI #58](https://github.com/Akai-Sin/MusicKioku/actions/runs/49149378896) passed on `security/cargo-patch-updates` at `9d5464aa8d0d2bd8005473fc02ebbc269d3bc7ff`: Windows, Linux, macOS and Windows preview packaging all passed.
- [PR #9](https://github.com/Akai-Sin/MusicKioku/pull/9) is draft and unmerged. [Preview artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49149378896/artifacts/16693112098) was downloaded; archive SHA-256 matches GitHub metadata, all embedded checksums match, installer PE x64 and source revision verified.
- Installer SHA-256: `74d98d0e9e4a07c12d8b3dac2d5905acc5d7f67c58392d7f4b1e6710adfbf67c`. Bundled extensions revision: `c349ad06f6fbdfb402e5714dcc324d4505924387`.
- Owner reports Dependabot is disabled. Keep the security backport and Cargo Audit; do not treat disabling Dependabot as evidence of vulnerability resolution.
- Next: owner tests the preview and explicitly approves merge; verify post-merge CI; then retire obsolete Dependabot instructions in agent/status documentation while preserving historical results and continuing manual dependency auditing. No official release publication requested.

## Hi-Res buffering and download optimization — complete

- Merged PR: [#8](https://github.com/Akai-Sin/MusicKioku/pull/8), merge commit `3f0c0550ff9301d24f9e77db8be31f58cd03eff7`.
- Post-merge [CI #54](https://github.com/Akai-Sin/MusicKioku/actions/runs/49144989440): Windows, macOS and Linux build/test passed; branch-only preview packaging skipped as intended.
- Preview [CI #53](https://github.com/Akai-Sin/MusicKioku/actions/runs/49140233286): all platform tests and Windows installer packaging passed. Owner confirmed the real-world benchmark was satisfactory; exact throughput measurements were not supplied.
- Eligible known-size direct 24-bit/48–96 kHz FLAC up to 256 MiB buffers fully while paused. Six range workers, up to 1 MiB coalesced HTTP ranges, byte-range checks and single-block fallback. One-track prefetch and playback quality settings unchanged.
- Official GitHub release assets have not been republished as part of this update.

## Remaining work

- Track dependency maintenance separately from the completed audio optimization. Follow SECURITY.md for reporting and handling security issues; do not dismiss unresolved advisories just to obtain a green status.
- Publish a verified Windows installer only after the maintainer requests a release update.

## CI synchronization

Keep this file current after completed CI runs, recording pass/fail, limitations and next steps. Documentation-only status updates are excluded from the existing push CI trigger.
