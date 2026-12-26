# Desktop progress

## Current State / Next Action

- **Main SHA** verified at publication: `0a777a441498b00608d53913180bd7838e00572a`. [Compare with live main](https://github.com/Akai-Sin/MusicKioku/compare/0a777a441498b00608d53913180bd7838e00572a...main).
- **Release** [Release #22](https://github.com/Akai-Sin/MusicKioku/actions/runs/51979238097) · Windows x64 · `Akai-Sin` · [verification](#release-22).
- **CI** [CI #107](https://github.com/Akai-Sin/MusicKioku/actions/runs/51977875965) passed documentation and all three platforms on the merge. [CI #108](https://github.com/Akai-Sin/MusicKioku/actions/runs/51978477752) passed the same checks at the published SHA. Both skipped the PR-only installer job.
- **Completed** [PR #25](https://github.com/Akai-Sin/MusicKioku/pull/25) limits new bundles and the built-in Store to Lossless FLAC and Aura Eclipse · Nuvola, in that initial priority order.
- **Missing checks** Full manual Windows coverage and live provider timing remain unverified.
- **Blockers** None reported.
- **Next action** For further changes, compare the release tag with current main and review [tasks](TASKS.md).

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
