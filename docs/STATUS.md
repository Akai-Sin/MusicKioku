# MusicKioku development status

> Historical archive. See [completed tasks for releases #22 and #23](#completed-tasks-for-releases-22-and-23). Jump to [Release #21](#release-21) or the [completed task index](#completed-tasks-through-release-21). Continue in [current progress](development/PROGRESS.md) and [tasks](development/TASKS.md). Instructions and next steps below describe their original checkpoints.

## Desktop maintenance

- Baseline [CI #55](https://github.com/Akai-Sin/MusicKioku/actions/runs/49146138375) passed on `main` at `4ca7c805bd1369c497bf7a1e677f03ec3b251856`. Windows passed 936 tests, Linux 934 and macOS 929. Each skipped 48 ignored tests. The Hi-Res preview job was skipped by design.
- [CI #56](https://github.com/Akai-Sin/MusicKioku/actions/runs/49147018770) passed on `security/glib-gtk3` at `174712b5e3725366295fe47bb67a5b11d0642ad7`. Windows passed 936 tests, Linux 935 and macOS 929. Each ignored 48 tests. The branch-specific preview installer was skipped as expected.
- Linux compiled `vendor/glib` and passed `tray::tests::gtk_variant_string_iteration` through GTK3. All three platforms passed the paused Hi-Res range tests. Windows GNU also passed locally with 936 tests and 48 ignored, including a separate stream run with 24 passed and one ignored.
- GTK3 requires glib 0.18. The [backport](legal/NOTICE.md#gtk-rs-glib-bindings) changes only the upstream iterator implementation. The crate retains version 0.18.5. Cargo audit omits the registry finding for this path dependency, so use the source comparison and regression test to verify the fix. Registry-only audit results do not verify the vendored source or establish that every advisory is resolved.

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
- Maintenance and documentation cleanup were complete at this stage. Owner authorized the official release update on 2026-12-14; see subsequent sections for publication and PR #10.

## Hi-Res buffering and download optimization — complete

- Merged PR: [#8](https://github.com/Akai-Sin/MusicKioku/pull/8), merge commit `3f0c0550ff9301d24f9e77db8be31f58cd03eff7`.
- Post-merge [CI #54](https://github.com/Akai-Sin/MusicKioku/actions/runs/49144989440): Windows, macOS and Linux build/test passed; branch-only preview packaging skipped as intended.
- Preview [CI #53](https://github.com/Akai-Sin/MusicKioku/actions/runs/49140233286): all platform tests and Windows installer packaging passed. Owner confirmed the real-world benchmark was satisfactory; exact throughput measurements were not supplied.
- Eligible known-size direct 24-bit/48–96 kHz FLAC up to 256 MiB buffers fully while paused. Six range workers, up to 1 MiB coalesced HTTP ranges, byte-range checks and single-block fallback. One-track prefetch and playback quality settings unchanged.

## Official release build — published

- Release workflow updated at `8f9725825b97afdaa015f203299d30ae69b7c85e` to pin the previously tested bundled extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`, verify both checkout revisions, and record BUILD.txt in the Actions artifact only. The application source was unchanged.
- [CI #62](https://github.com/Akai-Sin/MusicKioku/actions/runs/49161359041) passed Windows, Ubuntu and macOS at `8f9725825b97afdaa015f203299d30ae69b7c85e`; branch-only preview packaging skipped as intended.
- [Release build #8](https://github.com/Akai-Sin/MusicKioku/actions/runs/49161359026) passed Windows testing, packaging and artifact upload at the same revision. Publication was skipped on the push trigger as intended. [MusicKioku-Windows artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49161359026/artifacts/16697746186), 52558989 bytes, GitHub-reported archive SHA-256 `12e21f17dd691559a61c5580af570edca9349645b1587cf572b97f7423d052ed`. Independent inspection passed: archive digest and all three asset checksums match, archive CRC checks passed (including both nested ZIPs), installer and portable application are Windows PE x64, BUILD.txt identifies the exact application and extension revisions, and the source archive comment identifies the build SHA. Source ZIP file count matches the Git tree (1144 blobs); nine selected source/configuration files match Git blob hashes after CRLF normalization. BUILD.txt is absent from both distributed ZIPs. The exact official binary has not been run interactively; the owner previously tested the maintenance preview.

## Publication preflight — passed

- [Release #9](https://github.com/Akai-Sin/MusicKioku/actions/runs/49166468788) passed on the temporary branch `release/verified-windows` at [5e74154](https://github.com/Akai-Sin/MusicKioku/commit/5e7415478205f055207b1e38a44883fd497d1287) with publication disabled. It verified the exact archive from #8, the four distribution file digests, the successful CI and packaging revisions, and the existing release ID, asset IDs and tag. SHA-256 of `SHA256SUMS.txt`: `ae1a8663bcfab976df189f37e9424be93e426be8488bfee2ece8d4646995ae70`.

## Official publication — complete

- [Release #10](https://github.com/Akai-Sin/MusicKioku/actions/runs/49167289919) passed on 2026-12-14 (Vietnam time) at workflow revision `5e7415478205f055207b1e38a44883fd497d1287`. After owner approval it promoted the exact Windows build from #8 and replaced the four previous assets on the [MusicKioku release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku).
- Verified the public tag advanced from `aef81b7` to `8f9725825b97afdaa015f203299d30ae69b7c85e`. Release notes link to the build and extension revisions. All four GitHub asset digests match the archived build. The temporary release branch was retired after publication.

| Historical asset | SHA-256 at publication |
| --- | --- |
| `MusicKioku-Portable.zip` | `dfb908242d87aec95f0574434e492e3aacd4ef7fe4256bb35599535ed3458761` |
| `MusicKioku-Setup.exe` | `8a6f7541230d769f3247de6c4b386e1f423c1ca02e4aab966d1dabe9dad377f9` |
| `MusicKioku-Source.zip` | `bac1a85eba6a5a678d968a3f46b8cea9aaa6b0454707151db9a50893dfa52b92` |
| `SHA256SUMS.txt` | `ae1a8663bcfab976df189f37e9424be93e426be8488bfee2ece8d4646995ae70` |

## HTTP 200 streaming and release workflow — merged and verified

- [CI #63](https://github.com/Akai-Sin/MusicKioku/actions/runs/49168924674) passed at `d3af386dddde5e46e55e9a7c680421f9d7e5a133`: Windows 941, Linux 940, macOS 934 tests passed, zero failures and 48 ignored on each. All five HTTP 200 regression tests passed on every platform. [Windows preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/49168924674/artifacts/16700997501) packaging passed; subsequently superseded by the CI #65 preview.
- Owner authorized fixing release tag synchronization in the same PR, separately from the streaming patch. The release workflow is now manual-only to avoid overlapping a release build with post-merge CI; default publish=false. Build is read-only, publication is a separate main-only job with explicit publish=true and contents write. Offline regression coverage checks preflight, source archive revision, checksum, tag lease ordering, unexpected assets, retry and first publication. Existing release ID and four version-free assets retained. Replacement is not atomic; a failed upload may leave a partially updated release and must be investigated before retry. No live publication or tag change is authorized in this PR.
- [CI #64](https://github.com/Akai-Sin/MusicKioku/actions/runs/49175992746) failed at `ddbf76de9f7676218ea818cf6cba09f4d7e3b930`: Rust tests passed on all three platforms; offline release tests on Ubuntu passed five of six, with one error in `test_local_checksums_and_source_revision` due to `hashlib.file_digest` requiring Python 3.11+. Windows preview packaging was skipped. Replace the unsupported helper with incremental SHA-256 using 1 MiB reads and add regression coverage for empty, short and multi-chunk files. The subsequent CI #65 confirmed the fix.
- [CI #65](https://github.com/Akai-Sin/MusicKioku/actions/runs/49180663432) passed at `66426bea8bfd48b35472b5ef0982226d7c0d6a6a`: Windows 941, Ubuntu 940, macOS 934 passed, zero failures and 48 ignored each. All five HTTP 200 regressions passed on each platform; all seven offline publication tests passed on Ubuntu. Windows preview packaging passed. Independently downloaded [preview artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49180663432/artifacts/16704941585) (41502196 bytes) and verified archive SHA-256 `034ddad4c475ef43c4a7b254f554f982300a6349568db0e72d365de80b7dfb80`, CRC of both ZIP archives, all manifest entries, Windows x64 PE installer and portable executable, app revision and extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`. Installer SHA-256 `2cf962604824ea3f75c5e805042e8a078c5a55581e006a7a08a7c73148252aea`. Preview delivered for owner testing; owner confirmed real-world testing and authorized continuation on 2026-12-14.
- [PR #10](https://github.com/Akai-Sin/MusicKioku/pull/10) merged into main at `236c8fa3015fc6ba20c02b759bda65952ec97d68` after owner confirmation of interactive testing. [Post-merge CI #66](https://github.com/Akai-Sin/MusicKioku/actions/runs/49183779938) passed: Windows 941, Ubuntu 940, macOS 934 tests passed, zero failures and 48 ignored each. Five HTTP 200 regression tests passed on every platform and seven offline release tests passed on Ubuntu. Branch-only preview packaging skipped by design.
- Sequential HTTP 200 now drains a buffered short final block correctly and retains bounded known-length streams up to the existing 160 MiB limit so backward seeks do not depend on refetching evicted data. No changes to the HTTP 206 Hi-Res parameters or audio output behavior.
- Development and post-merge validation for PR #10 are complete.

## Windows x64 release build — verified before publication

- [Release #11](https://github.com/Akai-Sin/MusicKioku/actions/runs/49193383051) passed on 2026-12-14 at `cc618b4f0e547e29535aa9b5e87e14d90a58be1f` on main with bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Only this status file changed since CI #66. Windows passed 941 application tests including five HTTP 200 regressions, plus three additional tests. No tests failed and 48 were ignored. All seven offline publication tests also passed locally.
- Verified the downloaded [MusicKioku-Windows artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49193383051/artifacts/16709792140) (52,567,901 bytes, SHA-256 `7545b8ab9a29e614ed7ca698da61b3b9d3fd79d32b83b76fe42abf8b43e8a93c`). ZIP integrity, build revisions, all manifest entries and both x64 PE headers passed. All 1,146 source files matched the checkout after line-ending normalization.
- Build #11 skipped publication. The following hashes apply only to that build. See #12 below for the official downloads.

| Build file | SHA-256 |
| --- | --- |
| `MusicKioku-Portable.zip` | `4088532fbcded08e50e47c55bec63803f56fef35cb48e5f6b45cc182549d3712` |
| `MusicKioku-Setup.exe` | `63517857147710b321738a856e989ba4a152f8b5a7163baeb04a3c2e56f4f219` |
| `MusicKioku-Source.zip` | `b11575a820e2030ce181fedb8c71960092f435992896291f816ebba95e9b5f84` |
| `SHA256SUMS.txt` | `c9280e6f4030cc99dcbb03eccad5ce1b160f289795e66dbd69a12ebfd3993511` |

## Official Windows x64 publication — Release #12

- On 2026-12-14 the owner authorized publication. [Release #12](https://github.com/Akai-Sin/MusicKioku/actions/runs/49195389577) rebuilt and published [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) at `cc618b4f0e547e29535aa9b5e87e14d90a58be1f` with bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 941 application tests including all five HTTP 200 regressions and three additional tests. Zero failed and 48 were ignored.
- Verified the public tag, stable release status, [artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49195389577/artifacts/16710129376) SHA-256 `8b0670e08d20066676117c714f56de00a9a819956d6a14e46781e8e98bed50f1`, ZIP integrity, source revision, both x64 PE headers and all four GitHub asset digests. The source archive matches #11. Use the hashes below for the rebuilt downloads.
- Publication is complete. Updates remain manual and automatic migration from earlier installations is unverified. Back up user data before upgrading. Follow the maintenance items below.

| Historical asset | SHA-256 at publication |
| --- | --- |
| `MusicKioku-Portable.zip` | `a3c43ee4f233ba388702273a31e4d981ae92c84e0043fb38fbcee4d9391906d5` |
| `MusicKioku-Setup.exe` | `6d755e078373b500c606f4c4d303ae8ddabe0faaf180aade350c395359432da8` |
| `MusicKioku-Source.zip` | `b11575a820e2030ce181fedb8c71960092f435992896291f816ebba95e9b5f84` |
| `SHA256SUMS.txt` | `62635535190674cf08bdcb7e8fd0fd68b245234b44ba2912ed3efeb42b05559f` |

## Windows MSYS2 configuration — merged and verified

- [PR #12](https://github.com/Akai-Sin/MusicKioku/pull/12) corrects the MSYS2 setup input to `msystem: UCRT64` in CI preview and release packaging. Release #12 had warned that the previous input was ignored. Both YAML configurations were parsed and compared locally. Only the input names changed.
- [CI #67](https://github.com/Akai-Sin/MusicKioku/actions/runs/49200241344) passed at `e7c170fb15193c1ce561d8feab0a39c62e6ae149`. Windows passed 941 tests, Ubuntu 940 and macOS 934, with zero failures and 48 ignored per platform. Seven offline release tests passed locally and on Ubuntu.
- [CI #68](https://github.com/Akai-Sin/MusicKioku/actions/runs/49200834720) passed at `624339df4f0767fa6ce6f1b374baee6b8f7c3afe` after the status update. All three platforms repeated the same pass and ignore counts with zero failures. Ubuntu passed all seven offline release tests again.
- The preview job skipped the PR branch by design. [PR #12](https://github.com/Akai-Sin/MusicKioku/pull/12) merged at `45fb05c8e37d53b8ced747bf3394981ca9997798`. [CI #69](https://github.com/Akai-Sin/MusicKioku/actions/runs/49201672581) passed on that commit with 941 Windows, 940 Ubuntu and 934 macOS tests, no failures and 48 ignored on each. All seven offline publication tests passed on Ubuntu. The branch-only preview was skipped.

## Windows x64 publication — Release #13

- [Release #13](https://github.com/Akai-Sin/MusicKioku/actions/runs/49202433182) built and published [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) on 2026-12-14 at `45fb05c8e37d53b8ced747bf3394981ca9997798` with bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Only the workflows and status document changed since #12. Windows passed 941 application tests and three additional tests, with zero failures and 48 ignored. The release log confirmed `MSYSTEM: UCRT64` without the previous invalid input warning.
- Verified the stable tag, release notes, [artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49202433182/artifacts/16713694547) SHA-256 `16d6371bad006be45179268e863bf92b02e043753823d837abee436dfa75dee7`, ZIP integrity, source contents, both x64 PE headers and all four public digests. The Node.js 20 deprecation warning remains. Review compatible action upgrades during future maintenance.

| Historical asset | SHA-256 at publication |
| --- | --- |
| `MusicKioku-Portable.zip` | `ff50c1bc2af4139e13c1a4755c9bfce2eeb454612b695196d5a2a3b91a7cff04` |
| `MusicKioku-Setup.exe` | `f19daf53f97eda35ed0fa50e18902b2c26769e6f6605d9d1391bae2f8efd52bb` |
| `MusicKioku-Source.zip` | `0f7b7ef02270cb229b1d91d2c7ddefb4552f4b15801ef962fb9ae20a43155604` |
| `SHA256SUMS.txt` | `ea6b626402e98f6ad5a28113d9f5de60ad85924701a8d723c9299e481ceb0119` |

## Windows defaults and extension notices — merged

- [CI #70](https://github.com/Akai-Sin/MusicKioku/actions/runs/49929850406) passed for [PR #14](https://github.com/Akai-Sin/MusicKioku/pull/14) at `47b6e2ce08ab5ab06d95644629234f0ac54a68eb`. Windows passed 943 tests, Ubuntu 942 and macOS 936, with 48 ignored on each platform. Seven offline publication tests and four Windows installer tests passed, including the directory case upgrade check.
- Verified the [Windows x64 preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/49929850406/artifacts/17060394266) with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. The archive digest and all SHA-256 entries matched. Both executables are x64 PE files. All 13 installer payload files matched the portable build. Setup SHA-256 `c495364cc7662c8eb24edc0a33c48733bf2dc055850d7aa1829646d165a7e9e3`.
- [CI #71](https://github.com/Akai-Sin/MusicKioku/actions/runs/49935402044) passed at `bb95f8eee0bbc5fda1a64f5730c882e596359424` after the status update. Counts were unchanged on all three platforms. All four installer tests and seven offline publication tests passed. The [latest Windows x64 preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/49935402044/artifacts/17064311440) pins the same extension revision as #70. Verified the archive digest, SHA-256 manifest, both x64 executables and all 13 payload files against the portable ZIP. Setup SHA-256 `61e06ace45d7c4b8a91c83f6886882e09627f11f86669357897bdf9664398649`.
- Fresh profiles start at 100% and saved volume survives upgrades. The host logs verification, pairing, auth result and status notices without showing toasts. Default Windows folders use `MusicKioku` under Local and Roaming.
- The owner confirmed all four requested changes passed manual testing on the CI #71 Windows preview. [PR #14](https://github.com/Akai-Sin/MusicKioku/pull/14) merged into main at `c4269829024f30855961d0cef7afe93c050a3144` on 17 December 2026.
- [CI #72](https://github.com/Akai-Sin/MusicKioku/actions/runs/49941700660) passed on that merge with 943 Windows, 942 Ubuntu and 936 macOS tests, zero failures and 48 ignored per platform. All seven offline publication tests passed. The PR-only preview job skipped main as expected. The Node.js 20 action warning remains. The owner authorized a Windows x64 build and publication after CI.
- [CI #73](https://github.com/Akai-Sin/MusicKioku/actions/runs/49942599820) passed at `3e6c854ffab885bb14cef1788f2c85a9c3426ddb` after the documentation update. Windows passed 943 tests, Ubuntu 942 and macOS 936, with zero failures and 48 ignored per platform. Seven offline publication checks passed. The preview was skipped on main. The Node.js warning persists. Next at this checkpoint was the authorized release workflow.

## Official Windows x64 publication — Release #14

[Release #14](https://github.com/Akai-Sin/MusicKioku/actions/runs/49943490181) published [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) on 17 December 2026 at `89a0abad1cdbcca73d1bd0247000408b06dba75d` with bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. The release runner passed 943 Windows application tests and four installer tests with zero failures and 48 ignored application tests.

Verified the stable tag, release notes, [artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/49943490181/artifacts/17067656314) SHA-256 `6a65f8192b9d13edff54845dd7b992062848d1217b19f0391b354e995bcb9dd5`, source revision, ZIP integrity, x64 PE headers and all four public digests. All 13 embedded files matched the portable ZIP. The owner manually tested the preview. There is no independent Defender result for this final installer. Review the Node.js 20 action warning during future maintenance.

| Published file | SHA-256 at publication |
| --- | --- |
| [MusicKioku-Portable.zip](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Portable.zip) | `60d9bfec92674a533f3bdd643b654aea41e2bd6101f582675cde1ff15a925c40` |
| [MusicKioku-Setup.exe](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Setup.exe) | `b9e6425bd5baceb69fadb2fbd95f1d7fa2af2e80bc8c8c745278f974788d6a33` |
| [MusicKioku-Source.zip](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/MusicKioku-Source.zip) | `0e4879d54dca1f2843a498121986ee71a45072ab391edbe792cee8b1538e4b52` |
| [SHA256SUMS.txt](https://github.com/Akai-Sin/MusicKioku/releases/download/MusicKioku/SHA256SUMS.txt) | `734b0ab79cb3eb813f19cc8fbbf498409be01d999a6419b251aa222c197cbb56` |

## Extension notifications — merged

[PR #15](https://github.com/Akai-Sin/MusicKioku/pull/15) keeps every extension notice in the extension logs, including FLAC Bridge Multi notices during audio source lookup. Interactive sign-in and native application messages remain available.

[CI #74](https://github.com/Akai-Sin/MusicKioku/actions/runs/50386254765) passed at `cff48a7f6f645a4e13962492130411cb9af8b240`. Windows passed 943 tests, Ubuntu 942 and macOS 936, including the log-only regression test on each platform. Each platform ignored 48 tests. Seven offline publication tests and four installer tests passed.

Verified the [Windows x64 preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/50386254765/artifacts/17270045942) with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Archive digest, checksums, PE headers and all 13 embedded files matched expectations. Installer SHA-256 `1fac20e4851338a591c9d3c03277dd756182fe31330513741073e48025f421c9`.

The owner confirmed manual Windows testing passed and authorized merge and publication. PR #15 merged at `1e72ee0d01c8a1c7c6fa36212e62e29c9995c890`. [Post-merge CI #75](https://github.com/Akai-Sin/MusicKioku/actions/runs/50396567119) passed on that commit with 943 Windows, 942 Ubuntu and 936 macOS tests, including the extension notification regression. Each platform ignored 48 tests. All seven offline publication tests passed. The preview job was skipped on main. The next step at this checkpoint was the approved Windows x64 release.

## Official Windows x64 publication — Release #15

[Release #15](https://github.com/Akai-Sin/MusicKioku/actions/runs/50397922526) published [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) on 19 December 2026 (Vietnam time) from `8d70438341593e5fdfdd95178ee1b30e985cf5a7` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 943 application tests and four installer tests with zero failures and 48 ignored application tests. The publisher verified all four public assets against the build and the stable tag resolves to the release commit. [Build artifact](https://github.com/Akai-Sin/MusicKioku/actions/runs/50397922526/artifacts/17271684146) SHA-256 `4824046ee07c1f9548d617cbd0138ca661c9a45f9c7df8201360a85cf8eb86d1`. Manual testing covered the preview. Publication is complete.

## Remaining work

- Dependency maintenance: run Cargo Audit manually during authorized maintenance, record the audit database revision and warnings, and verify vendored code separately. Follow [SECURITY.md](SECURITY.md) and do not dismiss unresolved advisories just to obtain a green status.
- Extension Resolution is the owner-selected next development area, but implementation is deferred until explicit authorization. Do not start profiling, branch creation or code changes for that work yet. Preserve the current 6-worker, 1 MiB HTTP range configuration and one-track preload.

## CI synchronization

This archive previously tracked completed CI runs. For updates approved by the owner and merged into `main`, record outcomes, limitations and next steps in [PROGRESS.md](development/PROGRESS.md). The push workflow ignores changes limited to README.md and docs/**. Pull requests evaluate the full diff against the base, so a status-only commit on a code PR can still start CI, as happened in #71.

## Release 21

**24 December 2026 · Windows x64 · Refined sidebar optical alignment**

[Release #21](https://github.com/Akai-Sin/MusicKioku/actions/runs/51533446613) completed at 07:31:55 UTC and updated the [stable release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in place at [`313147e1ab420d72e46b45b06af593e48e150f69`](https://github.com/Akai-Sin/MusicKioku/commit/313147e1ab420d72e46b45b06af593e48e150f69). The release ID `494790812` and author `Akai-Sin` (user ID `199075679`) remain unchanged. This is the Latest public release, not a draft or prerelease. The stable tag points to the build commit, incorporating [PR #23](https://github.com/Akai-Sin/MusicKioku/pull/23) and the six refreshed native README screenshots, including the actual local FLAC Song Info capture.

Windows passed 949 application tests with zero failures and 48 ignored; the revised mascot geometry regression passed. All four installer tests passed. The publisher verified the stable tag and all four assets. The [Windows release archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51533446613/artifacts/17746349228) was independently downloaded and matched SHA-256 `8eef8aa5dcba0107fcc8af17d457f7ffee5212a5645314b0c246422dee2c75da`. The build pinned extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`.

- Both the installer and portable executable have x64 PE headers. Both public ZIP archives passed CRC checks. The portable archive has 14 entries, including eight extension files across four manifests. `BUILD.txt` identifies the exact application and extension revisions.
- The source ZIP contains 1,299 entries, identifies the exact release commit and contains the three-point mascot geometry change, updated documentation and gallery.
- All four downloaded public asset byte streams matched their corresponding files inside the verified CI archive and GitHub's reported digests. The manifest matched all three package checksums. The first source download was incomplete; a full retry matched the advertised 13,688,578-byte length, checksum and CI copy, and passed CRC validation. This was a resolved transfer problem, not a release file defect.

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `2f9768e2e1900fa6356f6b5fb475c56690b13ccdfe00419153ee19f45b545d50` |
| MusicKioku-Portable.zip | `7cdd233be2ae336d95f103e94b9fe3ec38b7d829707a08ee0d7ca7c6f7434a73` |
| MusicKioku-Source.zip | `1b1851e150cc0807e753515f39e3c829875dd224335d8994fc6b75519b275d02` |
| SHA256SUMS.txt | `619a478047743a36c33426d150e1f08aa1e9b639141585f2fdc34fb9c90aab7c` |

The owner approved the native preview captures and explicitly authorized merging and publication. A separate manual Windows runtime review of PR #23 or the final built executables was not reported. The Linux capture and local FLAC test do not establish Windows runtime or live provider behavior. This publication record was added after the build and is not included in the released source ZIP.

## 2026-12-24 · Sidebar mascot alignment refinement and native README captures

The owner approved the final screenshot preview, explicitly requested merging [PR #23](https://github.com/Akai-Sin/MusicKioku/pull/23) and separately authorized updating the official release on 24 December 2026. The change merged at [`f0c1ed0bc6746139eff82ff2a1e9f411db1025f6`](https://github.com/Akai-Sin/MusicKioku/commit/f0c1ed0bc6746139eff82ff2a1e9f411db1025f6). Only `src/ui/shell.rs` changed: the paint rectangle is raised three logical points above the original layout, two more than Release #20. The 32-point layout, artwork, horizontal gap, text, home hit target, fade and both service selections stay unchanged.

| Stage | Revision | Verified result |
| --- | --- | --- |
| [CI #97](https://github.com/Akai-Sin/MusicKioku/actions/runs/51525417129) | `0d77ba68ea5c02449ce788ae02fe707fa52474a7` | Windows 949, Ubuntu 948, macOS 942 passed; zero failures and 48 ignored each. The revised geometry regression passed on all three platforms. Ubuntu passed 12 offline publisher tests, and the Windows preview job passed 949 application tests plus four installer tests. |
| [Post-merge CI #98](https://github.com/Akai-Sin/MusicKioku/actions/runs/51532117097) | `f0c1ed0bc6746139eff82ff2a1e9f411db1025f6` | Windows 949, Ubuntu 948, macOS 942 passed; zero failures and 48 ignored each. The revised geometry regression passed on all three platforms; all 12 offline publisher tests passed on Ubuntu. The branch-only Windows preview installer was skipped on main. |

The [Windows preview archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51525417129/artifacts/17744958044) has GitHub-reported SHA-256 `81cbe237573fc4c133f4830efab16231d80a6a9f3ef1967558557f0c2cd412c5`. The user approved the native preview images; no separate manual Windows runtime confirmation was reported for this revision.

**Native visual evidence.** Six full-window PNGs were freshly captured from the locked PR #23 native build on Debian 13 Linux with Rust 1.100.1, Xvfb and Mesa llvmpipe, using the existing `YTM_SCRIPT` framebuffer hook at 125% scale, 1570 × 1110. The exact captures below replace the README gallery in both languages. The hero is byte-identical to the previous native capture because the Now Playing overlay hides the sidebar; the five other files have changed.

| Capture | Native view | SHA-256 |
| --- | --- | --- |
| [hero-demo.png](https://github.com/Akai-Sin/MusicKioku/blob/313147e1ab420d72e46b45b06af593e48e150f69/docs/screenshots/hero-demo.png) | JANE DOE, Now Playing and Japanese display sample | `b2bd0f8451d027a63d97355e42501a7e1a1c0e1fbede1278458eba590c969642` |
| [youtube-music-home.png](https://github.com/Akai-Sin/MusicKioku/blob/313147e1ab420d72e46b45b06af593e48e150f69/docs/screenshots/youtube-music-home.png) | YouTube Music Home | `0a5c9932d48d7c75169f6dc0f6f6e71e475691d5e43ce973ed5d68a363facb9c` |
| [queue-mix-modes.png](https://github.com/Akai-Sin/MusicKioku/blob/313147e1ab420d72e46b45b06af593e48e150f69/docs/screenshots/queue-mix-modes.png) | Up Next and queue mix modes | `e8d1d91b12468041a9dbfea3f28db217b73721827e5edbe4be18d6dd248024cf` |
| [audio-bitperfect-automix.png](https://github.com/Akai-Sin/MusicKioku/blob/313147e1ab420d72e46b45b06af593e48e150f69/docs/screenshots/audio-bitperfect-automix.png) | Playback settings | `ad0ac513c4ebf45cac4aacf837e6789d4f64f7609793421006212e1cec5695d2` |
| [song-info-stream.png](https://github.com/Akai-Sin/MusicKioku/blob/313147e1ab420d72e46b45b06af593e48e150f69/docs/screenshots/song-info-stream.png) | fragrance by Mahiru, live local stream telemetry | `c4d53aa4f3b6105184a53b88d331d4b2e56451f052d29fa606296f0b3fc18813` |
| [extension-store.png](https://github.com/Akai-Sin/MusicKioku/blob/313147e1ab420d72e46b45b06af593e48e150f69/docs/screenshots/extension-store.png) | Installed extensions | `9bf5649cf14135d56d070ffb05f7c7d0969f85832f47f294174df8fb67ec87b0` |

The five views other than Song Info use offline image-only metadata and paused sample sessions. The actual Song Info was captured using an owner-authorized FLAC file served from a local compatible HTTPS fixture through the unchanged bundled Lossless FLAC extension pinned at `c349ad06f6fbdfb402e5714dcc324d4505924387`. The application reports 24-bit/48 kHz stereo, 1855 kbps, Pinned Balanced (~576 KiB), and 100% downloaded (183/183, 45.6 MB). The local endpoint served 52 real ranges spanning the entire 47,772,854 bytes. Host and latency describe this local test, not a live provider. Only the approved screenshot was committed; no audio file or private runtime data was included. See [capture details](architecture/UI_UX.md#readme-screenshots).

At this pre-publication checkpoint, Release #20 still supplied the official downloads. The separately authorized publication then completed as [Release #21](#release-21).

## 2026-12-24 · Native README screenshot refresh

The six full-window README PNGs were recaptured directly from the native application at [`1d5c25ab25167dde31315ded90fed7b2498a7bac`](https://github.com/Akai-Sin/MusicKioku/commit/1d5c25ab25167dde31315ded90fed7b2498a7bac), after the sidebar mascot optical alignment. The locked application build completed on Debian 13 Linux. The existing `YTM_SCRIPT` framebuffer capture hook saved each image at 1570 × 1110 pixels (125% scaling); all six were visually checked. They share the default theme and use disposable signed-out profiles, cached J-pop metadata and album-cover images, paused local sample sessions and no protected song lyrics, streamed audio or live account data. The eight installed extension files (including four manifests) match the pinned extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`.

| Capture | Native view |
| --- | --- |
| [hero-demo.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/hero-demo.png) | JANE DOE, Now Playing and Japanese display sample |
| [youtube-music-home.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/youtube-music-home.png) | YouTube Music Home |
| [queue-mix-modes.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/queue-mix-modes.png) | Up Next and queue mix modes |
| [audio-bitperfect-automix.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/audio-bitperfect-automix.png) | Playback settings |
| [song-info-stream.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/song-info-stream.png) | Song Info and source selection |
| [extension-store.png](https://github.com/Akai-Sin/MusicKioku/blob/ea3f3a0dd89d483a261816a301b6e3a63eccf14a/docs/screenshots/extension-store.png) | Installed extensions |

At this historical checkpoint, both READMEs pointed to these captures. The table links are pinned to that gallery revision; later captures supersede them. No application code, release tag or published assets changed. See [UI capture details](architecture/UI_UX.md#readme-screenshots); this is documentation verification, not a new Windows runtime or streaming test.

## Release 20

**24 December 2026 · Windows x64 · Sidebar mascot optical alignment**

[Release #20](https://github.com/Akai-Sin/MusicKioku/actions/runs/51514106547) updated the [stable release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in place at [`c596e1af1bcca207285e287b44e31038f5a80eca`](https://github.com/Akai-Sin/MusicKioku/commit/c596e1af1bcca207285e287b44e31038f5a80eca). Release ID `494790812` and author `Akai-Sin` (user ID `199075679`) were unchanged. The release is Latest, not a draft or prerelease; the stable tag resolves to the build commit. The build incorporates the approved [PR #22](https://github.com/Akai-Sin/MusicKioku/pull/22) and its synchronized documentation.

Windows passed 949 application tests with zero failures and 48 ignored, including the new mascot geometry regression. All four installer tests passed. The [Windows release archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51514106547/artifacts/17738838688) matched SHA-256 `7d8149fa571de9e4b58be3e0429d5daf02605c8c57abfecb39bfccfe71a00982`.

- Both executables are x64 PE binaries and contain all seven approved icon sizes. All 13 installer payload files match the portable package.
- All eight bundled extension files match the pinned extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`.
- Both ZIPs passed CRC checks. The source ZIP comment identifies the exact release commit; its 1,172 Git blobs match the checked-in source and include both README languages and the native Linux [sidebar close-up](https://github.com/Akai-Sin/MusicKioku/blob/c596e1af1bcca207285e287b44e31038f5a80eca/docs/screenshots/sidebar-brand.png), SHA-256 `75694a6cfbe2e0f01e585acc789a0a4c8fff3aae713ef8a229e118c2f30fcaba`.
- All four downloaded assets matched GitHub's reported digests and the package manifest where applicable. SHA-256 verification is recorded below.

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `610b99cd3866b2c6494abfceb85189c7a0efcd31c8b1eb9bf9a1a3148d48d837` |
| MusicKioku-Portable.zip | `88812d2f600535d68e297978983f515deb6450c6149391e2bf0e20a30459bab9` |
| MusicKioku-Source.zip | `80188ba6d6ceb79f866ecde62d40d861f1ebb3b83ed7f08951a75144742a8e93` |
| SHA256SUMS.txt | `466fb10aab130f34f386094b8acdbc107a0034115aa4d335d8584d9e3ceb8fda` |

The owner confirmed successful real Windows testing of the PR #22 preview before approving publication. The final release was rebuilt and its files checked independently, but a separate manual runtime review of the final Windows executables was not performed. This publication record was added after the build and is not included in the released source ZIP.

## 2026-12-24 · Sidebar mascot optical alignment

The owner confirmed successful real Windows testing of [PR #22](https://github.com/Akai-Sin/MusicKioku/pull/22) and separately approved merging and updating the stable release on 24 December 2026. The PR was merged into `main` at [`ae2a4a5e98a410aa7a267631b32442393e7b7217`](https://github.com/Akai-Sin/MusicKioku/commit/ae2a4a5e98a410aa7a267631b32442393e7b7217). Only `src/ui/shell.rs` changed: the approved mascot moves up one logical point at paint time while its square layout, wordmark spacing, artwork, click target and shared service behavior stay unchanged. The geometry regression test verifies the offset, dimensions and horizontal position.

| Stage | Revision | Verified result |
| --- | --- | --- |
| [CI #95](https://github.com/Akai-Sin/MusicKioku/actions/runs/51502589393) | `e8577ceacc0d7dff220f57e4256f4d0a1dd0d4f8` | Windows passed 949 tests, Ubuntu 948 and macOS 942. Zero failures and 48 ignored on each. The new geometry test passed on all three platforms. Ubuntu passed all 12 offline publisher tests and Windows preview packaging passed all four installer tests. |
| [Post-merge CI #96](https://github.com/Akai-Sin/MusicKioku/actions/runs/51512301019) | `ae2a4a5e98a410aa7a267631b32442393e7b7217` | Windows passed 949 tests, Ubuntu 948 and macOS 942. Zero failures and 48 ignored on each. The new geometry test passed on all three platforms and Ubuntu passed 12 offline publisher tests. The branch-only preview installer was skipped on `main`. |

The [Windows preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/51502589393/artifacts/17735568456) used extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. GitHub reported the archive digest below. The preview workflow verified the package checksums, both x64 PE headers and all 13 installer payload files against the portable package.

| Preview file | SHA-256 |
| --- | --- |
| Archive | `06e18f7ec60474881cfc0712857dd75cf392372c925796e16826fe2d98697f59` |
| MusicKioku-Setup.exe | `4dfece66b6505bbd13f28a633f96f42a444fb38efdf8a5f63c12335e8cec6ebe` |
| MusicKioku-Portable.zip | `114610b2c06e2ffc57a286a502252a00d71a5fee7ae649865794ceedcce1e800` |

**Native visual verification.** The exact preview head and its parent `2d43d42123ad700fd2c3d21540f597fd1350141b` were built separately on Debian 13 Linux x86_64 with Rust 1.100.1, the locked dependencies and a debug profile. The native app ran on Xvfb with Mesa llvmpipe OpenGL 4.5. The 1200 × 780 framebuffers were captured by the application's `YTM_SCRIPT` hook in fresh, signed-out profiles with output muted and service requests blocked by a loopback proxy. The 219 × 45 [corrected header](https://github.com/Akai-Sin/MusicKioku/blob/c596e1af1bcca207285e287b44e31038f5a80eca/docs/screenshots/sidebar-brand.png) is an unscaled pixel crop, not a simulated UI. The header matched pixel-for-pixel between YouTube and Spotify; comparing with the parent build, only pixels in the mascot region changed and the best match was a one-pixel upward translation. The menu and wordmark were pixel-identical. This capture does not establish playback, service access, hardware-accelerated rendering or any Windows behavior. Separately, the owner reported real Windows testing of the preview was satisfactory on 24 December; details of individual manual checks were not independently observed.

At this pre-publication checkpoint, Release #19 was still the official download. The separately authorized publication then completed as [Release #20](#release-20), following the [owner publication procedure](operations/RELEASE.md).

## Release 19

**23 December 2026 · Publisher verification**

The owner authorized reissuing build #19. [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) is now marked Latest under `Akai-Sin` (release ID `494790812`). The tag still points to `8aff6d9d9d63b33038083644eb1830e475c09b14`. The description matched after normalizing line endings. All four download URLs and SHA-256 digests matched the previous release. No rebuild was needed.

[Publisher maintenance](https://github.com/Akai-Sin/MusicKioku/commit/1f81e184458f492d4a5cd1926eaad877b215f08a) disabled automatic release creation by the bot. All 12 offline release tests passed locally. [CI #94](https://github.com/Akai-Sin/MusicKioku/actions/runs/51367939990) passed on Windows, Ubuntu and macOS. The preview installer job was skipped on main.

**23 December 2026 · README captures on main**

The [README gallery](https://github.com/Akai-Sin/MusicKioku/commit/3d749f0c8d948d0eecd7fe4b1601f8c14e0ff2b5) update replaced all six PNGs after the build. Both languages use the same Linux captures with the default theme, sample data and Apple Music artwork. The source ZIP below retains the previews from the original build. The later gallery and publisher checks are on `main`. Neither change altered the Windows binaries.

**23 December 2026 · Windows x64 · Pixel Midnight Memory**

[PR #21](https://github.com/Akai-Sin/MusicKioku/pull/21) updated the desktop app, installer, sidebar, classic badge and web assets using the approved 1254 × 1254 PNG. Both README headers use the default icon. Four of the six previews show the sidebar and received the same artwork.

| Stage | Revision | Verified result |
| --- | --- | --- |
| Merge and [CI #93](https://github.com/Akai-Sin/MusicKioku/actions/runs/51305159149) | [`fb76c7feae0198b521943d63182a5b4bb3fe1907`](https://github.com/Akai-Sin/MusicKioku/commit/fb76c7feae0198b521943d63182a5b4bb3fe1907) | Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform ignored 48 tests. Ubuntu also passed 10 offline publication tests. The preview installer job was skipped on `main`. |
| [Release #19](https://github.com/Akai-Sin/MusicKioku/actions/runs/51306435494) | [`8aff6d9d9d63b33038083644eb1830e475c09b14`](https://github.com/Akai-Sin/MusicKioku/commit/8aff6d9d9d63b33038083644eb1830e475c09b14) | The build included the updated READMEs and screenshots. Windows passed 948 application tests and 4 installer tests. The publisher updated the [MusicKioku tag and downloads](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku). |

The [Windows build archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51306435494/artifacts/17652997457) matched SHA-256 `bc5d8fb3c172b5c81bf9eaa5c21bf6f4207a1935e5b835e208f6d7c8d3653f69`. The build used extension commit `c349ad06f6fbdfb402e5714dcc324d4505924387`.

- The application and installer each contain all seven approved icon sizes.
- All 13 installer payload files match their portable counterparts. All eight bundled extension files match Release #18.
- The source ZIP contains both READMEs and all six previews. It captures the release commit, so later verification notes appear only on `main`.
- All four public SHA-256 digests match the build. The table below applies to Release #19.

**Windows UI testing** — On 23 December 2026, the owner confirmed completion of the full Windows interface review for this update. This manual confirmation is separate from CI and package verification. See the [Windows checklist](operations/TESTING.md#manual-windows-checks).

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Portable.zip | `4f9e802f0ab0a88f7b975fec391350ffe001d487fe7bd7ed265eb8e83be7cf01` |
| MusicKioku-Setup.exe | `b5c570534b1432fcea5fff0e6f025474daf33e4524438ea60c44a23bc7333515` |
| MusicKioku-Source.zip | `ee73ca272ad4a03ccc66a40325bc6b48ab09db4097f96550c81b3192d98faf3d` |
| SHA256SUMS.txt | `5537bff8a83478d6483b96997a03e04cb10f031a634fb768fb83209e8c9ddb7f` |

## 2026-12-23 · Documentation policy

The owner requested the [documentation rule](agent/RULES.md#documentation-after-merge) on main. [CI #90](https://github.com/Akai-Sin/MusicKioku/actions/runs/51249505875) passed at `91ca263161d68ef8e42f3869ce18f45ef06c826a`. Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform had zero failures and 48 ignored tests. All ten offline publisher tests passed. The preview installer was skipped on main. This documentation change leaves Release #18 unchanged.

## 2026-12-23 · Pixel Midnight Memory published

[Release #18](https://github.com/Akai-Sin/MusicKioku/actions/runs/51239530099) updated the [stable Windows x64 release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) at `4e90e0220426b9aefa3ce892c1e49b3a4e84fa05` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 948 application tests and four installer tests with zero failures and 48 ignored application tests. The publisher verified the tag and all four asset digests.

The [downloaded archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51239530099/artifacts/17624607689) matched SHA-256 `3a548e55d7e307aa1e88a76452467d5f72d4c9ea4d1ac3e6f854d2909d86e025`. Both executables contain all seven approved icon sizes. The 13 installer files match the portable package and all eight extension files match Release #17. The source ZIP identifies the release commit and includes the verified logo assets and both READMEs. Native Windows visual inspection remains unverified.

| Public asset | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `e2b6349078ed74f5c57a348f168cffcb607173455bfe0fe16e38f18958b40528` |
| MusicKioku-Portable.zip | `618a7ca0bffe9457b965bc9dd219a503a11ef289b5bb525c2eadc35f8bc9cf18` |
| MusicKioku-Source.zip | `c2924ee9f3e3368d0a456e3d964b61945c1ba8e376b99cd50bc550adce7b90ab` |
| SHA256SUMS.txt | `11c10f7f908600e74813aef367bcb3448f40c8257d613b0d6687d280bcc7b800` |

## 2026-12-23 · Pixel Midnight Memory merged

The owner approved merging [PR #20](https://github.com/Akai-Sin/MusicKioku/pull/20) and updating the stable release. [CI #89](https://github.com/Akai-Sin/MusicKioku/actions/runs/51238554804) passed on main at `4cecba9b3daacfac34870304dd5b70ac04ce19fb`. Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform had zero failures and 48 ignored tests. All ten offline publisher tests passed. Preview packaging was skipped on main. The next step at this checkpoint was the authorized Windows x64 release.

## 2026-12-23 · Pixel Midnight Memory Windows preview

[PR #20](https://github.com/Akai-Sin/MusicKioku/pull/20) updates the sidebar, default application and installer icons, both README logos, site artwork and Discord badge. Explicit alternative icons and service selectors remain available.

[CI #88](https://github.com/Akai-Sin/MusicKioku/actions/runs/51217889286) passed on `a4d845c9b7282dd79551a19b40c93236d1e87c9c` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 948 tests, Ubuntu 947 and macOS 941. Each platform had zero failures and 48 ignored tests. All four installer tests and ten offline publisher tests passed.

The [preview archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51217889286/artifacts/17617411749) matched the GitHub digest. Both x64 PE resource tables contain all seven expected icon sizes. The app embeds the new sidebar image and default badge. All 13 payload files matched the portable build and all eight extension files matched Release #17.

| Preview file | SHA-256 |
| --- | --- |
| Archive | `4c52fffe8369b8e69a7959aae655f03edd2c2f5bcf8bff7c14b694fc3be8bfd9` |
| MusicKioku-Setup.exe | `583ec2c0b150b6c8f42d625110f941e2278eca9d5486ca806f2461c3b7c1b419` |
| MusicKioku-Portable.zip | `4adc992214dfdf20254c63af078bbe19f46248ec8211d358076445b1a52a654f` |

At preview time, Release #17 was current and the public Discord badge still referenced the previous image on main. The owner reviewed simulated layouts. Native Windows visual inspection was not independently verified.

## 2026-12-23 · Release #17 · Sidebar branding for Windows x64

[Release #17](https://github.com/Akai-Sin/MusicKioku/actions/runs/51198570482) updated the [stable MusicKioku release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) from `f2f18732629b3ee24186e43803294d10c9c41373` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. The owner accepted the preview before publication. Windows passed 947 application tests and four installer tests. There were zero failures and 48 ignored application tests.

The downloaded [build archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51198570482/artifacts/17605369738) matched SHA-256 `d9eda7b383c76cd528276ff57dbc3b4cc0e6b73bd18fa49ee8a647010064b0cb`. The stable tag and source ZIP identify the same commit. Both executables are x64 and retain all seven original icon frames. The sidebar image matches the preview, all 13 installer payload files match the portable build and the eight extension files match Release #16.

The public download links and asset digests matched the build. The description retained the feature, download, installation and license sections. Publication is complete.

| Public file | SHA-256 |
| --- | --- |
| MusicKioku-Setup.exe | `bcdf2d2128da6462aaefa147c7a5aaa1939fd8a482539bc9994073ddeaccce99` |
| MusicKioku-Portable.zip | `611a0f385a372c9e1ae0c23570822317f5beac7e8113e3557c1550bd74f0e8f5` |
| MusicKioku-Source.zip | `8e2a713949742e53c945ec774abd10e3ac8a122cf268cf674e82d6218762f73c` |
| SHA256SUMS.txt | `897f30b182fcc1c67b7581092b4bad599738e4b47c274a6700498f351df99b10` |

## 2026-12-23 · Sidebar branding merged

The owner accepted the Windows preview from [CI #86](https://github.com/Akai-Sin/MusicKioku/actions/runs/51184687880) and approved both merging [PR #19](https://github.com/Akai-Sin/MusicKioku/pull/19) and updating the stable release. The only changes after the preview build were progress and task records.

[CI #87](https://github.com/Akai-Sin/MusicKioku/actions/runs/51197413502) passed on main at `d318098e3a57b96764bc92d20b87ad4e1f929b1f`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. All 10 offline publisher tests passed. Preview packaging was skipped on main. The next step at this checkpoint was the approved Windows x64 publication.

## 2026-12-23 · Sidebar Windows x64 preview

[Draft PR #19](https://github.com/Akai-Sin/MusicKioku/pull/19) enabled the existing preview job for the sidebar branch. [CI #86](https://github.com/Akai-Sin/MusicKioku/actions/runs/51184687880) passed on `944b111ef5bdfae4c52e82479ba09f5ed3141437` with extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. The 10 offline publication tests and four installer tests passed.

The downloaded [preview archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51184687880/artifacts/17604422363) matched the GitHub digest. Both executables are x64 and all 13 embedded installer files matched the portable build. The application contains the sidebar PNG. Both executables retain all seven original icon frames. The eight extension files matched Release #16.

| Preview file | SHA-256 |
| --- | --- |
| Archive | `2c9f7c2a00e3ef6c123afd6a41a3299b4af76f34ee94f13a17921597e32f37c9` |
| MusicKioku-Setup.exe | `111d5fc62654846e2dcee5d97d0f8d9960e05aa9e9ed68aafa50948ce53b2c91` |
| MusicKioku-Portable.zip | `afe45168418477fdc68174a663e0f729a5429ff3b887edca08c13cdb48f9d811` |

At this checkpoint the preview awaited review of both service selections, the home action and a narrow sidebar. The owner later approved the merge and Release #17.

## 2026-12-23 · Sidebar branding

The `ui/musickioku-sidebar-brand` branch uses a transparent sleeping cat and the MusicKioku name in the expanded sidebar for both services. The existing service switcher, home destinations and desktop icon are unchanged.

[CI #85](https://github.com/Akai-Sin/MusicKioku/actions/runs/51182603196) passed on `c116056bf8a76c3502f55fc69407b6e61be26689` by manual dispatch. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. All 10 offline publisher tests passed. The Windows preview installer job was skipped.

A local font metrics check covered 2,727 combinations of width, margins and font. The layout preview is a simulation. At this checkpoint, visual review and merge approval were pending. This revision was not published.

## 2026-12-23 · Extension documentation and release descriptions

[PR #18](https://github.com/Akai-Sin/MusicKioku/pull/18) clarified Songlink and Deezer requests, the local catalog cache and user-initiated WebView2 sign-in. The publisher now omits change notes on first publication, updates and retries. Rendering the current public description offline preserved its text after line-ending normalization.

[CI #83](https://github.com/Akai-Sin/MusicKioku/actions/runs/51137176483) passed at `8dc14bd2ebe25149f2ff74eac18e55a331f14620`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform had zero failures and 48 ignored tests. All 10 offline publisher tests passed. Preview packaging was skipped. The owner approved merging after CI passed and keeping Release #16 unchanged.

[Post-merge CI #84](https://github.com/Akai-Sin/MusicKioku/actions/runs/51140624331) passed on main at `fa0033bc66ec3924a6558b747f0e0436933bfcdf` with the same platform and publisher test counts, zero failures and no preview build. The stable tag, public description and all four asset digests matched Release #16. No publication or further action is needed.

## 2026-12-23 · Release #16 · Extension Resolution for Windows x64

[Release #16](https://github.com/Akai-Sin/MusicKioku/actions/runs/51131585283) published [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) from `b5e281728b722b6c7f6b124c90644bdcb8dfaa38` with bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 947 application tests and four installer tests with no failures and 48 ignored application tests. The stable tag and all four asset digests matched the build. The published description retains the established feature, download, installation and license sections. No real-world latency measurements were reported.

| Public file | SHA-256 |
| --- | --- |
| `MusicKioku-Portable.zip` | `cc7eaa60bd34ce2001ddf51df29018ebca4efd07fccf844361b528d6eda29821` |
| `MusicKioku-Setup.exe` | `7e8a7bda3d987ebf27f1f872cdd156d8ef8128a861ab8955c595c1f1362ebd65` |
| `MusicKioku-Source.zip` | `67d4763b7e4d1ecd188058c7a292bfa15cbfd5e9058c36a6ed734da7ef672ea0` |
| `SHA256SUMS.txt` | `8d0b81906905b7b5852f6570c6a68feffa7b6c850e1c45dca556f57322843d4d` |

The [build archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51131585283/artifacts/17578857533) has SHA-256 `78817b94c1fba79c86bd2b8dfa9bf7cdc575fdc4d26cc6c87cd8804ac937ab5c`. Publication is complete.

## 2026-12-23 · Extension Resolution merged

[CI #82](https://github.com/Akai-Sin/MusicKioku/actions/runs/51130364716) passed on the documentation update at `d7ae6da64ae50c3e8b588945d1a1c5acbedd8b9f`. Windows passed 947 tests, Ubuntu 946 and macOS 940. All platforms had zero failures and 48 ignored tests each. Ubuntu passed eight offline publication tests. Preview packaging was skipped on main. The approved release was ready to build.

The owner approved [PR #17](https://github.com/Akai-Sin/MusicKioku/pull/17) and requested publication. [Post-merge CI #81](https://github.com/Akai-Sin/MusicKioku/actions/runs/51129194057) passed at `91e0f2a444f3eca8ff384a84e9de29b3f7e065be`. Windows passed 947 tests, Ubuntu 946 and macOS 940. Each platform ignored 48 with zero failures. All eight offline publication tests passed. The preview installer was skipped on main as expected. Next step at this checkpoint was the approved Windows x64 release. No real-provider measurements were supplied.

[CI #80](https://github.com/Akai-Sin/MusicKioku/actions/runs/50983375555) tested `b5464b25713dd5615026b8fa11a6045c8ee4bed6` with the same application test counts, eight offline publication tests and four installer tests. All 13 embedded files matched the portable build. The [preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/50983375555/artifacts/17517315005) installer delivered for owner testing had SHA-256 `bfbae6e56b4e993ce2c0eb3c47f33886390629790906a368e39987c236aa2710`. This digest applies only to that preview.

## 2026-12-22 · Extension Resolution preview

[CI #79](https://github.com/Akai-Sin/MusicKioku/actions/runs/50975839344) at `5fa6bbe01fb3a2bb21ab6bc2b6218823fceb6db5` passed with 947 Windows, 946 Ubuntu and 940 macOS tests. Each platform ignored 48 tests and had zero failures. Eight offline publication tests and four installer tests passed. The regression suite covered identical concurrent lookups, cancellation, source exclusions, source pinning and HTTP 200 probes that do not wait for EOF.

The [Windows x64 preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/50975839344/artifacts/17514288500) bundled extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Artifact ZIP SHA-256 `89df47a66e23eeaf12699547491ac4a4b44d3e961df9fca3b023c1248e99af22`. The workflow checked the installer PE header. [PR #17 checks](https://github.com/Akai-Sin/MusicKioku/pull/17/checks) track the subsequent packaging verification for the same application source. At this checkpoint, manual playback, latency comparison and owner approval were pending.

MusicKioku Desktop is officially released and in active development. The owner authorized a separate preview branch, `perf/extension-resolution-preview`, from `744cd2cba165231d1c986e42105e5874bf13e60e`. This supersedes the earlier deferral. This preview left the public build unchanged. See [preview checks](operations/TESTING.md) and [tasks](development/TASKS.md).

## 2026-12-22 · Documentation relocation

Moved the public [security policy](SECURITY.md) and [contributor guide](CONTRIBUTING.md) to docs, [attribution](legal/NOTICE.md) and [privacy](legal/PRIVACY.md) to docs/legal, and [release history](development/CHANGELOG.md) and [translation instructions](development/TRANSLATING.md) to docs/development. The [agent guide](../AGENTS.md), [README](../README.md) and [license](../LICENSE) remain at the repository root.

[CI #78](https://github.com/Akai-Sin/MusicKioku/actions/runs/50973110227) passed on main at `3418baeda18fb48c18df616b43428860cddf1b8a`. Windows passed 943 tests, Ubuntu 942 and macOS 936. Each platform ignored 48 tests with zero failures. Ubuntu passed all eight offline publication tests, including the attribution link for new and reused notes. The branch-only Windows preview was skipped as expected. Local checks covered 270 internal links before this entry and verified the relocated files in a documentation archive.

The owner approved correcting the attribution link in the [published release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku). The release body changed only at that URL. The tag, target and four uploaded asset IDs and digests were unchanged. No new build was published. No corrective work remains for this move.

## 2026-12-22 · Documentation transition

The [agent guide](../AGENTS.md) now routes work by topic. This file tracks new results. [STATUS.md](#desktop-maintenance) preserves earlier CI logs, preview checks, publication records and historical hashes through Release #15. The documentation transition changes no application behavior.

### [CI #77](https://github.com/Akai-Sin/MusicKioku/actions/runs/50970968680) · Passed

Tested `8806c5103e8317594cef220a14d47aaabbe25daa` on main. Windows passed 943 tests, Ubuntu 942 and macOS 936. Each platform had zero failures and 48 ignored tests. Ubuntu also passed all seven offline publication tests. The Windows preview job was skipped as expected on main. No installer or manual playback test was produced by this run.

All 25 Markdown documents in the guide were accounted for. Local checks resolved 226 internal Markdown links across 28 changed files. No CI failure requires follow-up. Extension Resolution was still deferred at this checkpoint.

## Previous application and publication baseline

| Check | Revision | Result |
| --- | --- | --- |
| [CI #75](https://github.com/Akai-Sin/MusicKioku/actions/runs/50396567119) | `1e72ee0d01c8a1c7c6fa36212e62e29c9995c890` | Windows 943, Ubuntu 942 and macOS 936 passed. Each ignored 48. Seven offline publication checks passed. Preview skipped on main. |
| [Release #15](https://github.com/Akai-Sin/MusicKioku/actions/runs/50397922526) | `8d70438341593e5fdfdd95178ee1b30e985cf5a7` | Windows build and publication succeeded on 19 December 2026 (Vietnam). Four public assets verified. The owner manually tested the preview. |

These results apply to the listed revisions. [Tasks](development/TASKS.md) tracks remaining work. See [limitations](development/KNOWN_ISSUES.md) before interpreting a skipped job or audit result.


## Completed tasks through release 21

| State | Work | Next action or completion evidence |
| --- | --- | --- |
| Complete | Sidebar optical alignment refinement | The owner approved the final native captures and authorized merge and publication. [PR #23](https://github.com/Akai-Sin/MusicKioku/pull/23) merged at `f0c1ed0bc6746139eff82ff2a1e9f411db1025f6`. [CI #97](https://github.com/Akai-Sin/MusicKioku/actions/runs/51525417129) and [CI #98](https://github.com/Akai-Sin/MusicKioku/actions/runs/51532117097) passed. [Release #21](https://github.com/Akai-Sin/MusicKioku/actions/runs/51533446613) published at `313147e1ab420d72e46b45b06af593e48e150f69` under `Akai-Sin`; all four assets verified. Manual Windows runtime testing of this revision was not separately reported. See [verification](#release-21). |
| Complete | Sidebar mascot optical alignment | Owner confirmed successful real Windows preview testing. [PR #22](https://github.com/Akai-Sin/MusicKioku/pull/22) merged at `ae2a4a5e98a410aa7a267631b32442393e7b7217`. [CI #95](https://github.com/Akai-Sin/MusicKioku/actions/runs/51502589393) and [CI #96](https://github.com/Akai-Sin/MusicKioku/actions/runs/51512301019) passed. [Release #20](https://github.com/Akai-Sin/MusicKioku/actions/runs/51514106547) published at `c596e1af1bcca207285e287b44e31038f5a80eca` under `Akai-Sin`, with all four assets verified. Separate final-release manual Windows runtime review was not performed. See [verification](#release-20). |
| Complete | Official release attribution | [MusicKioku](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) shows `Akai-Sin`. All four digests matched build #21; the preceding reissue of build #19 also retained owner attribution. [CI #94](https://github.com/Akai-Sin/MusicKioku/actions/runs/51367939990) passed on all three platforms at `1f81e184458f492d4a5cd1926eaad877b215f08a`. Follow the [owner publication procedure](operations/RELEASE.md#release-author). |
| Complete | Native README screenshots | The lead image and all five feature screenshots were freshly captured from the refined native Linux app at `0d77ba6` and synchronized in both README languages. The final Song Info for fragrance shows actual local FLAC telemetry via the unchanged extension, not live provider access. See [capture details](architecture/UI_UX.md#readme-screenshots) and [verification](#2026-12-24--sidebar-mascot-alignment-refinement-and-native-readme-captures). |
| Complete | Pixel Midnight Memory artwork and publication | [CI #93](https://github.com/Akai-Sin/MusicKioku/actions/runs/51305159149) passed on all three platforms at `fb76c7feae0198b521943d63182a5b4bb3fe1907`. [Release #19](https://github.com/Akai-Sin/MusicKioku/actions/runs/51306435494) published at `8aff6d9d9d63b33038083644eb1830e475c09b14`. See [package checks and hashes](#release-19). |
| Complete | Windows UI review | The owner confirmed full Windows interface testing on 23 December 2026. See the [Release #19 record](#release-19). |
| Complete | Documentation policy | [CI #90](https://github.com/Akai-Sin/MusicKioku/actions/runs/51249505875) passed at `91ca263161d68ef8e42f3869ce18f45ef06c826a`. Apply the [workflow](agent/WORKFLOW.md) to future updates. |
| Complete | Initial Pixel Midnight Memory rollout | [CI #89](https://github.com/Akai-Sin/MusicKioku/actions/runs/51238554804) passed on all three platforms at `4cecba9b3daacfac34870304dd5b70ac04ce19fb`. [Release #18](https://github.com/Akai-Sin/MusicKioku/actions/runs/51239530099) published and verified at `4e90e0220426b9aefa3ce892c1e49b3a4e84fa05`. See [progress](#2026-12-23--pixel-midnight-memory-published). |
| Complete | Sidebar branding | Owner accepted the preview. [CI #87](https://github.com/Akai-Sin/MusicKioku/actions/runs/51197413502) passed after merge. [Release #17](https://github.com/Akai-Sin/MusicKioku/actions/runs/51198570482) published and verified at `f2f18732629b3ee24186e43803294d10c9c41373`. See [progress](#2026-12-23--release-17--sidebar-branding-for-windows-x64). |
| Complete | Extension documentation and release descriptions | [CI #83](https://github.com/Akai-Sin/MusicKioku/actions/runs/51137176483) passed at `8dc14bd2ebe25149f2ff74eac18e55a331f14620`. [CI #84](https://github.com/Akai-Sin/MusicKioku/actions/runs/51140624331) passed on main at `fa0033bc66ec3924a6558b747f0e0436933bfcdf`. All three platforms and 10 publisher tests passed. Release #16 is unchanged. No further action required. See [progress](#2026-12-23--extension-documentation-and-release-descriptions). |
| Complete | Documentation relocation | [CI #78](https://github.com/Akai-Sin/MusicKioku/actions/runs/50973110227) at `3418baeda18fb48c18df616b43428860cddf1b8a`. Three platforms and eight publisher tests passed. Preview skipped on main. Release attribution link verified. No follow-up required. See [progress](#2026-12-22--documentation-relocation). |
| Complete | Desktop documentation and [CI #77](https://github.com/Akai-Sin/MusicKioku/actions/runs/50970968680) at `8806c5103e8317594cef220a14d47aaabbe25daa` | All three platforms passed. Preview skipped on main. No corrective work pending. See [progress](#2026-12-22--documentation-transition). |
| Complete | Hi-Res transfer and HTTP 200 handling | [Regression evidence](development/RESEARCH.md) |
| Complete | Windows defaults and log-only extension notices | [Release #15 and CI #75](#official-windows-x64-publication--release-15) |
| Complete | Extension Resolution | [CI #81](https://github.com/Akai-Sin/MusicKioku/actions/runs/51129194057) and [CI #82](https://github.com/Akai-Sin/MusicKioku/actions/runs/51130364716) passed after approval. [Release #16](https://github.com/Akai-Sin/MusicKioku/actions/runs/51131585283) published. See [verification](#2026-12-23--release-16--extension-resolution-for-windows-x64). |

## Working guidelines

On 26 December 2026 (Vietnam time), the owner requested direct documentation maintenance on main. [CI #99](https://github.com/Akai-Sin/MusicKioku/actions/runs/51863046179) passed on Windows, Ubuntu and macOS at `d07d5024d13bc406b6731fbcb9d101fa7920379f` after adoption of the four working guidelines. The preview installer was skipped. No application or release change was part of this checkpoint.

## Documentation and CI checkpoints

- [CI #100](https://github.com/Akai-Sin/MusicKioku/actions/runs/51865516614) verified the four documentation tiers and archive at `d823de4546706d8f1579b248438959c81d3c31cb`. Windows passed 949 tests, Ubuntu 948 and macOS 942. Each had zero failures and 48 ignored tests. Ubuntu passed 12 offline publisher tests.
- [CI #101](https://github.com/Akai-Sin/MusicKioku/actions/runs/51866178659) passed the three platform jobs at `188c01275a4adf0532b74c563afef782693d068d` before CI integration. The checker was tested locally at this stage.
- [CI #102](https://github.com/Akai-Sin/MusicKioku/actions/runs/51867239087) verified the checker and all three platforms on [PR #24](https://github.com/Akai-Sin/MusicKioku/pull/24) at `67b013c472907df2f6126992e23b8c7a56dd6338`. The owner authorized merge and workflow integration.
- [CI #103](https://github.com/Akai-Sin/MusicKioku/actions/runs/51867725080) repeated these checks successfully on main at `ea772f75fd7715531bfa9682e3d713ee77dab8a5`. All four runs skipped the branch-specific preview. No application build was published.
- [CI #122](https://github.com/Akai-Sin/MusicKioku/actions/runs/52081060955) passed at `91a13b6b44fc61f2034eccd2c78c03729ef73da0` for [PR #30](https://github.com/Akai-Sin/MusicKioku/pull/30), which extended documentation checks to current claims and skills. [CI #123](https://github.com/Akai-Sin/MusicKioku/actions/runs/52129431773) passed on all three platforms at merge `371f02af0f040974b1bc8117600968793a9dfc71`. [CI #124](https://github.com/Akai-Sin/MusicKioku/actions/runs/52130233938) verified the updated build, CI and testing guidance at `4b625b702539d50049b951be2b05fdbfe28004e4`.
- [CI #125](https://github.com/Akai-Sin/MusicKioku/actions/runs/52141268042) passed at `374e8d464aa0ecd406d60ee5440621807c677c55` for [PR #31](https://github.com/Akai-Sin/MusicKioku/pull/31). [CI #126](https://github.com/Akai-Sin/MusicKioku/actions/runs/52142505899) verified the [original gallery](https://github.com/Akai-Sin/MusicKioku/tree/00ecbad8fb4e4be2e9161e5f08eeedba251d294b/docs/screenshots) merge. [CI #127](https://github.com/Akai-Sin/MusicKioku/actions/runs/52143246028) passed for its handoff at `ef9ce62ae27958e3aaa5d885b1f09e64c6888e44`.

## Release 22

[Release #22](https://github.com/Akai-Sin/MusicKioku/actions/runs/51979238097) updated the [stable release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in place on 26 December 2026 UTC. Latest release ID `494790812` retained author `Akai-Sin` (199075679). The tag and source archive resolve to `0a777a441498b00608d53913180bd7838e00572a`. BUILD.txt confirms bundle `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows tests passed 952 with 48 ignored, installer tests passed 4/4. No failures.

The [Actions archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/51979238097/artifacts/17926240780) SHA-256 was `d11354074ebe412d5dbd9de06faf62fcf64de5bbc1a5646a287c057f5872473b`. Verification covered ZIP CRCs, x64 PE headers, 1,176 source files, nine embedded files against Portable and all four retained extension files against the original Windows bundle. Each public download matched the artifact byte for byte.

| Public file | SHA-256 |
| --- | --- |
| `MusicKioku-Portable.zip` | `77a8a1711ce9deb225c2428473cabef426793d7d2c0f4c669d26525b5be67f72` |
| `MusicKioku-Setup.exe` | `7deaec971a66d72c34f8c3e94b262339f4207859a5b528120647065dce585f44` |
| `MusicKioku-Source.zip` | `f34f512837691bb82204609598c727ad0d7f93ddf3b2b668ce6234970fd9def7` |
| `SHA256SUMS.txt` | `98bd8db1eb4c3d56fc2999eac4865310e6cf7d7cefc237ad36d0caa966b057e3` |

## Default extension verification

[CI #105](https://github.com/Akai-Sin/MusicKioku/actions/runs/51929111934) passed at `495b3bead19c340312948c19dd083ec8ffa07ebb`. The synthetic Linux benchmark predates the priority change. [CI #106](https://github.com/Akai-Sin/MusicKioku/actions/runs/51968240564) passed at `2a664f5bf954c0d34222c377b3a8a7561fe56e57` with Windows 952, Ubuntu 951 and macOS 945 passes, zero failures and 48 ignored per platform. Installer tests passed 4/4. The local sandbox denied Unix socket creation, but Ubuntu passed the same test. Linux launch and restart confirmed the new order. The owner approved merge and publication after preview testing.

## Release 23

[CI #117](https://github.com/Akai-Sin/MusicKioku/actions/runs/52044122879) passed on the build revision. [CI #118](https://github.com/Akai-Sin/MusicKioku/actions/runs/52049141343) passed on the release record `0a0974ee9b5b7c18e218ab98ff5fcb02f4ea9564`.

[Release #23](https://github.com/Akai-Sin/MusicKioku/actions/runs/52044306909) updated the [stable release](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in place on 27 December 2026 UTC. Latest release ID `494790812` retained author `Akai-Sin` (199075679) and its public description. The stable tag, source and BUILD.txt match `b1cb9be01f50bb139c7704c2fc96e51a1b0b046b`. Bundle `c349ad06f6fbdfb402e5714dcc324d4505924387`. Windows passed 961 tests with 48 ignored. All four installer tests passed. The Rust publisher verified all four assets.

[Actions archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/52044306909/artifacts/17951740864) SHA-256 `c94403b1ceea923bb535f86a97c28aada625385e0d43568ac5556e4595d9dca1`. Independent checks covered the x64 executables, ZIP CRCs, 1,181 source files after line-ending normalization, nine installer files against Portable and both extension versions with four file digests. Each public download matched the build byte for byte.

| Public file | SHA-256 |
| --- | --- |
| `MusicKioku-Portable.zip` | `185cd2fc184c96c76c1620fa022ec0f96917e95dcf169d6bc445c552ed14d8cd` |
| `MusicKioku-Setup.exe` | `36eeb7489cee7c6c8ba6a0fdd50c41c97465542d7db40f21684b7213ebf7cff0` |
| `MusicKioku-Source.zip` | `e7d2fdb9b312550991efc926a58f78315cb68fba03fe614d778d501dee33f5d7` |
| `SHA256SUMS.txt` | `4c9bc6a0442fffa2e7b15744e37a5e8a3e1519125337e46c0b0b98a4c940f103` |

## Full Buffer verification

[PR #27](https://github.com/Akai-Sin/MusicKioku/pull/27) delivered Full Buffer, cover-aware search selection and five J-pop screenshots. [CI #116](https://github.com/Akai-Sin/MusicKioku/actions/runs/52043541799) passed on all three platforms at `7463c0c4b07a34d4d4b37e11bb8d03c026c625d5`.

[CI #115](https://github.com/Akai-Sin/MusicKioku/actions/runs/52038660522) passed all five jobs at `c26d18f3f08ec30a474468b29fbae386ad394df1`. Windows passed 961 tests, Ubuntu 960 and macOS 954 with 48 ignored each. All four installer tests passed. The local socket test lacked permission and passed on Ubuntu CI. The paused 42.2 MiB regression covers both buffers and seeking without downloading again. Linux UI checks used cached artwork without playback.

[PR #26](https://github.com/Akai-Sin/MusicKioku/pull/26) merged at `f07de6a12724bbce35d1d7a28ef6d90246836fe8`. [CI #111](https://github.com/Akai-Sin/MusicKioku/actions/runs/51992915532) passed after the Rust tooling migration.

## Rust tooling verification

[CI #110](https://github.com/Akai-Sin/MusicKioku/actions/runs/51986363743) tested `c79998c61d6e5d85be3ec73d78d22c17fc626e49`. Windows passed 952 application tests, Ubuntu 951 and macOS 945. Each reported zero failures and 48 ignored. All three passed 12 Rust tool tests. The [Windows preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/51986363743/artifacts/17929051823) passed four installer tests. Independent verification matched 1,181 source files, nine embedded files against Portable and four extension files against baseline. Bundle revision `c349ad06f6fbdfb402e5714dcc324d4505924387`. Preview installer SHA-256 `5683f60267554e4a2f9b1db722c3c3edf5be8ded82ea3086c910c2eca2d30e18`.

Local checks included 17 negative cases, Linux tar and deb staging with a placeholder executable and read-only verification of Release #22. Publisher tests used a simulated remote. No release was dispatched.

## Completed tasks for releases 22 and 23

- [Release #23](https://github.com/Akai-Sin/MusicKioku/actions/runs/52044306909) published `b1cb9be01f50bb139c7704c2fc96e51a1b0b046b` after [CI #117](https://github.com/Akai-Sin/MusicKioku/actions/runs/52044122879). Verified author, stable tag and all four [downloads](#release-23).

- [PR #27](https://github.com/Akai-Sin/MusicKioku/pull/27) merged Full Buffer, search selection and five screenshots at `7463c0c4b07a34d4d4b37e11bb8d03c026c625d5`. [CI #116](https://github.com/Akai-Sin/MusicKioku/actions/runs/52043541799) passed on all three platforms. See [verification](#full-buffer-verification).

- [PR #26](https://github.com/Akai-Sin/MusicKioku/pull/26) merged at `f07de6a12724bbce35d1d7a28ef6d90246836fe8`. [CI #111](https://github.com/Akai-Sin/MusicKioku/actions/runs/51992915532) passed on all three platforms. See [Rust tooling verification](#rust-tooling-verification) for the preview and remaining checks. The tooling first shipped in Release #23.

- [Release #22](https://github.com/Akai-Sin/MusicKioku/actions/runs/51979238097) shipped `0a777a441498b00608d53913180bd7838e00572a` after [CI #108](https://github.com/Akai-Sin/MusicKioku/actions/runs/51978477752). Verified the author, stable tag and all four [downloads](#release-22).

- [PR #25](https://github.com/Akai-Sin/MusicKioku/pull/25) merged at `005ef6ce2715287f0dd616fb35685eed60550ad1`. [CI #107](https://github.com/Akai-Sin/MusicKioku/actions/runs/51977875965) passed on all platforms. See [preview checks and limitations](#default-extension-verification).
