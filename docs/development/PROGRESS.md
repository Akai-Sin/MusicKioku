# Desktop progress

## Current State / Next Action

- **Main SHA** verified before this record: `47072267e40a8892f51dcec0a85e9f2ddac772f0`. [Compare with live main](https://github.com/Akai-Sin/MusicKioku/compare/47072267e40a8892f51dcec0a85e9f2ddac772f0...main).
- **Release** [Release #25](#release-25) remains public under Akai-Sin. No new binaries were published.
- **CI** [CI #154](https://github.com/Akai-Sin/MusicKioku/actions/runs/52925755808) passed on Windows, Linux and macOS. [Earlier runs](TASKS.md#completed) cover both PRs and the publisher merge.
- **Completed** [PR #37](https://github.com/Akai-Sin/MusicKioku/pull/37) aligned the [release template](../operations/RELEASE.md#public-description) with the public notes. [PR #38](https://github.com/Akai-Sin/MusicKioku/pull/38) replaced the legacy site's archived preview URLs with all seven local README images.
- **Review** The template preserves custom Features and License text. The nine download URLs still match Release #25. [Preview checks](../operations/TESTING.md#readme-capture-verification) cover local files and gallery controls. No app, audio, extension, packaging or workflow changes.
- **Missing checks** Browser layout at desktop and mobile widths. Physical playback, account flows and repeatable provider latency measurements.
- **Blockers** macOS builds are ad-hoc signed. Gatekeeper may block launch without notarization.
- **Next action** See [tasks](TASKS.md) for manual checks.

## Distribution verification

[CI #138](https://github.com/Akai-Sin/MusicKioku/actions/runs/52463348726) tested `8f4b4a8c1529da5fddf6d1aa6e2b28e4c41e578b`. Ubuntu passed 960 application tests, Windows 961 and macOS 954. Each skipped 48 and passed all 21 tool tests. Four installer tests passed. The documentation follow-up to PR #35 resolved the Downloads warning.

[Windows preview](https://github.com/Akai-Sin/MusicKioku/actions/runs/52463348726/artifacts/18123690473) used extensions `c349ad06f6fbdfb402e5714dcc324d4505924387`. Verified archive, x64 PE, payload and checksums. Setup SHA-256 `bbd0845768b1d1b8d89611bc6a4dc6831d6e14537c4a1635a2048535b5bb76a8`. No physical installation test.

## Release 25

[CI #135](https://github.com/Akai-Sin/MusicKioku/actions/runs/52455779076) passed at `986e47a5e12c6fbefe95cac383b5fae9740e3ee3`. Apple Silicon and Intel runners verified the same DMG, copied the signed app and rendered frames in both preview and release.

[Release #25](https://github.com/Akai-Sin/MusicKioku/actions/runs/52458633205) updated [Latest](https://github.com/Akai-Sin/MusicKioku/releases/tag/MusicKioku) on 29 December 2026. Tag and source `483745e40073592f906cb76722865e8f0da5e87c`, extension revision `c349ad06f6fbdfb402e5714dcc324d4505924387`. Release ID `494790812` retained Akai-Sin and both Windows asset IDs. All nine public digests matched. Downloads now groups seven packages into four rows.

[Actions archive](https://github.com/Akai-Sin/MusicKioku/actions/runs/52458633205/artifacts/18118474621) SHA-256 `188f434ea3ed928b23f277b529b3f7cf658a7bc454f2d02206b8d571d1203818`.

| Public file | SHA-256 |
| --- | --- |
| `MusicKioku-macOS.dmg` | `f625ca98c5003b4067a8bc96f93ccd751dcbcdd0081e65131e42e9d5335b7aab` |
| `MusicKioku-Portable-linux-aarch64.tar.gz` | `e4e97235909f1bdb1dfba1d8c73775f6daa4b85c32f8c56705d1605d9793b224` |
| `MusicKioku-Portable-linux-x86_64.tar.gz` | `696bb44f0292b283e2b1a36abe53468953b90021620cbccf51cd962f110dc473` |
| `MusicKioku-Portable.zip` | `185cd2fc184c96c76c1620fa022ec0f96917e95dcf169d6bc445c552ed14d8cd` |
| `MusicKioku-Setup.exe` | `36eeb7489cee7c6c8ba6a0fdd50c41c97465542d7db40f21684b7213ebf7cff0` |
| `MusicKioku-Source.zip` | `268d6077e63723e3abbc40d13cf858d323ebb98a824bd29ff260540cfe209148` |
| `MusicKioku_amd64.deb` | `7a9a7809de9de05a5560254b3a0605c1d82628ecf68c0028f642e8d1876a2ead` |
| `MusicKioku_arm64.deb` | `f01abd385dd4b347b48b9e55a84289c0468a6b90cd0a05f448f5c5e709be74ab` |
| `SHA256SUMS.txt` | `2599992ab323a7456809d93d2287ee6e23dc3e87abe8643f86da60a6df3a4f69` |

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

[Archived checkpoint](../STATUS.md#release-23)

## Full Buffer verification

[Archived checkpoint](../STATUS.md#full-buffer-verification)

## Rust tooling verification

[Archived checkpoint](../STATUS.md#rust-tooling-verification)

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
