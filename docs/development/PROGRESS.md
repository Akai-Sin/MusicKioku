# Desktop progress

## Current State / Next Action

- **Main SHA** inspected before documentation sync: `005ef6ce2715287f0dd616fb35685eed60550ad1`. [Compare with live main](https://github.com/Akai-Sin/MusicKioku/compare/005ef6ce2715287f0dd616fb35685eed60550ad1...main).
- **Release** [#21](../STATUS.md#release-21) remains the public baseline until the new publication is verified.
- **CI** [CI #107](https://github.com/Akai-Sin/MusicKioku/actions/runs/51977875965) passed documentation and all three platforms on the merge. The PR-only installer job was skipped.
- **Completed** [PR #25](https://github.com/Akai-Sin/MusicKioku/pull/25) limits new bundles and the built-in Store to Lossless FLAC and Aura Eclipse · Nuvola, in that initial priority order.
- **Missing checks** Full manual Windows coverage and live provider timing remain unverified.
- **Blockers** None reported.
- **Next action** Verify documentation CI and publish the authorized Windows build from main.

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
