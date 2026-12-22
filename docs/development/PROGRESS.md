# Desktop progress

## 2026-12-22 · Documentation transition

The [agent guide](../../AGENTS.md) now routes work by topic. This file tracks new results. [STATUS.md](../STATUS.md) preserves earlier CI logs, preview checks, publication records and historical hashes through Release #15. The documentation transition changes no application behavior.

### [CI #77](https://github.com/Akai-Sin/MusicKioku/actions/runs/50970968680) · Passed

Tested `8806c5103e8317594cef220a14d47aaabbe25daa` on main. Windows passed 943 tests, Ubuntu 942 and macOS 936. Each platform had zero failures and 48 ignored tests. Ubuntu also passed all seven offline publication tests. The Windows preview job was skipped as expected on main. No installer or manual playback test was produced by this run.

All 25 Markdown documents in the guide were accounted for. Local checks resolved 226 internal Markdown links across 28 changed files. No CI failure requires follow-up. Use this record for subsequent work and keep Extension Resolution deferred.

## Previous application and publication baseline

| Check | Revision | Result |
| --- | --- | --- |
| [CI #75](https://github.com/Akai-Sin/MusicKioku/actions/runs/50396567119) | `1e72ee0d01c8a1c7c6fa36212e62e29c9995c890` | Windows 943, Ubuntu 942 and macOS 936 passed. Each ignored 48. Seven offline publication checks passed. Preview skipped on main. |
| [Release #15](https://github.com/Akai-Sin/MusicKioku/actions/runs/50397922526) | `8d70438341593e5fdfdd95178ee1b30e985cf5a7` | Windows build and publication succeeded on 19 December 2026 (Vietnam). Four public assets verified. The owner manually tested the preview. |

These results apply to the listed revisions. [Tasks](TASKS.md) tracks remaining work. See [limitations](KNOWN_ISSUES.md) before interpreting a skipped job or audit result.

## Recording the next result

After each completed run, record its link, tested SHA, platform outcomes, failures or skips, limitations and next step. Link manual observations to the exact preview tested. Update [tasks](TASKS.md) and follow the [workflow](../agent/WORKFLOW.md).
