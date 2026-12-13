# MusicKioku development status

## Desktop maintenance

- Baseline [CI #55](https://github.com/Akai-Sin/MusicKioku/actions/runs/49146138375) passed on `main` at `4ca7c805bd1369c497bf7a1e677f03ec3b251856`. Windows passed 936 tests, Linux 934 and macOS 929. Each skipped 48 ignored tests. The Hi-Res preview job was skipped by design.
- [CI #56](https://github.com/Akai-Sin/MusicKioku/actions/runs/49147018770) passed on `security/glib-gtk3` at `174712b5e3725366295fe47bb67a5b11d0642ad7`. Windows passed 936 tests, Linux 935 and macOS 929. Each ignored 48 tests. The branch-specific preview installer was skipped as expected.
- Linux compiled `vendor/glib` and passed `tray::tests::gtk_variant_string_iteration` through GTK3. All three platforms passed the paused Hi-Res range tests. Windows GNU also passed locally with 936 tests and 48 ignored, including a separate stream run with 24 passed and one ignored.
- GTK3 requires glib 0.18. The [backport](../NOTICE.md#gtk-rs-glib-bindings) changes only the upstream iterator implementation. The crate retains version 0.18.5. Cargo audit omits the registry finding for this path dependency, so use the source comparison and regression test to verify the fix. Dependabot resolution remains unverified.
- Next, validate the remaining compatible lockfile updates separately. Revisit the override when the GTK stack supports a fixed upstream release. Keep main unchanged pending owner approval.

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
