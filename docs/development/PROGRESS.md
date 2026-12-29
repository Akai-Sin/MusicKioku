# Desktop progress

## Current State / Next Action

- **Main SHA** verified before this record: `72388963e09e62afe84d0ca355b273767d7ef82a`. [Compare with live main](https://github.com/Akai-Sin/MusicKioku/compare/72388963e09e62afe84d0ca355b273767d7ef82a...main).
- **Release** [Release #24](#release-24) is public under Akai-Sin.
- **CI** [CI #133](https://github.com/Akai-Sin/MusicKioku/actions/runs/52443717601) passed documentation and all three desktop platform jobs. Main skips PR previews.
- **Completed** [PR #33](https://github.com/Akai-Sin/MusicKioku/pull/33) added native Linux and macOS packaging and launch tests.
- **Review** The release, build, test and download guides reflect the native matrix. Windows binaries are unchanged.
- **Missing checks** Physical playback, account flows and repeatable provider latency measurements.
- **Blockers** macOS builds are ad-hoc signed. Gatekeeper may block launch without notarization.
- **Next action** See [tasks](TASKS.md) for manual checks.

## Release 24

[CI #131](https://github.com/Akai-Sin/MusicKioku/actions/runs/52435695667) at `fcfd6074446b5e93b250f9f865690341b5e15122` exposed missing X11 keyboard support and an Intel render timeout. [CI #132](https://github.com/Akai-Sin/MusicKioku/actions/runs/52440858417) passed all nine jobs at `d68eae6946f3f0dfe9df18e50555a214d190ce2d` after adding libxkbcommon-x11-0 and extending capture time.

[Release #24](https://github.com/Akai-Sin/MusicKioku/actions/runs/52444509738) updated [Latest](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) in place on 29 December 2026. Tag and source revision `72388963e09e62afe84d0ca355b273767d7ef82a`, extension pin `c349ad06f6fbdfb402e5714dcc324d4505924387`. Release ID `494790812` retained author Akai-Sin. All four native runners rendered a frame. All twelve public digests matched. Windows retained both asset IDs from #23.

[Consolidated archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/52444509738/artifacts/18113887170) SHA-256 `b16db973070393a9afe5631d614f290abbe89e2ae58eb62f4dfcc3248d9294b5`.

| Public file | SHA-256 |
| --- | --- |
| `MusicKioku-macos-arm64.app.zip` | `7f2b3918110e2ba65af234c747aef1fe97597db602dff1695fc25c69df37519b` |
| `MusicKioku-macos-arm64.dmg` | `75839e2d825fe128aa9b75f987edddf1c3187e2090913900c3df687088711c8c` |
| `MusicKioku-macos-x86_64.app.zip` | `8136c66fff67214d12765162ab41e84afeeb7fbf8a8c699be2f1576dc576d1d5` |
| `MusicKioku-macos-x86_64.dmg` | `7b340cacec9de6bd37fb5290a34aac6dce0600d343791860bb72a8843aa0817d` |
| `MusicKioku-Portable-linux-aarch64.tar.gz` | `2cfc5b649da6afd04aa86f7636aa81154308454845c8c8f9cbe477cc0a641087` |
| `MusicKioku-Portable-linux-x86_64.tar.gz` | `121559c33a3a9b3c436dba95e68ee409ae8c81a101c76852fa32d75462ecb492` |
| `MusicKioku-Portable.zip` | `185cd2fc184c96c76c1620fa022ec0f96917e95dcf169d6bc445c552ed14d8cd` |
| `MusicKioku-Setup.exe` | `36eeb7489cee7c6c8ba6a0fdd50c41c97465542d7db40f21684b7213ebf7cff0` |
| `MusicKioku-Source.zip` | `f3ef3ed56fc51cb626c93f784e299fc829e6af2425acfd1034e1dd84ba881d16` |
| `MusicKioku_amd64.deb` | `c067fec024056a34eead464b54c6d92dbaadd00be518b18e4bebcc69d491cb20` |
| `MusicKioku_arm64.deb` | `6ffd7cace9a8b15cab9ccca53f84579842e82bf60d0f6eebadaec978bd4e5ab1` |
| `SHA256SUMS.txt` | `c7564c41fb51d5c7a960e6eef6fcf9768b51684fa63190c7755bee25d9847736` |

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

## Release 22

[Archived checkpoint](../STATUS.md#release-22)

## Evidence

[Documentation and CI checkpoints](../STATUS.md#documentation-and-ci-checkpoints) · [CI integration merge](https://github.com/Akai-Sin/MusicKioku/commit/ea772f75fd7715531bfa9682e3d713ee77dab8a5)

See [release history](CHANGELOG.md), the [archive](../STATUS.md) and [update procedure](../agent/WORKFLOW.md#documentation-checks).

## Release 21

[Archived checkpoint](../STATUS.md#release-21)

## 2026-12-24 · Sidebar mascot alignment refinement and native README captures

[Archived checkpoint](../STATUS.md#2026-12-24--sidebar-mascot-alignment-refinement-and-native-readme-captures)

## 2026-12-24 · Native README screenshot refresh

[Archived checkpoint](../STATUS.md#2026-12-24--native-readme-screenshot-refresh)

## Release 20

[Archived checkpoint](../STATUS.md#release-20)

## 2026-12-24 · Sidebar mascot optical alignment

[Archived checkpoint](../STATUS.md#2026-12-24--sidebar-mascot-optical-alignment)

## Release 19

[Archived checkpoint](../STATUS.md#release-19)
