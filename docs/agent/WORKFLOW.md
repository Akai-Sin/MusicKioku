# Working on MusicKioku

1. Follow the [reading order](../../AGENTS.md) and [rules](RULES.md). Confirm scope, latest main, worktree, PRs and prior Actions results.
2. Trace the affected behavior to source and tests. Separate approved requirements from observations and deferred work. Keep proposed changes and pre-merge test evidence in the PR or conversation.
3. Make a focused change. Run [relevant checks](../operations/TESTING.md) and inspect the diff. For documentation, verify paths, links, command names, historical evidence and unchanged application files.
4. Wait for prior CI before pushing. Inspect each completed job and report any unverified platforms.
5. For branch work, verify owner approval and the merge into `main`. Then update the affected documents below using the merged diff, including both README languages where applicable. Check links and examples. Exclude everything rejected, skipped or still pending under the [documentation rules](RULES.md#documentation-after-merge).
6. Follow the [release procedure](../operations/RELEASE.md) only when requested. Keep preview testing, merge authorization and publication authorization separate. Confirm [release authorship](../operations/RELEASE.md#release-author) before and after publication.

## Update matrix

| Event | Update |
| --- | --- |
| Rule changes | [Rules](RULES.md), [agent entry](../../AGENTS.md) and this workflow |
| Feature or behavior changes | [Requirements](../product/REQUIREMENTS.md) and [behavior](../product/BEHAVIOR.md) |
| Architecture changes | [Architecture](../architecture/ARCHITECTURE.md) and [decisions](../architecture/DECISIONS.md) |
| Interface changes | [UI](../architecture/UI_UX.md) and, when visible to users, both [English](../../README.md) and [Vietnamese](../readme/README_vi.md) guides |
| Playback changes | [Audio](../architecture/AUDIO_ENGINE.md) |
| Extension changes | [Extensions](../architecture/EXTENSIONS.md) |
| Performance changes | [Performance](../architecture/PERFORMANCE.md) |
| Security changes | [Security](../architecture/SECURITY.md) and the [public policy](../SECURITY.md) when applicable |
| Testing or CI evidence for an approved, merged update, including failures | [Testing](../operations/TESTING.md), [progress](../development/PROGRESS.md) and [tasks](../development/TASKS.md) |
| Real-world testing | [Progress](../development/PROGRESS.md) and [testing](../operations/TESTING.md) |
| Publication | Summarize shipped changes in the [changelog](../development/CHANGELOG.md), record build and download checks in [progress](../development/PROGRESS.md), and update [tasks](../development/TASKS.md) with completion evidence and any remaining checks. |
| Build, packaging or publisher changes | Check [build](../operations/BUILD.md), [CI](../operations/CI_CD.md), [release](../operations/RELEASE.md) and [verification](../operations/TESTING.md). Distinguish changes on `main` from the published build. |
| Research and unapproved proposals | [Research](../development/RESEARCH.md) |

## PR handoff

Before handing off unmerged work, update the PR body with a dated checkpoint. Use explicit “unknown” or “not run” values for missing evidence.

| Field | Required evidence |
| --- | --- |
| Scope and ownership | Request, responsible agent, coordinator if shared, files and exclusions |
| Revision | Repository, branch, base branch and SHA, head SHA, diff and changes since the previous checkpoint |
| Decisions | Confirmed decisions and evidence, unresolved questions, separate merge and publication permissions |
| Verification | Commands and results per platform, run links and tested SHA, artifact ID, checksums and limitations |
| Continuation | Blockers, remaining checks, next action and assignee |

On resumption fetch both refs, compare the PR diff, implementation, documents and job results to the checkpoint. Reconcile discrepancies before continuing. Keep unmerged evidence in the PR. A new head requires fresh verification.

## Documentation checks

For [direct Markdown work](RULES.md#authority-and-coordination), verify the requested scope and current main, inspect the diff and run the [documentation checks](../operations/TESTING.md#documentation-checks). Push only the reviewed paths against the expected SHA. Re-read the result on GitHub. If CI runs, wait for completion before any follow-up.

Keep the four core files short. Move superseded progress and completed task rows into the [archive](../STATUS.md), retaining IDs, hashes, links and results. Rebase relative paths and check incoming anchors. Record the last inspected main SHA before the status commit and compare later commits on handoff. A snapshot cannot contain its own commit hash.

## Definition of done

Confirm scope against the diff, evidence for applicable tests, user data preservation and completion of required CI. Verify owner approval and merge for branch work or the authorized direct documentation commit. Synchronize affected documents and report unverified cases. For requested publication also verify the release author, tag target, installer, checksums and public downloads using the [release procedure](../operations/RELEASE.md).
