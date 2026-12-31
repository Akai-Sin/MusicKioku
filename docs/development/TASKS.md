# Desktop tasks

## Open and pending

No publication pending. Physical Linux, macOS and Windows playback, sign-in, audio switching and repeatable provider latency measurements remain open. See [manual checks](../operations/TESTING.md#manual-windows-checks).

## On request

During authorized dependency and GTK3 backport maintenance, record audit revision, warnings, source comparison and platform results under [security](../architecture/SECURITY.md).

## Completed

- [PR #36](https://github.com/Akai-Sin/MusicKioku/pull/36) merged at `6b6245b2aeeecf8184b780b46a72ac7a2cbf2524`. [CI #148](https://github.com/Akai-Sin/MusicKioku/actions/runs/52879898986) tested `0381159d612ab6488c83d412535f915564ea4b52`. [CI #149](https://github.com/Akai-Sin/MusicKioku/actions/runs/52880685913) passed after merge on all three platforms. [Preview verification](../operations/TESTING.md#readme-capture-verification) covers the cleanup. Release #25 remains unchanged.

- [PR #35](https://github.com/Akai-Sin/MusicKioku/pull/35) merged at `1864ac3e647b1bee906ce43018eca00ad6bb75b7`. [CI #139](https://github.com/Akai-Sin/MusicKioku/actions/runs/52469815202) passed. [Preview and distribution verification](PROGRESS.md#distribution-verification) covers the locked installer, download labels and documentation checks. Release #25 unchanged.

- [PR #34](https://github.com/Akai-Sin/MusicKioku/pull/34) merged at `483745e40073592f906cb76722865e8f0da5e87c`. [CI #136](https://github.com/Akai-Sin/MusicKioku/actions/runs/52457837539) passed. [Release #25](https://github.com/Akai-Sin/MusicKioku/actions/runs/52458633205) verified the Universal DMG on Intel and Apple Silicon and retired four Mac packages. See [checksums](PROGRESS.md#release-25). Physical playback and Apple notarization remain open.

- [PR #33](https://github.com/Akai-Sin/MusicKioku/pull/33) merged at `72388963e09e62afe84d0ca355b273767d7ef82a`. [CI #133](https://github.com/Akai-Sin/MusicKioku/actions/runs/52443717601) passed after the [preview fixes](PROGRESS.md#release-24) in CI #131–132. [Release #24](https://github.com/Akai-Sin/MusicKioku/actions/runs/52444509738) published eight native packages and preserved both Windows binaries. See [checksums](PROGRESS.md#release-24). Apple notarization remains unavailable.

- [PR #32](https://github.com/Akai-Sin/MusicKioku/pull/32) replaced the seven preview images at `074d55fa58859a2c02ff0f4e4321292c11fd545b`. [CI #129](https://github.com/Akai-Sin/MusicKioku/actions/runs/52147954977) passed documentation checks and all three platform jobs. Both READMEs retain the same layout and captions.

- [PR #31](https://github.com/Akai-Sin/MusicKioku/pull/31) merged at `00ecbad8fb4e4be2e9161e5f08eeedba251d294b`. [CI #126](https://github.com/Akai-Sin/MusicKioku/actions/runs/52142505899) passed documentation checks and the Windows, Ubuntu and macOS jobs. Both galleries included the requested [Lossless FLAC capture](../architecture/UI_UX.md#readme-screenshots).

- [PR #30](https://github.com/Akai-Sin/MusicKioku/pull/30) merged at `371f02af0f040974b1bc8117600968793a9dfc71`. [CI #123](https://github.com/Akai-Sin/MusicKioku/actions/runs/52129431773) passed documentation checks and all three platform jobs. Use the [strict handoff check](../operations/TESTING.md#resolving-a-discrepancy) after architecture updates. No publication was requested.

- [CI #121](https://github.com/Akai-Sin/MusicKioku/actions/runs/52080492270) passed at `15f564382a4d784ee5c88a9ef57092d370f675a5` for the [Full Buffer review](../agent/WORKFLOW.md#architecture-consistency-review) and [seven skills](../agent/SKILLS.md). The four core reads remain unchanged.

- [Release #23](https://github.com/Akai-Sin/MusicKioku/actions/runs/52044306909) published `b1cb9be01f50bb139c7704c2fc96e51a1b0b046b` after [CI #117](https://github.com/Akai-Sin/MusicKioku/actions/runs/52044122879). Verified author, stable tag and all four [downloads](PROGRESS.md#release-23).

- [PR #27](https://github.com/Akai-Sin/MusicKioku/pull/27) merged Full Buffer, search selection and five screenshots at `7463c0c4b07a34d4d4b37e11bb8d03c026c625d5`. [CI #116](https://github.com/Akai-Sin/MusicKioku/actions/runs/52043541799) passed on all three platforms. See [verification](PROGRESS.md#full-buffer-verification).

- [PR #26](https://github.com/Akai-Sin/MusicKioku/pull/26) merged at `f07de6a12724bbce35d1d7a28ef6d90246836fe8`. [CI #111](https://github.com/Akai-Sin/MusicKioku/actions/runs/51992915532) passed on all three platforms. See [Rust tooling verification](PROGRESS.md#rust-tooling-verification) for the preview and remaining checks. The tooling first shipped in Release #23.

- [Release #22](https://github.com/Akai-Sin/MusicKioku/actions/runs/51979238097) shipped `0a777a441498b00608d53913180bd7838e00572a` after [CI #108](https://github.com/Akai-Sin/MusicKioku/actions/runs/51978477752). Verified the author, stable tag and all four [downloads](PROGRESS.md#release-22).

- [PR #25](https://github.com/Akai-Sin/MusicKioku/pull/25) merged at `005ef6ce2715287f0dd616fb35685eed60550ad1`. [CI #107](https://github.com/Akai-Sin/MusicKioku/actions/runs/51977875965) passed on all platforms. See [preview checks and limitations](../STATUS.md#default-extension-verification).

- [Documentation checks and CI integration · PR #24 · CI #103](../STATUS.md#documentation-and-ci-checkpoints)
- [Release #21](../STATUS.md#release-21) and [completed task index](../STATUS.md#completed-tasks-through-release-21)

For failures, identify the job and next corrective action. Follow the [update matrix](../agent/WORKFLOW.md#update-matrix).
