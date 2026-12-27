# Desktop working rules

## Project-wide guidelines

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

## Authority and coordination

- The latest confirmed owner instruction sets scope. Use the [entry guide](../../AGENTS.md) to find the authoritative document for each question and the [workflow](WORKFLOW.md) for procedure. Code and tests establish observed behavior. Record any mismatch against approved requirements with evidence. Do not redefine the requirement to match a defect.
- Use live GitHub refs, PRs, runs and releases for repository state. Never infer authorization from a roadmap, passing test or previous session. Keep unapproved ideas in [research](../development/RESEARCH.md) as proposals only, separate from decisions and commitments.
- Delegate only on an explicit owner request. Skills confer no permissions. Obtain owner approval before adopting, changing, combining or retiring a skill. Use the [skill lifecycle](SKILLS.md#skill-lifecycle).
- For parallel work, appoint one coordinator and identify each agent's files, branch and deliverable. Coordinate before sharing a path or branch. Recheck base and head SHAs, worktree and workflow state before push, merge or dispatch. Stop on conflicts or unexpected revisions.
- Owner-requested Markdown maintenance and synchronization can go directly to `main` without a branch. This does not waive approval and merge of the underlying change. Use a separate branch and reviewed PR for code, scripts and workflows. Never merge, publish, delete a branch or change a tag without the corresponding authorization.

## Scope and source of truth
- Work on the Rust desktop application in Akai-Sin/MusicKioku, not the Android app or extension repository. Read the [four core documents](../../AGENTS.md) every time. Before changing code or distribution, check the [security policy](../SECURITY.md), [notice](../legal/NOTICE.md), [manifest](../../Cargo.toml), [lockfile](../../Cargo.lock) and relevant [workflows](../../.github/workflows/).
- Fetch latest main and inspect Git status, open PRs and GitHub Actions. Treat checked-in code and verified CI logs as authoritative. Never invent results.
- Keep the existing UI, playback, extension behavior and user data compatible unless explicitly instructed otherwise. Do not revive abandoned work.

## Documentation after merge

- Before documenting a branch change, verify both explicit owner approval and the merge into `main`. Once both are confirmed, update all affected documentation against the merged revision as part of completing the work. Follow the [update matrix](WORKFLOW.md#update-matrix). Do not wait for publication.
- For every architecture change complete the [consistency review](WORKFLOW.md#architecture-consistency-review). A green link check alone cannot establish agreement.
- While approval or merge is pending, keep findings in the PR, CI logs or conversation. A passing CI run, preview build or approval alone does not trigger documentation changes.
- For rejected, skipped or abandoned updates, leave project documentation unchanged, including README files, progress, tasks, decisions, roadmaps and changelogs. If only part of an update was approved and merged, document only that part.
- Every official MusicKioku desktop release must show `Akai-Sin` as its GitHub author. Actions can build and update that release in place. If the release is missing, still a draft or attributed to another account, stop and follow the [owner publication procedure](../operations/RELEASE.md#release-author).
- Record publication separately after it occurs. A merge does not authorize publication.

## Git, CI and delivery
- Main is the stable released-project baseline. Use a dedicated branch from latest main for functional/security changes. No merge without explicit owner approval, and no official release publication without a separate owner request.
- Before committing/pushing or dispatching a workflow, verify the prior relevant CI has completed. Do not start overlapping CI, cancel running CI, or push speculative fixes while CI runs. If CI failed, investigate the actual logs and fix that failure first. One coherent change per commit.
- Run relevant local tests before pushing. For application changes use `cargo test --locked` and targeted regression tests. Validate Windows, Linux and macOS in CI. For documentation follow the [documentation checks](../operations/TESTING.md#documentation-checks). Keep workflows consolidated. Reuse existing CI rather than adding redundant workflows.
- For approved updates merged into `main`, record relevant CI results (pass or fail) in [progress](../development/PROGRESS.md) and [tasks](../development/TASKS.md) with run link, tested SHA, verified outcomes, outstanding issues and next step. Use the [update matrix](WORKFLOW.md#update-matrix) for rule changes. Check the [CI change classification](../operations/CI_CD.md) before pushing.
- For substantial changes, provide a verified Windows x64 test installer before requesting merge approval. Use scripts/package-win.ps1 and the existing build pipeline. Validate executable and SHA-256, record app and bundled extension revisions. Keep delivery and release names version-free (MusicKioku-Setup.exe, MusicKioku-Portable.zip, MusicKioku-Source.zip). Do not publish a test build as a release.
- Do not create schedules or recurring checks unless expressly requested. Report actual work, blockers, and what remains unverified.

## Audio invariants
- Preserve the [audio policy](../architecture/AUDIO_ENGINE.md), including Bit-Perfect playback, FLAC quality, output settings, one-track prefetch, pause, cancellation, memory and seek guarantees. Keep transfer buffering separate from decoder and device buffering.

## Dependency security maintenance
- PR #9 merged and CI #60 passed. The GLib backport and dependency updates remain part of the project. See [current progress](../development/PROGRESS.md) for the latest verified build. See the [archive](../STATUS.md) and [notice](../legal/NOTICE.md) for evidence and remaining limitations.
- Automated dependency-update service is disabled by owner decision. Do not re-enable it, add its configuration or schedule automatic dependency updates without explicit authorization.
- Use manual Cargo Audit during authorized maintenance, record audit database revision, results and unmaintained-package warnings. Verify vendored source against upstream independently. Registry-only audit results are not sufficient to validate a path dependency.
- Preserve the GLib 0.18.5 backport and GTK3 compatibility until a compatible fixed upstream release is verified. Use cargo tree --locked to examine target-specific dependencies. Do not force incompatible lockfile updates or dismiss unresolved security risks.
- Follow the [public security policy](../SECURITY.md) and [attribution notice](../legal/NOTICE.md). Keep private credentials/runtime data out of Git and preserve licenses and attribution.

## Development priorities
- Preserve the [Full Buffer baseline](../architecture/AUDIO_ENGINE.md#transfer-policy) approved in PR #27. Adaptive ranges and further concurrency increases require explicit authorization.
- Preserve the [extension resolution behavior](../architecture/EXTENSIONS.md) approved in PR #17, including pinned source selection, strict FLAC downloads and cancellation.
- Do not publish official release assets without a separate owner request. Keep stable main unchanged except for authorized maintenance and documentation synchronization.
