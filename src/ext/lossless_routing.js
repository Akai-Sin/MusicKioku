// MusicKioku local adaptation for the known Lossless FLAC 1.1.1 source.
// No provider endpoint, authentication, audio matching or quality changes.
  var mkProviderHealth = Object.create(null);
  var mkLookupCount = 0;

  function mkObserveProvider(code, elapsed, media) {
    if (!media && elapsed < 40) return; // disabled/unconfigured/cooldown
    var now = Date.now();
    var old = mkProviderHealth[code];
    if (!old || now - old.at > 600000) old = null;
    var hit = media && (media.format === 'flac' || media.format === 'dash-flac') ? 1 : 0;
    var ms = Math.max(20, Math.min(13200, elapsed));
    mkProviderHealth[code] = {
      at: now,
      ms: old ? old.ms * 0.65 + ms * 0.35 : ms,
      hit: old ? old.hit * 0.65 + hit * 0.35 : hit,
      n: old ? Math.min(old.n + 1, 20) : 1
    };
  }

  function mkRankProviders(order, enabled) {
    // Explicitly customized priorities, downloads and tests stay untouched.
    if (!enabled || settingList('audio_priority', DEFAULT_AUDIO_ORDER).join(',') !== DEFAULT_AUDIO_ORDER) return order;
    mkLookupCount++;
    if (mkLookupCount % 8 === 0) return order; // periodically explore default order
    var now = Date.now();
    return order.map(function (code, index) {
      var h = mkProviderHealth[code];
      var score = -index * 4;
      if (h && now - h.at < 600000 && h.n >= 2) {
        score += 50 * (h.hit - 0.5) - Math.min(h.ms / 150, 35);
      }
      return { code: code, score: score, index: index };
    }).sort(function (a, b) {
      return b.score - a.score || a.index - b.index;
    }).map(function (entry) { return entry.code; });
  }

  function mkRunProvider(fn, track, tier, download, adaptive, code, alternatives) {
    // Keep full original budget if there is no meaningful alternative.
    if (!adaptive || !alternatives) return fn(track, tier, download);
    var h = mkProviderHealth[code];
    var recent = h && Date.now() - h.at < 600000 && h.n >= 2;
    if (!recent) return fn(track, tier, download);
    var budget = Math.max(3500, Math.min(7000, Math.ceil(h.ms * 2 + 1000)));
    var previous = deadlineAt;
    deadlineAt = Math.min(previous || Date.now() + budget, Date.now() + budget);
    try { return fn(track, tier, download); }
    finally { deadlineAt = previous; }
  }

  function mkKnownFlacProvider(code) {
    var h = mkProviderHealth[code];
    return !!(h && h.n >= 2 && h.hit >= 0.5 && Date.now() - h.at < 600000);
  }

  function mkCachedSource(key, retry, test) {
    if (retry || test) { delete memStreamCache[key]; return null; }
    var item = memStreamCache[key];
    if (!item || item.until <= Date.now() || !item.stream || !item.stream.url
        || urlRemainingMs(item.stream.url) <= 30000) {
      delete memStreamCache[key];
      return null;
    }
    var stream = Object.assign({}, item.stream);
    var remaining = urlRemainingMs(stream.url) - 30000;
    if (typeof stream.expiresInMs === 'number') stream.expiresInMs = Math.min(stream.expiresInMs, remaining, item.until - Date.now());
    return { stream: stream, code: item.code };
  }

  function mkStoreSource(key, stream, code) {
    if (!stream || !stream.url || stream.manifest || stream.mimeType !== 'audio/flac') return;
    var remaining = urlRemainingMs(stream.url);
    // Unknown/expired signed URLs and manifests must be resolved again.
    if (remaining <= 30000) return;
    var now = Date.now();
    Object.keys(memStreamCache).forEach(function (k) {
      if (memStreamCache[k].until <= now) delete memStreamCache[k];
    });
    var keys = Object.keys(memStreamCache).sort(function (a, b) {
      return memStreamCache[a].until - memStreamCache[b].until;
    });
    while (keys.length >= 32) delete memStreamCache[keys.shift()];
    memStreamCache[key] = {
      stream: stream, code: code, until: now + Math.min(60000, remaining - 30000)
    };
  }

  function mkResetRouting() {
    memStreamCache = {};
    mkProviderHealth = Object.create(null);
    mkLookupCount = 0;
  }
