# Playback performance

Use these boundaries to interpret measurements from authorized work. For [Extension Resolution](EXTENSIONS.md), distinguish catalog lookup time from the time spent in provider hooks. Compare identical tracks, providers, network conditions and cache state. Include elapsed time from selection to audio, since the winning provider trace alone excludes catalog preparation.

| Interval | Start and end | Variables that affect comparison |
| --- | --- | --- |
| Application startup | Process launch to usable controls | Profile, cache state, OS, build profile |
| Source resolution | Resolver entry to usable source or final failure | Provider, network, verification, cache hit |
| Initial playback | Play request to first audible output | Resolution, first bytes, decode, device |
| Transition | Previous track ends to next audible output | Queue changes, preload hit, mix settings |

Compare the same build mode, track, provider, network and output device. Separate cold and warm attempts. Record failures alongside timings, CPU load, peak memory and bytes transferred. A cache hit can hide source latency. A full transfer buffer does not measure decoder latency.

For [Full Buffer](AUDIO_ENGINE.md#transfer-policy), record peak retained bytes per track separately from total process memory. Compare paused fill and backward seeks with and without preload. Test independent ranges, segmented streams and a single sequential response separately. Measure decoder priming apart from network wait. A reserve target is not a throughput guarantee.

The [earlier benchmark](../development/RESEARCH.md#direct-hi-res-transfer) covered eligible direct Hi-Res streams only. No numeric throughput target was supplied. Recheck other formats under comparable conditions before generalizing. Preserve the approved concurrency and request bounds.
