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

## Song card preview — PR #16

[CI #76](https://github.com/Akai-Sin/MusicKioku/actions/runs/50412341786) passed at `8da35416ec1bc48311107a697d4c26fe0c4b8913`. Windows passed 943 tests, Ubuntu 942 and macOS 936. Each ignored 48. The [Windows x64 preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/50412341786/artifacts/17278339331) bundles extensions at `c349ad06f6fbdfb402e5714dcc324d4505924387`. Verified the archive digest, package checksums and x64 PE header. Installer SHA-256 `d6986acf68572b6e17cec94bbb66f205a47475ca36b75e85074aab9ddb5c1aab`. Manual validation of Japanese titles, truncation and artist links is pending. No merge or publication.

## Remaining work

- Dependency maintenance: run Cargo Audit manually during authorized maintenance, record the audit database revision and warnings, and verify vendored code separately. Follow SECURITY.md; do not dismiss unresolved advisories just to obtain a green status.
- Extension Resolution is the owner-selected next development area, but implementation is deferred until explicit authorization. Do not start profiling, branch creation or code changes for that work yet. Preserve the current 6-worker, 1 MiB HTTP range configuration and one-track preload.

## CI synchronization

Keep this file current after completed CI runs, recording pass/fail, limitations and next steps. The push workflow ignores changes limited to README.md and docs/**. Pull requests evaluate the full diff against the base, so a status-only commit on a code PR can still start CI, as happened in #71.
