---
name: musickioku-extensions
description: Use for provider selection, hook deadlines, catalog refresh, bundled extensions and strict FLAC downloads.
---

# Extension resolution and Store

## When

Use for provider selection, hook deadlines, catalog refresh, bundled extensions and strict FLAC downloads. Follow the [desktop rules](../../../docs/agent/RULES.md) and use only the scope assigned by the owner.

## Steps

1. Trace the [manager](../../../src/ext/mod.rs), [worker](../../../src/ext/runtime.rs) and [Store](../../../src/ext/store.rs). Distinguish new-profile defaults, saved priority, a pinned source and runtime ranking.
2. Compare the [bundle manifest](../../../scripts/default-extensions.json) with the packaged files. Check cached startup, built-in refresh, restart, reinstall and an independent custom source.
3. Exercise playback fallback separately from a strict download. Check cancellation and stale responses when the selected track changes.
4. Run `cargo test --locked builtin_refresh_cache_restart` and the [resolution checks](../../../docs/operations/TESTING.md#extension-resolution-regression-checks).

## Lessons learned

[Store reconciliation](../../../docs/architecture/EXTENSIONS.md#bundled-pair) covers the online catalog too. Removing a directory alone can let a refresh restore an obsolete entry.

## Never

Do not reset existing priorities, weaken strict downloads, expose tokens in traces or suppress interactive authentication.

## Proof

Give the tested source mode, IDs, selection order, refresh and restart outcomes, rejected cases and redacted test evidence. For a changed boundary, complete the [architecture consistency review](../../../docs/agent/WORKFLOW.md#architecture-consistency-review).
