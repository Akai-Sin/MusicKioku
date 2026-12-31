# Desktop tasks

## Open and pending

No publication pending. Physical Linux, macOS and Windows playback, sign-in, audio switching and repeatable provider latency measurements remain open. See [manual checks](../operations/TESTING.md#manual-windows-checks).

The owner confirmed normal display. Verify the [local gallery](../operations/TESTING.md#readme-capture-verification) in a browser at desktop and mobile widths. Check the four tabs, image fit and offline loading from a full checkout.

## On request

During authorized dependency and GTK3 backport maintenance, record audit revision, warnings, source comparison and platform results under [security](../architecture/SECURITY.md).

## Completed

- [Release #26](PROGRESS.md#release-26) passed all ten jobs after the Intel runner retry. Verified the stable tag, author, nine asset digests and source gallery. Removed the merged branches for PRs #37 and #38.

- [PR #38](https://github.com/Akai-Sin/MusicKioku/pull/38) merged at `47072267e40a8892f51dcec0a85e9f2ddac772f0`. [CI #153](https://github.com/Akai-Sin/MusicKioku/actions/runs/52924955711) tested `686d2b6d048e6b179924db4481b8a26cca24442e`. [CI #154](https://github.com/Akai-Sin/MusicKioku/actions/runs/52925755808) passed after merge. [Local gallery checks](../operations/TESTING.md#readme-capture-verification) cover seven PNGs and four tabs.

- [PR #37](https://github.com/Akai-Sin/MusicKioku/pull/37) merged at `e21df52e99b07e22d82e7ae59251b0c31537cd2a`. [CI #151](https://github.com/Akai-Sin/MusicKioku/actions/runs/52924261154) tested `7dedac11b022aeb74095141369c0aefc013d3fd6`. [CI #152](https://github.com/Akai-Sin/MusicKioku/actions/runs/52924936817) passed after merge, including the offline publisher tests. No release was dispatched.

- [PR #36](https://github.com/Akai-Sin/MusicKioku/pull/36) merged at `6b6245b2aeeecf8184b780b46a72ac7a2cbf2524`. [CI #148](https://github.com/Akai-Sin/MusicKioku/actions/runs/52879898986) tested `0381159d612ab6488c83d412535f915564ea4b52`. [CI #149](https://github.com/Akai-Sin/MusicKioku/actions/runs/52880685913) passed after merge on all three platforms. PR #38 superseded those URLs. Release #25 was unchanged at that point.

- [PR #35](https://github.com/Akai-Sin/MusicKioku/pull/35) merged at `1864ac3e647b1bee906ce43018eca00ad6bb75b7`. [CI #139](https://github.com/Akai-Sin/MusicKioku/actions/runs/52469815202) passed. [Preview and distribution verification](PROGRESS.md#distribution-verification) covers the locked installer, download labels and documentation checks. That merge left Release #25 unchanged.

- [PR #34](https://github.com/Akai-Sin/MusicKioku/pull/34) merged at `483745e40073592f906cb76722865e8f0da5e87c`. [CI #136](https://github.com/Akai-Sin/MusicKioku/actions/runs/52457837539) passed. [Release #25](https://github.com/Akai-Sin/MusicKioku/actions/runs/52458633205) verified the Universal DMG on Intel and Apple Silicon and retired four Mac packages. See [checksums](PROGRESS.md#release-25). Physical playback and Apple notarization remain open.

- [PR #33](https://github.com/Akai-Sin/MusicKioku/pull/33) merged at `72388963e09e62afe84d0ca355b273767d7ef82a`. [CI #133](https://github.com/Akai-Sin/MusicKioku/actions/runs/52443717601) passed after the [preview fixes](PROGRESS.md#release-24) in CI #131–132. [Release #24](https://github.com/Akai-Sin/MusicKioku/actions/runs/52444509738) published eight native packages and preserved both Windows binaries. See [checksums](PROGRESS.md#release-24). Apple notarization remains unavailable.

- [PR #32](https://github.com/Akai-Sin/MusicKioku/pull/32) replaced the seven preview images at `074d55fa58859a2c02ff0f4e4321292c11fd545b`. [CI #129](https://github.com/Akai-Sin/MusicKioku/actions/runs/52147954977) passed documentation checks and all three platform jobs. Both READMEs retain the same layout and captions.

- [PR #31](https://github.com/Akai-Sin/MusicKioku/pull/31) merged at `00ecbad8fb4e4be2e9161e5f08eeedba251d294b`. [CI #126](https://github.com/Akai-Sin/MusicKioku/actions/runs/52142505899) passed documentation checks and the Windows, Ubuntu and macOS jobs. Both galleries included the requested [Lossless FLAC capture](../architecture/UI_UX.md#readme-screenshots).

- [PR #30](https://github.com/Akai-Sin/MusicKioku/pull/30) merged at `371f02af0f040974b1bc8117600968793a9dfc71`. [CI #123](https://github.com/Akai-Sin/MusicKioku/actions/runs/52129431773) passed documentation checks and all three platform jobs. Use the [strict handoff check](../operations/TESTING.md#resolving-a-discrepancy) after architecture updates. No publication was requested.

- [CI #121](https://github.com/Akai-Sin/MusicKioku/actions/runs/52080492270) passed at `15f564382a4d784ee5c88a9ef57092d370f675a5` for the [Full Buffer review](../agent/WORKFLOW.md#architecture-consistency-review) and [seven skills](../agent/SKILLS.md). The four core reads remain unchanged.

- [Completed work for releases #22 and #23](../STATUS.md#completed-tasks-for-releases-22-and-23)
- [Documentation checks and CI integration · PR #24 · CI #103](../STATUS.md#documentation-and-ci-checkpoints)
- [Release #21](../STATUS.md#release-21) and [completed task index](../STATUS.md#completed-tasks-through-release-21)

For failures, identify the job and next corrective action. Follow the [update matrix](../agent/WORKFLOW.md#update-matrix).
