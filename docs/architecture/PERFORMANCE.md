# Playback performance

Use these boundaries to interpret measurements from authorized work. For [Extension Resolution](EXTENSIONS.md), distinguish catalog lookup time from the time spent in provider hooks. Compare identical tracks, providers, network conditions and cache state. Include elapsed time from selection to audio, since the winning provider trace alone excludes catalog preparation.

| Interval | Start and end | Variables that affect comparison |
| --- | --- | --- |
| Application startup | Process launch to usable controls | Profile, cache state, OS, build profile |
| Source resolution | Resolver entry to usable source or final failure | Provider, network, verification, cache hit |
| Initial playback | Play request to first audible output | Resolution, first bytes, decode, device |
| Transition | Previous track ends to next audible output | Queue changes, preload hit, mix settings |

Compare the same build mode, track, provider, network and output device. Separate cold and warm attempts. Record failures alongside timings, CPU load, peak memory and bytes transferred. A cache hit can hide source latency. A full transfer buffer does not measure decoder latency.

The [Hi-Res policy](AUDIO_ENGINE.md) passed the owner’s benchmark. No numeric throughput target was supplied. Keep the existing worker count, request bounds and single-track prefetch. Adaptive ranges and higher concurrency are outside the authorized baseline. See [research evidence](../development/RESEARCH.md).
