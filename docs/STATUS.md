# MusicKioku development status

## Desktop maintenance

- Baseline [CI #55](https://github.com/Akai-Sin/MusicKioku/actions/runs/49146138375) passed on `main` at `4ca7c805bd1369c497bf7a1e677f03ec3b251856`. Windows passed 936 tests, Linux 934 and macOS 929. Each skipped 48 ignored tests. The Hi-Res preview job was skipped by design.
- [CI #56](https://github.com/Akai-Sin/MusicKioku/actions/runs/49147018770) passed on `security/glib-gtk3` at `174712b5e3725366295fe47bb67a5b11d0642ad7`. Windows passed 936 tests, Linux 935 and macOS 929. Each ignored 48 tests. The branch-specific preview installer was skipped as expected.
- Linux compiled `vendor/glib` and passed `tray::tests::gtk_variant_string_iteration` through GTK3. All three platforms passed the paused Hi-Res range tests. Windows GNU also passed locally with 936 tests and 48 ignored, including a separate stream run with 24 passed and one ignored.
- GTK3 requires glib 0.18. The [backport](../NOTICE.md#gtk-rs-glib-bindings) changes only the upstream iterator implementation. The crate retains version 0.18.5. Cargo audit omits the registry finding for this path dependency, so use the source comparison and regression test to verify the fix. Registry-only audit results do not verify the vendored source or establish that every advisory is resolved.

## Cargo patch updates

- `security/cargo-patch-updates` builds on `security/glib-gtk3`. The follow-up changes only the root lockfile. It updates serde_json, url, form_urlencoded, rustix and tokio and replaces six yanked versions within the existing manifest requirements.
- [CI #57](https://github.com/Akai-Sin/MusicKioku/actions/runs/49147908823) passed at `b3da37e0cb4beeb85b288104f915f5ad0525ea70`. Windows passed 936 tests, Linux 935 and macOS 929 with zero failures and 48 ignored on each. All six Hi-Res stream tests passed on each platform. Linux rebuilt the vendored glib and passed the GTK iterator test. Preview packaging was skipped by design.
- Local Windows GNU tests used an unoptimized test profile. All 936 active tests passed and 48 were ignored. The separate stream run passed 24 tests with one ignored.
- Cargo audit 0.23.0 against RustSec database `9af89d8dc6de67777f9d58b78106c8add835ea2b` reported zero vulnerabilities and eight unmaintained-package warnings in the root lockfile with no ignores. The vendored source was checked separately against the original crate and upstream patch. Linux still reports 34 lifetime and parentheses warnings in the original binding code.
- Track upstream replacements for paste, proc-macro-error and the zbus_names / zvariant / zvariant_derive dependencies during future maintenance. Revisit the override when the GTK stack supports a fixed release.

## Security and dependency maintenance — merged and verified

- [CI #58](https://github.com/Akai-Sin/MusicKioku/actions/runs/49149378896) passed on `security/cargo-patch-updates` at `9d5464aa8d0d2bd8005473fc02ebbc269d3bc7ff`: Windows, Linux, macOS and Windows preview packaging all passed.
- Historical CI #58 preview for [PR #9](https://github.com/Akai-Sin/MusicKioku/pull/9). [Preview artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49149378896/artifacts/16693112098) was downloaded; archive SHA-256 matches GitHub metadata, all embedded checksums match, installer PE x64 and source revision verified.
- Installer SHA-256: `74d98d0e9e4a07c12d8b3dac2d5905acc5d7f67c58392d7f4b1e6710adfbf67c`. Bundled extensions revision: `c349ad06f6fbdfb402e5714dcc324d4505924387`.
- [CI #59](https://github.com/Akai-Sin/MusicKioku/actions/runs/49154845039) passed all three platform tests and Windows preview packaging at `22a9e21ba34321ede7c167e4e7d6f209de48e77e`. Owner confirmed the preview was stable in real-world testing.
- PR #9 merged into main at `1fcf1f972e8ea0f8e28ffc273dd6c82e861813e9`. [Post-merge CI #60](https://github.com/Akai-Sin/MusicKioku/actions/runs/49157385577) passed Windows, Linux and macOS; branch-only installer packaging skipped as intended.
- Dependency maintenance uses manual Cargo Audit and independent upstream verification of vendored code. Historical CI evidence and the GLib security backport are retained.
- [CI #61](https://github.com/Akai-Sin/MusicKioku/actions/runs/49158715472) passed on main at `3b3dae9a55d9794de63d6d41e3263b8f6a516541`: Windows, Ubuntu and macOS build/test passed; branch-only Windows preview packaging skipped as intended. This revision changed agent documentation only.
- Current maintenance and documentation cleanup are complete. Owner authorized the official release update on 2026-12-14. Extension Resolution remains deferred pending explicit owner authorization; no further functional work is authorized at this stage.

## Hi-Res buffering and download optimization — complete

- Merged PR: [#8](https://github.com/Akai-Sin/MusicKioku/pull/8), merge commit `3f0c0550ff9301d24f9e77db8be31f58cd03eff7`.
- Post-merge [CI #54](https://github.com/Akai-Sin/MusicKioku/actions/runs/49144989440): Windows, macOS and Linux build/test passed; branch-only preview packaging skipped as intended.
- Preview [CI #53](https://github.com/Akai-Sin/MusicKioku/actions/runs/49140233286): all platform tests and Windows installer packaging passed. Owner confirmed the real-world benchmark was satisfactory; exact throughput measurements were not supplied.
- Eligible known-size direct 24-bit/48–96 kHz FLAC up to 256 MiB buffers fully while paused. Six range workers, up to 1 MiB coalesced HTTP ranges, byte-range checks and single-block fallback. One-track prefetch and playback quality settings unchanged.
- Official GitHub release assets have not been republished as part of this update.

## Official release build — verified, not published

- Update the existing version-free MusicKioku release; retain MusicKioku-Setup.exe, MusicKioku-Portable.zip, MusicKioku-Source.zip and SHA256SUMS.txt. CI #61 passed; the subsequent changes to main are documentation only. The owner confirmed stability of the maintenance preview.
- Release workflow updated at `8f9725825b97afdaa015f203299d30ae69b7c85e` to pin the previously tested bundled extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`, verify both checkout revisions, and record BUILD.txt in the Actions artifact only. The application source was unchanged.
- Existing MusicKioku tag points to aef81b7b65530c61516aa288da87d9de59741fe3. The existing publication step replaces assets but does not update an existing tag or release notes. Align the tag with the actual verified build revision and update release notes before treating the release as complete.
- [CI #62](https://github.com/Akai-Sin/MusicKioku/actions/runs/49161359041) passed Windows, Ubuntu and macOS at `8f9725825b97afdaa015f203299d30ae69b7c85e`; branch-only preview packaging skipped as intended.
- [Release build #8](https://github.com/Akai-Sin/MusicKioku/actions/runs/49161359026) passed Windows testing, packaging and artifact upload at the same revision. Publication was skipped on the push trigger as intended. [MusicKioku-Windows artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49161359026/artifacts/16697746186), 52558989 bytes, GitHub-reported archive SHA-256 `12e21f17dd691559a61c5580af570edca9349645b1587cf572b97f7423d052ed`. Independent inspection passed: archive digest and all three asset checksums match, archive CRC checks passed (including both nested ZIPs), installer and portable application are Windows PE x64, BUILD.txt identifies the exact application and extension revisions, and the source archive comment identifies the build SHA. Source ZIP file count matches the Git tree (1144 blobs); nine selected source/configuration files match Git blob hashes after CRLF normalization. BUILD.txt is absent from both distributed ZIPs. The exact official binary has not been run interactively; the owner previously tested the maintenance preview. The live release still points to the earlier build.

## Publication preflight — passed

- [Release #9](https://github.com/Akai-Sin/MusicKioku/actions/runs/49166468788) passed on the temporary branch `release/verified-windows` at [5e74154](https://github.com/Akai-Sin/MusicKioku/commit/5e7415478205f055207b1e38a44883fd497d1287) with publication disabled. It verified the exact archive from #8, the four distribution file digests, the successful CI and packaging revisions, and the existing release ID, asset IDs and tag. SHA-256 of `SHA256SUMS.txt`: `ae1a8663bcfab976df189f37e9424be93e426be8488bfee2ece8d4646995ae70`.
- Pending owner confirmation for replacing the four public assets. Use the existing Release MusicKioku manual workflow on `release/verified-windows` only. This one-time workflow reuses #8, stages and verifies uploads, updates the notes, advances the tag to `8f97258`, then removes the previous files. The write path has only been simulated. Do not merge this temporary branch into main.
- After publication, check the live release digests, notes and tag, then record the result here and retire the temporary branch.

## Remaining work

- Dependency maintenance: run Cargo Audit manually during authorized maintenance, record the audit database revision and warnings, and verify vendored code separately. Follow SECURITY.md; do not dismiss unresolved advisories just to obtain a green status.
- Extension Resolution is the owner-selected next development area, but implementation is deferred until explicit authorization. Do not start profiling, branch creation or code changes for that work yet. Preserve the current 6-worker, 1 MiB HTTP range configuration and one-track preload.
- Official build and independent asset checks passed. Verified SHA-256: Setup `8a6f7541230d769f3247de6c4b386e1f423c1ca02e4aab966d1dabe9dad377f9`; Portable `dfb908242d87aec95f0574434e492e3aacd4ef7fe4256bb35599535ed3458761`; Source `bac1a85eba6a5a678d968a3f46b8cea9aaa6b0454707151db9a50893dfa52b92`. Publish exactly these three assets and their SHA256SUMS.txt, not BUILD.txt. Preserve the existing release until publication can be performed; tag still points to the previous commit.

## CI synchronization

Keep this file current after completed CI runs, recording pass/fail, limitations and next steps. Documentation-only status updates are excluded from the existing push CI trigger.
