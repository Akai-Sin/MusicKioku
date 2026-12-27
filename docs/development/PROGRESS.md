# Desktop progress

## Current State / Next Action

- **Main SHA** verified before this record: `371f02af0f040974b1bc8117600968793a9dfc71`. [Compare with live main](https://github.com/Akai-Sin/MusicKioku/compare/371f02af0f040974b1bc8117600968793a9dfc71...main).
- **Release** [Release #23](#release-23) is public under Akai-Sin.
- **CI** [CI #123](https://github.com/Akai-Sin/MusicKioku/actions/runs/52129431773) passed the documentation job and both test suites on Windows, Ubuntu and macOS at the recorded SHA. Main skips PR previews.
- **Completed** [PR #30](https://github.com/Akai-Sin/MusicKioku/pull/30) extended [documentation checks](../operations/TESTING.md#documentation-checks) to current claims and skills. [CI #122](https://github.com/Akai-Sin/MusicKioku/actions/runs/52081060955) passed on `91a13b6b44fc61f2034eccd2c78c03729ef73da0`.
- **Review** [Source and guidance](../agent/WORKFLOW.md#architecture-consistency-review) reconciled. Updated build, CI and testing guidance. Both READMEs, product behavior and release instructions remain valid because the merge only changed the checker and its tests.
- **Missing checks** Manual Windows playback and live provider telemetry for both buffers.
- **Blockers** None reported.
- **Next action** See [tasks](TASKS.md) for manual checks.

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
