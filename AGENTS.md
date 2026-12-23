# MusicKioku Desktop · agent guide

Work in Akai-Sin/MusicKioku, the Rust desktop client. Preserve existing user data, UI, playback and extension compatibility. Keep main stable. Wait for prior CI before pushing. Merge requires explicit owner approval. Publication requires a separate request. All official desktop releases must be authored by `Akai-Sin`. GitHub Actions may only update the existing owner-authored release. See the [release procedure](docs/operations/RELEASE.md). Extension Resolution is part of main. See [progress](docs/development/PROGRESS.md) for the verified build and release status.

## Read first

1. Read this guide and the [working rules](docs/agent/RULES.md), including the required repository checks.
2. Read [progress](docs/development/PROGRESS.md) for the verified baseline and [tasks](docs/development/TASKS.md) for authorized work.
3. Follow the [workflow and update matrix](docs/agent/WORKFLOW.md). Use [skills by task](docs/agent/SKILLS.md) to select relevant checks.

## Read by task

| Task | Documents |
| --- | --- |
| Understand a change | [Requirements](docs/product/REQUIREMENTS.md), [behavior](docs/product/BEHAVIOR.md), [architecture](docs/architecture/ARCHITECTURE.md) |
| Trace a subsystem | [Audio](docs/architecture/AUDIO_ENGINE.md), [extensions](docs/architecture/EXTENSIONS.md), [UI](docs/architecture/UI_UX.md), [performance](docs/architecture/PERFORMANCE.md), [security architecture](docs/architecture/SECURITY.md) |
| Reproduce and verify | [Known issues](docs/development/KNOWN_ISSUES.md), [environment](docs/operations/ENVIRONMENT.md), [testing](docs/operations/TESTING.md), [build](docs/operations/BUILD.md), [CI](docs/operations/CI_CD.md) |
| Prepare an approved release | [Release procedure](docs/operations/RELEASE.md), [changelog](docs/development/CHANGELOG.md) |
| Assess prior work | [Research](docs/development/RESEARCH.md), [decisions](docs/architecture/DECISIONS.md), [roadmap](docs/product/ROADMAP.md) |

For public policies and contributor guidance, see [security reporting](docs/SECURITY.md), [privacy](docs/legal/PRIVACY.md), [attribution](docs/legal/NOTICE.md), [contributing](docs/CONTRIBUTING.md) and [translation](docs/development/TRANSLATING.md).

Use the [README](README.md) for user-facing features and [historical records](docs/STATUS.md) for previous builds. For every update, synchronize all affected documentation only after the owner approves it and it has been merged into `main`. Until then, keep test evidence in the PR or CI logs. Never document rejected or skipped updates. Follow the [documentation rules](docs/agent/RULES.md#documentation-after-merge).
