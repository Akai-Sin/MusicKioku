# Extension lifecycle

[The manager](../../src/ext/mod.rs) discovers extension directories, reads manifests and scripts, reconciles IDs with saved order, settings and enabled state, then builds workers. Preserve manifest fields, settings keys and hook compatibility when reading an existing profile. See the [store](../../src/ext/store.rs) for installation and the [JavaScript prelude](../../src/ext/prelude.js) for the script interface.

## Bundled pair

The [allowlist](../../scripts/default-extensions.json) applies to starter files and the built-in repository. Its offline catalog and online refresh keep one entry per allowed ID before counting and saving the cache. Restart reconciles the cache with the offline catalog. Built-in installs check the selected manifest ID. Manual installation and custom repositories remain independent, including for IDs removed from the bundle.

Windows installer and Portable profiles discovering only the bundled pair without an index start with `audio.lossless.flac` before `aura.eclipse.tigro`. Linux and macOS packages seed that order. Both start enabled. Reload respects the saved order. Smart routing can select a different first candidate at runtime.

## Source selection

- `ExtTrackInput` carries track metadata. The resolver can enrich the ISRC and skip excluded extension IDs. `ResolveTraceStep` records attempts and `ResolvedExtStream` describes a result.
- For playback, check the configured lossy fallback preference. For FLAC downloads, `resolve_lossless_excluding` explicitly disables that fallback.
- For a nonresponsive provider, inspect the hook timeout and [health state](../../src/ext/health.rs). Distinguish an excluded provider from an empty result and a timed-out call. A failed provider alone does not establish that the track is unavailable everywhere.

## Worker and verification

[Runtime](../../src/ext/runtime.rs) defines a 6 s boot timeout and HTTP defaults of 8 s with a 30 s cap. Hook deadlines depend on the caller. Background verification failures can defer retries through `defer_background_retry`. These timers serve different operations.

Extension notices go to logs, including background verification. Preserve requested sign-in windows. Treat scripts, HTTP access, saved settings and webview profiles as [security boundaries](SECURITY.md). Test with the [pinned bundle](../operations/BUILD.md) before attributing a change to the desktop host.

## Catalog lookups and direct audio probes

Playback and strict downloads check for eligible sources before catalog enrichment and check the current selection again at dispatch. Simultaneous identical catalog queries share an in-flight lookup. If its initializer is cancelled, another waiter can take over. This does not cache stream URLs or change the on-disk cache format.

For ambiguous direct URLs, the signature probe retains at most eight bytes and stops reading once they are available, even on HTTP 200. Normal audio transfers, source ranking, pinned selection, timeouts and lossy fallback policy remain unchanged.
