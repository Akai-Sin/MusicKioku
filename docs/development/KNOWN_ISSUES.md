# Known limitations and past failures

| State | Symptom or constraint | Diagnostic step |
| --- | --- | --- |
| Current limitation | Gatekeeper may block the macOS Universal app. Its ad-hoc signature does not establish an Apple Developer ID and the build lacks notarization. | Keep protections enabled. [Verify the download](../SECURITY.md#checking-linux-and-macos-downloads) and record the macOS version, CPU and warning. CI launch checks do not reproduce a quarantined browser download. |
| Current limitation | Full Buffer has a per-track limit across formats. Larger seekable streams can discard data, and sequential transfers exceeding the budget fail. | Check HTTP status, declared and observed size, retained ranges and cancellation against the [transfer policy](../architecture/AUDIO_ENGINE.md#transfer-policy). Distinguish missing duration from missing byte length. |
| Maintenance | GTK3 constrains the GLib version. Historical audits recorded unmaintained packages. | Compare the [backport](../architecture/SECURITY.md) and refresh audit results during authorized maintenance. |
| Expected behavior | A Windows preview is skipped on main or an unlisted PR branch. | Inspect the [CI condition](../operations/CI_CD.md) before treating it as a packaging failure. |
| Expected behavior | Publication stops because the release is missing, still a draft or attributed to a different account. | Verify the [release author](../operations/RELEASE.md#release-author) and stable tag. Use build-only mode for testing. |
| Resolved | Ubuntu failed publication tests when Python lacked `hashlib.file_digest`. | Incremental hashing and regression tests passed in [CI #65](https://github.com/Akai-Sin/MusicKioku/actions/runs/49180663432). |
| Resolved | MSYS2 ignored the previous setup input. | [PR #12](https://github.com/Akai-Sin/MusicKioku/pull/12) selected `msystem: UCRT64`. |

See [historical evidence](../STATUS.md) for build-specific warnings and [tasks](TASKS.md) for current work.
