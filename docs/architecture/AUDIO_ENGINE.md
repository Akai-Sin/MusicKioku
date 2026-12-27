# Audio engine

## From a queue entry to the device

1. [Backend](../../src/backend.rs) coordinates playback in `start_playback`. A playback generation identifies the current request. [Extension resolution](EXTENSIONS.md) can supply the stream.
2. [Stream transport](../../src/stream.rs) fills a shared buffer. Range responses and sequential HTTP 200 responses use different paths.
3. [Audio](../../src/audio.rs) connects decoded sources to the player and output. Preserve Bit-Perfect routing, FLAC quality, volume, Balanced and Deep Buffer settings. Transfer block sizes do not configure the device buffer.
4. On seek, skip or interruption, check the generation, cancel obsolete work and verify the new position. A stalled response must release on cancellation. Drain the final short block before EOF and report a truncated declared body as a failure.

## Transfer policy

For incomplete transfers, queue one second of decoded audio before playback or the remaining frames for a shorter track. Prioritize ten seconds of contiguous audio before giving bandwidth to the next track. Use segment timings or estimate from duration and bytes. Downloads continue while paused.

Across formats, retain a whole track up to 256 MiB. The current and next tracks together can hold 512 MiB of compressed data plus working memory. Larger seekable tracks use a sliding window. Six workers handle independent ranges or segments per stream. Use a 64 KiB first block and 256 KiB subsequent blocks. Only eligible direct 24-bit FLAC at 48–96 kHz uses coalesced requests up to 1 MiB. Validate range coordinates, total size and returned length. Retry single blocks if larger requests fail.

Sequential HTTP 200 uses a single response through `stream_200_into_shared` and rejects transfers over the limit. See [stream regressions](../operations/TESTING.md).

## Queue lifetime

`plan_prefetch` tracks the generation and ticket. Changing the next entry cancels the old prefetched buffer. A warm source reference for another candidate does not authorize a second audio download. Keep one upcoming track and a 256 MiB speculative retention budget. Check the transition from speculative to active playback separately from a cold start.
