# Desktop decisions

| Status | Decision and rationale | Evidence |
| --- | --- | --- |
| Adopted | Bound direct Hi-Res transfer to retain pause and seek behavior without unbounded speculative downloads. | [PR #8](https://github.com/Akai-Sin/MusicKioku/pull/8), [audio policy](AUDIO_ENGINE.md) |
| Adopted | Backport the iterator fix while GTK3 still requires GLib 0.18. Verify the patch independently of registry audit results. | [Attribution](../legal/NOTICE.md), [PR #9](https://github.com/Akai-Sin/MusicKioku/pull/9) |
| Adopted | Handle sequential HTTP 200 separately so a short final block survives and truncation is detected. | [PR #10](https://github.com/Akai-Sin/MusicKioku/pull/10) |
| Adopted | Preserve existing profiles while applying desktop defaults to new installations. Route all extension notices to logs to avoid playback interruptions. | [PR #14](https://github.com/Akai-Sin/MusicKioku/pull/14), [PR #15](https://github.com/Akai-Sin/MusicKioku/pull/15) |
| Closed | Do not revive adaptive streaming experiments or increase range concurrency. | [Rules](../agent/RULES.md) |
| Experimental | On 2026-12-22 the owner approved development and preview testing of Extension Resolution. Merge and publication remain separate decisions. | [Roadmap](../product/ROADMAP.md) |

For a new decision, distinguish the owner’s approval from the observations in [research](../development/RESEARCH.md). Record the effect on existing behavior and link the supporting change.
