# Working on MusicKioku

1. Follow the [reading order](../../AGENTS.md) and [rules](RULES.md). Confirm scope, latest main, worktree, PRs and prior Actions results.
2. Trace the affected behavior to source and tests. Separate approved requirements from observations and deferred work. Keep proposed changes and pre-merge test evidence in the PR or conversation.
3. Make a focused change. Run [relevant checks](../operations/TESTING.md) and inspect the diff. For documentation, verify paths, links, command names, historical evidence and unchanged application files.
4. Wait for prior CI before pushing. Inspect each completed job and report any unverified platforms.
5. Verify owner approval and the merge into `main`. Then update the affected documents below using the merged diff, including both README languages where applicable. Check links and examples. Exclude everything rejected, skipped or still pending under the [documentation rules](RULES.md#documentation-after-merge).
6. Follow the [release procedure](../operations/RELEASE.md) only when requested. Keep preview testing, merge authorization and publication authorization separate. Confirm [release authorship](../operations/RELEASE.md#release-author) before and after publication.

## Update matrix

| Event | Update |
| --- | --- |
| Rule changes | [Rules](RULES.md) and [agent entry](../../AGENTS.md) |
| Feature changes | [Requirements](../product/REQUIREMENTS.md) and [behavior](../product/BEHAVIOR.md) |
| Architecture changes | [Architecture](../architecture/ARCHITECTURE.md) and [decisions](../architecture/DECISIONS.md) |
| Interface changes | [UI](../architecture/UI_UX.md) |
| Playback changes | [Audio](../architecture/AUDIO_ENGINE.md) |
| Extension changes | [Extensions](../architecture/EXTENSIONS.md) |
| Performance changes | [Performance](../architecture/PERFORMANCE.md) |
| Security changes | [Security](../architecture/SECURITY.md) and the [public policy](../SECURITY.md) when applicable |
| CI evidence for an approved, merged update, including failures | [Progress](../development/PROGRESS.md) and [tasks](../development/TASKS.md) |
| Real-world testing | [Progress](../development/PROGRESS.md) and [testing](../operations/TESTING.md) |
| Publication | Summarize shipped changes in the [changelog](../development/CHANGELOG.md), record build and download checks in [progress](../development/PROGRESS.md), and update [tasks](../development/TASKS.md) with completion evidence and any remaining checks. |
| Publisher or packaging changes | Check [build](../operations/BUILD.md), [CI](../operations/CI_CD.md), [release](../operations/RELEASE.md) and [verification](../operations/TESTING.md). Distinguish changes on `main` from the published build. |
| Research | [Research](../development/RESEARCH.md) |
