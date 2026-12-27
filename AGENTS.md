# MusicKioku Desktop · agent guide

Start here for every task in `Akai-Sin/MusicKioku` (Rust desktop). Use the repository and GitHub evidence even when the previous chat is unavailable.

## 1. Core context (4)

Read in order on every handoff. Open the other tiers only as needed.

1. **AGENTS.md** routes the work.
2. [RULES.md](docs/agent/RULES.md) governs scope, project-wide guidelines, approvals and safety.
3. [PROGRESS.md](docs/development/PROGRESS.md) identifies the verified baseline and missing evidence.
4. [TASKS.md](docs/development/TASKS.md) identifies the next authorized action. Reconcile any open PR with its [handoff](docs/agent/WORKFLOW.md#pr-handoff) before editing.

## 2. Operational context (7)

- Plan or synchronize documents with the [workflow and update matrix](docs/agent/WORKFLOW.md). Select [skills](docs/agent/SKILLS.md) by task. For architecture changes follow the [consistency review](docs/agent/WORKFLOW.md#architecture-consistency-review) through post-merge verification. A skill never grants authority to delegate or publish.
- Prepare an [environment or profile](docs/operations/ENVIRONMENT.md), [build](docs/operations/BUILD.md), [test](docs/operations/TESTING.md) or inspect [CI](docs/operations/CI_CD.md).
- For authorized publication or recovery, follow the [release procedure](docs/operations/RELEASE.md).

## 3. Technical context (8)

- Identify [requirements](docs/product/REQUIREMENTS.md) and [expected behavior](docs/product/BEHAVIOR.md), then trace the [architecture](docs/architecture/ARCHITECTURE.md).
- For playback and latency, use the [audio engine](docs/architecture/AUDIO_ENGINE.md) and [performance](docs/architecture/PERFORMANCE.md). For providers, interface or trust boundaries, use [extensions](docs/architecture/EXTENSIONS.md), [UI](docs/architecture/UI_UX.md) or [security architecture](docs/architecture/SECURITY.md).

## 4. Reference context (6)

- Check the [README](README.md) for user guidance and the [changelog](docs/development/CHANGELOG.md) for shipped changes.
- Consult [decisions](docs/architecture/DECISIONS.md) for rationale, the [roadmap](docs/product/ROADMAP.md) for direction, [known issues](docs/development/KNOWN_ISSUES.md) for limitations and [research](docs/development/RESEARCH.md) for evidence and proposals.

## Supporting documents

Use the [Vietnamese README](docs/readme/README_vi.md), [public security policy](docs/SECURITY.md), [privacy policy](docs/legal/PRIVACY.md), [notice](docs/legal/NOTICE.md), [contributor guide](docs/CONTRIBUTING.md), [translation guide](docs/development/TRANSLATING.md) and [historical archive](docs/STATUS.md) when relevant.

## Project-wide guidelines

Apply all [four working guidelines](docs/agent/RULES.md#project-wide-guidelines) together with the desktop rules.
