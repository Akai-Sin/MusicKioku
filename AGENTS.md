# MusicKioku Desktop · agent guide

Work in Akai-Sin/MusicKioku, the Rust desktop client. Preserve existing user data, UI, playback and extension compatibility. Keep main stable. Wait for prior CI before pushing. Merge requires explicit owner approval. Publication requires a separate request. All official desktop releases must be authored by `Akai-Sin`. GitHub Actions may only update the existing owner-authored release. See the [release procedure](docs/operations/RELEASE.md). Extension Resolution is part of main. See [progress](docs/development/PROGRESS.md) for the verified build and release status.

## Read first

1. Apply the [project-wide guidelines](#project-wide-guidelines) to every task. Read this guide and the [working rules](docs/agent/RULES.md), including the required repository checks.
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

## Project-wide guidelines

These four rules apply to everyone working on MusicKioku Desktop, including all AI agents. Follow them together with the [desktop working rules](docs/agent/RULES.md). Project-specific requirements for compatibility, testing, approval and publication remain in force.

Behavioral guidelines to reduce common LLM coding mistakes. Merge with project-specific instructions as needed.

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

### 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

### 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

### 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

### 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:
```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

---

**These guidelines are working if:** fewer unnecessary changes in diffs, fewer rewrites due to overcomplication, and clarifying questions come before implementation rather than after mistakes.
