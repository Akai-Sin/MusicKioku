# Working on MusicKioku

1. Follow the [reading order](../../AGENTS.md) and [rules](RULES.md). Confirm scope, latest main, worktree, PRs and prior Actions results.
2. Trace the affected behavior to source and tests. Separate approved requirements from observations and deferred work. Ask the owner before adding a new proposal to the documentation.
3. Make a focused change. Run [relevant checks](../operations/TESTING.md) and inspect the diff. For documentation, verify paths, links, command names, historical evidence and unchanged application files.
4. Update the affected records below. Wait for prior CI before pushing. Inspect each completed job and report any unverified platforms.
5. Follow the [release procedure](../operations/RELEASE.md) only when requested. Keep preview testing, merge authorization and publication authorization separate.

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
| Completed CI, including failures | [Progress](../development/PROGRESS.md) and [tasks](../development/TASKS.md) |
| Real-world testing | [Progress](../development/PROGRESS.md) and [testing](../operations/TESTING.md) |
| Publication | [Changelog](../development/CHANGELOG.md) and [progress](../development/PROGRESS.md) |
| Research | [Research](../development/RESEARCH.md) |
