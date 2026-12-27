# Desktop decisions

| Status | Decision and rationale | Evidence |
| --- | --- | --- |
| Extended by PR #27 | The initial Hi-Res work bounded retention. Its narrower eligibility still matters for request coalescing. | [PR #8](https://github.com/Akai-Sin/MusicKioku/pull/8), [audio policy](AUDIO_ENGINE.md#transfer-policy) |
| Adopted | Use Full Buffer across formats so pausing and seeking do not depend on Hi-Res eligibility. Limit each track separately, prioritize active playback and preserve single-response handling. | [PR #27](https://github.com/Akai-Sin/MusicKioku/pull/27), [verification](../development/PROGRESS.md#full-buffer-verification) |
| Adopted | Limit cover-aware selection to the top search field to preserve other controls and readability. | [PR #27](https://github.com/Akai-Sin/MusicKioku/pull/27), [selection](UI_UX.md#search-selection) |
| Adopted | Backport the iterator fix while GTK3 still requires GLib 0.18. Verify the patch independently of registry audit results. | [Attribution](../legal/NOTICE.md), [PR #9](https://github.com/Akai-Sin/MusicKioku/pull/9) |
| Adopted | Handle sequential HTTP 200 separately so a short final block survives and truncation is detected. | [PR #10](https://github.com/Akai-Sin/MusicKioku/pull/10) |
| Adopted | Preserve existing profiles while applying desktop defaults to new installations. Route all extension notices to logs to avoid playback interruptions. | [PR #14](https://github.com/Akai-Sin/MusicKioku/pull/14), [PR #15](https://github.com/Akai-Sin/MusicKioku/pull/15) |
| Closed | Adaptive streaming experiments remain closed. The approved concurrency baseline is the [current transfer policy](AUDIO_ENGINE.md#transfer-policy). Further increases require a new decision. | [Rules](../agent/RULES.md#development-priorities) |
| Adopted | Share identical in-flight catalog lookups, skip unnecessary metadata enrichment and bound direct audio probes. The owner approved merge and publication on 2026-12-23. | [PR #17](https://github.com/Akai-Sin/MusicKioku/pull/17) |
| Adopted | Keep the application name and mascot independent of service selection. Use Pixel Midnight Memory as the default while preserving saved icon choices. | [PR #19](https://github.com/Akai-Sin/MusicKioku/pull/19), [PR #20](https://github.com/Akai-Sin/MusicKioku/pull/20), [PR #21](https://github.com/Akai-Sin/MusicKioku/pull/21) |
| Superseded by PR #23 | Correct the sidebar cat's optical alignment by moving only its paint rectangle up one logical point. Keep the approved asset, layout and shared service-specific home interaction unchanged. | [PR #22](https://github.com/Akai-Sin/MusicKioku/pull/22), [UI](UI_UX.md#icon-assets-and-settings) |
| Adopted | Refine the existing optical alignment by lifting only the mascot paint rectangle three logical points from its original layout position (two more than Release #20). Retain the original artwork, layout, hit target and behavior. | [PR #23](https://github.com/Akai-Sin/MusicKioku/pull/23), [UI](UI_UX.md#icon-assets-and-settings) |
| Adopted | Keep `Akai-Sin` as the official release author. Actions updates the existing release and stops if ownership cannot be verified. | [Publisher](../../xtask/src/publish.rs), [Release #19 verification](../development/PROGRESS.md#release-19) |

For a new decision, distinguish the owner’s approval from the observations in [research](../development/RESEARCH.md). Record the effect on existing behavior and link the supporting change.
