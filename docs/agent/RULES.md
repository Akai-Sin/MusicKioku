# Desktop working rules

## Project-wide guidelines

Follow all four [project-wide guidelines](../../AGENTS.md#project-wide-guidelines) for every task in this repository. State assumptions and resolve ambiguity before implementation. Choose the simplest solution that meets the request. Limit edits to the requested scope. Define success criteria and verify the result. For multi-step work, pair each step with a check.

## Scope and source of truth
- Work on the Rust desktop application in Akai-Sin/MusicKioku, not the Android app or extension repository. Read the [current progress](../development/PROGRESS.md), [security policy](../SECURITY.md), [notice](../legal/NOTICE.md), [manifest](../../Cargo.toml), [lockfile](../../Cargo.lock) and relevant [workflows](../../.github/workflows/) before changes.
- Fetch latest main and inspect Git status, open PRs and GitHub Actions. Treat checked-in code and verified CI logs as authoritative. Never invent results.
- Keep the existing UI, playback, extension behavior and user data compatible unless explicitly instructed otherwise. Do not revive abandoned work.

## Documentation after merge

- For every update, verify both explicit owner approval and the merge into `main`. Once both are confirmed, update all affected documentation against the merged revision as part of completing the work. Follow the [update matrix](WORKFLOW.md#update-matrix). Do not wait for publication.
- While approval or merge is pending, keep findings in the PR, CI logs or conversation. A passing CI run, preview build or approval alone does not trigger documentation changes.
- For rejected, skipped or abandoned updates, leave project documentation unchanged, including README files, progress, tasks, decisions, roadmaps and changelogs. If only part of an update was approved and merged, document only that part.
- Every official MusicKioku desktop release must show `Akai-Sin` as its GitHub author. Actions can build and update that release in place. If the release is missing, still a draft or attributed to another account, stop and follow the [owner publication procedure](../operations/RELEASE.md#release-author).
- Record publication separately after it occurs. A merge does not authorize publication.

## Git, CI and delivery
- Main is the stable released-project baseline. Use a dedicated branch from latest main for functional/security changes. No merge without explicit owner approval, and no official release publication without a separate owner request.
- Before committing/pushing or dispatching a workflow, verify the prior relevant CI has completed. Do not start overlapping CI, cancel running CI, or push speculative fixes while CI runs. If CI failed, investigate the actual logs and fix that failure first. One coherent change per commit.
- Run relevant local tests before pushing. Use cargo test --locked and targeted regression tests. Validate Windows, Linux and macOS in CI. Keep workflows consolidated. Reuse existing CI rather than adding redundant workflows.
- For approved updates merged into `main`, record relevant CI results (pass or fail) in [progress](../development/PROGRESS.md) and [tasks](../development/TASKS.md) with run link, tested SHA, verified outcomes, outstanding issues and next step. Keep this file and AGENTS.md synchronized with project rules. Push CI on main ignores changes limited to README.md and `docs/**`. Pull requests evaluate the full diff, so a status-only commit on a code PR can trigger CI again. Other root documents are included in push CI.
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
- Hi-Res optimization and current security maintenance are complete. Preserve the existing 6-worker, 1 MiB HTTP range configuration. No adaptive range or increased concurrency changes are authorized.
- Preserve the [extension resolution behavior](../architecture/EXTENSIONS.md) approved in PR #17, including pinned source selection, strict FLAC downloads and cancellation.
- Do not publish official release assets without a separate owner request. Keep stable main unchanged except for authorized maintenance and documentation synchronization.
