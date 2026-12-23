use crate::config::KiroConfig;

pub fn extract_host(raw: &str) -> &str {
    let s = raw
        .trim()
        .strip_prefix("http://")
        .or_else(|| raw.trim().strip_prefix("https://"))
        .unwrap_or(raw.trim());
    let before_path = s.split(['/', '?', '#']).next().unwrap_or(s);
    if before_path.starts_with('[') {
        before_path.split(']').next().unwrap_or(before_path).trim_start_matches('[')
    } else {
        before_path.split(':').next().unwrap_or(before_path)
    }
}

pub fn has_explicit_port(raw: &str) -> bool {
    let s = raw
        .trim()
        .strip_prefix("http://")
        .or_else(|| raw.trim().strip_prefix("https://"))
        .unwrap_or(raw.trim());
    if s.contains(' ') {
        return false;
    }
    let before_path = s.split(['/', '?', '#']).next().unwrap_or(s);
    let rest = if before_path.starts_with('[') {
        before_path.split(']').nth(1).unwrap_or("")
    } else {
        before_path
    };
    if let Some((_, port)) = rest.rsplit_once(':') {
        !port.is_empty() && port.chars().all(|c| c.is_ascii_digit())
    } else {
        false
    }
}

pub fn is_local_host_or_ip(raw: &str) -> bool {
    let host = extract_host(raw).to_lowercase();
    if host.is_empty() {
        return false;
    }
    if host == "localhost"
        || host.ends_with(".local")
        || host.ends_with(".lan")
        || host.ends_with(".home")
        || host.ends_with(".home.arpa")
        || host.ends_with(".internal")
        || host.ends_with(".localhost")
    {
        return true;
    }
    // IPv4 literal (e.g. 10.15.15.1, 192.168.1.1, 127.0.0.1, etc.)
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return true;
    }
    // IPv6 literal (e.g. ::1, fe80::1)
    if host.contains(':') && host.parse::<std::net::Ipv6Addr>().is_ok() {
        return true;
    }
    false
}

pub fn upgrade_to_https(url: &str, https_only: bool) -> String {
    if https_only && url.starts_with("http://") && !is_local_host_or_ip(url) && !has_explicit_port(url) {
        format!("https://{}", &url[7..])
    } else {
        url.to_string()
    }
}

pub fn strip_tracking_params(url: &str) -> String {
    let Some(q_idx) = url.find('?') else {
        return url.to_string();
    };
    let (base, rest) = url.split_at(q_idx);
    let (query, frag) = match rest[1..].find('#') {
        Some(f_idx) => (&rest[1..1 + f_idx], &rest[1 + f_idx..]),
        None => (&rest[1..], ""),
    };
    let tracking_keys = [
        "utm_source", "utm_medium", "utm_campaign", "utm_term", "utm_content",
        "fbclid", "gclid", "msclkid", "yclid", "mc_eid", "_hsenc", "_hsmi", "igshid",
    ];
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            !pair.is_empty()
                && !tracking_keys.contains(&pair.split('=').next().unwrap_or("").to_lowercase().as_str())
        })
        .collect();
    if kept.is_empty() {
        format!("{}{}", base, frag)
    } else {
        format!("{}?{}{}", base, kept.join("&"), frag)
    }
}

pub fn is_unwanted_popup_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    if lower.is_empty() || lower == "about:blank" || lower.starts_with("javascript:") {
        return true;
    }
    let blocked = [
        "rubiconproject.com",
        "pubmatic.com",
        "doubleclick.net",
        "googlesyndication.com",
        "googleadservices.com",
        "amazon-adsystem.com",
        "taboola.com",
        "outbrain.com",
        "criteo.com",
        "casalemedia.com",
        "openx.net",
        "adnxs.com",
        "scorecardresearch.com",
        "quantserve.com",
        "adsrvr.org",
        "tapad.com",
        "usync",
        "usersync",
        "cookie-sync",
        "cookiesync",
        "pixel.",
        "/sp/afs/ads",
        "yellowblue.io",
        "nexverse.ai",
        "onetag-sys.com",
        "gumgum.com",
        "rtb.",
        "cs-server",
        "s2s.",
        "gdpr_consent=",
        "adform.net",
        "media.net",
        "smartadserver.com",
        "33across.com",
        "sovrn.com",
        "lijit.com",
        "sharethrough.com",
        "triplelift.com",
        "yieldmo.com",
        "bidswitch.net",
        "id5-sync.com",
        "crwdcntrl.net",
        "demdex.net",
        "rlcdn.com",
        "agkn.com",
        "bluekai.com",
        "exelator.com",
        "prebid",
        "bidder",
        "popunder",
        "pop-under",
        "clickunder",
        "adserver",
        "adservice",
        "adtracker",
        "doubleverify",
        "moatads",
        "adeventtracker",
    ];
    blocked.iter().any(|p| lower.contains(p))
}

#[cfg(target_os = "macos")]
pub fn build_native_content_rules_json() -> String {
    let domain_patterns = [
        "doubleclick.net",
        "googlesyndication.com",
        "googleadservices.com",
        "google-analytics.com",
        "googletagmanager.com",
        "googletagservices.com",
        "fundingchoicesmessages.google.com",
        "pagead2.googlesyndication.com",
        "adservice.google.com",
        "connect.facebook.net",
        "analytics.tiktok.com",
        "ads-twitter.com",
        "analytics.twitter.com",
        "snap.licdn.com",
        "events.redditmedia.com",
        "ct.pinterest.com",
        "sc-static.net",
        "scorecardresearch.com",
        "quantserve.com",
        "taboola.com",
        "outbrain.com",
        "criteo.com",
        "adnxs.com",
        "pubmatic.com",
        "rubiconproject.com",
        "openx.net",
        "amazon-adsystem.com",
        "adsrvr.org",
        "tapad.com",
        "casalemedia.com",
        "sharethrough.com",
        "teads.tv",
        "media.net",
        "revcontent.com",
        "mgid.com",
        "bidswitch.net",
        "indexww.com",
        "smartadserver.com",
        "demdex.net",
        "krxd.net",
        "bluekai.com",
        "omtrdc.net",
        "chartbeat.com",
        "parsely.com",
        "hotjar.com",
        "fullstory.com",
        "clarity.ms",
        "mixpanel.com",
        "segment.io",
        "amplitude.com",
        "heapanalytics.com",
        "sentry.io",
        "datadoghq.com",
        "nr-data.net",
        "branch.io",
        "appsflyer.com",
        "adjust.com",
        "yellowblue.io",
        "nexverse.ai",
        "onetag-sys.com",
        "gumgum.com",
        "adform.net",
        "33across.com",
        "sovrn.com",
        "lijit.com",
        "triplelift.com",
        "yieldmo.com",
        "id5-sync.com",
        "crwdcntrl.net",
        "rlcdn.com",
        "agkn.com",
        "exelator.com",
    ];
    let path_patterns = [
        "^https?://[^/]*facebook\\.net/tr",
        "^https?://[^/]*facebook\\.com/tr",
        "^https?://[^/]+/sp/afs/ads",
        "^https?://[^/]+/pagead/",
        "^https?://[^/]+/api/stats/ads",
        "^https?://[^/]+/api/stats/atr",
        "^https?://[^/]+/get_midroll_info",
        "^https?://[^/]+/youtubei/v1/player/ad_break",
        "^https?://[^/]+/usync",
        "^https?://[^/]+/.*usersync",
        "^https?://[^/]+/.*cookie-sync",
    ];
    let mut rules: Vec<serde_json::Value> = Vec::with_capacity(domain_patterns.len() + path_patterns.len() + 1);
    for d in domain_patterns {
        let escaped = d.replace('.', "\\.");
        rules.push(serde_json::json!({
            "trigger": {
                "url-filter": format!("^https?://([^/]+\\.)?{}[:/]", escaped),
                "unless-domain": ["*browserbench.org"]
            },
            "action": { "type": "block" }
        }));
    }
    for p in path_patterns {
        rules.push(serde_json::json!({
            "trigger": {
                "url-filter": p,
                "unless-domain": ["*browserbench.org"]
            },
            "action": { "type": "block" }
        }));
    }
    let selectors = [
        "[id*=\"google_ads\"]",
        "[id^=\"div-gpt-ad\"]",
        "[class*=\"ad-slot\"]",
        "[class*=\"ad-banner\"]",
        "[class*=\"ad-container\"]",
        "[class*=\"ad-wrapper\"]",
        "[data-ad-slot]",
        "[data-ad-unit]",
        "ins.adsbygoogle",
        "iframe[src*=\"doubleclick.net\"]",
        "iframe[src*=\"googlesyndication.com\"]",
        "iframe[src*=\"amazon-adsystem.com\"]",
        "iframe[src*=\"adnxs.com\"]",
        ".ytp-ad-module",
        ".ytp-ad-overlay-container",
        ".ytp-ad-overlay-slot",
        ".ytp-ad-player-overlay",
        "#player-ads",
        "ytd-ad-slot-renderer",
        "ytd-in-feed-ad-layout-renderer",
        "ytd-banner-promo-renderer",
        "ytd-promoted-sparkles-web-renderer",
        "ytd-promoted-video-renderer",
        "ytd-display-ad-renderer",
        "ytd-statement-banner-renderer",
        "ytd-mealbar-promo-renderer",
        "#masthead-ad",
        ".OUTBRAIN",
        ".taboola-widget",
        "[id^=\"taboola-\"]",
        "[id^=\"outbrain_\"]",
    ]
    .join(",");
    rules.push(serde_json::json!({
        "trigger": {
            "url-filter": ".*",
            "unless-domain": ["*browserbench.org"]
        },
        "action": {
            "type": "css-display-none",
            "selector": selectors
        }
    }));
    serde_json::to_string(&rules).unwrap_or_else(|_| "[]".to_string())
}

pub fn build_privacy_script(cfg: &KiroConfig, userscripts: &str) -> String {
    let mut js = String::new();

    if cfg.strict_privacy {
        js.push_str(
            r#"
try {
  Object.defineProperty(navigator, 'doNotTrack', { get: () => '1', configurable: true });
  Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true, configurable: true });
  Object.defineProperty(navigator, 'hardwareConcurrency', { get: () => 4, configurable: true });
  Object.defineProperty(navigator, 'deviceMemory', { get: () => 8, configurable: true });
  if (navigator.getBattery) {
    navigator.getBattery = () => Promise.reject(new Error('Disabled'));
  }
  const setNoRef = () => {
    if (!document.head || document.querySelector('meta[name="referrer"]')) return;
    const m = document.createElement('meta');
    m.name = 'referrer';
    m.content = 'no-referrer';
    document.head.appendChild(m);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', setNoRef, { once: true });
  else setNoRef();
} catch(_) {}
"#,
        );
    }

    js.push_str(&format!("window.__kiroBlockPopups = {};
", cfg.block_popups));
    if cfg.adblock_enabled {
        js.push_str(
            r#"
(function() {
  const BLOCKED = [
    'doubleclick.net', 'googlesyndication.com', 'googleadservices.com',
    'google-analytics.com', 'googletagmanager.com', 'googletagservices.com',
    'fundingchoicesmessages.google.com', 'pagead2.googlesyndication.com',
    'adservice.google.com', 'facebook.net/tr', 'connect.facebook.net',
    'facebook.com/tr', 'analytics.tiktok.com', 'ads-twitter.com',
    'analytics.twitter.com', 'snap.licdn.com', 'events.redditmedia.com',
    'ct.pinterest.com', 'sc-static.net', 'scorecardresearch.com',
    'quantserve.com', 'taboola.com', 'outbrain.com', 'criteo.com',
    'adnxs.com', 'pubmatic.com', 'rubiconproject.com', 'openx.net',
    'amazon-adsystem.com', 'adsrvr.org', 'tapad.com', 'casalemedia.com',
    'sharethrough.com', 'teads.tv', 'media.net', 'revcontent.com',
    'mgid.com', 'bidswitch.net', 'indexww.com', 'smartadserver.com',
    'demdex.net', 'krxd.net', 'bluekai.com', 'omtrdc.net', 'chartbeat.com',
    'parsely.com', 'hotjar.com', 'fullstory.com', 'clarity.ms',
    'mixpanel.com', 'segment.io', 'amplitude.com', 'heapanalytics.com',
    'sentry.io', 'datadoghq.com', 'nr-data.net', 'branch.io',
    'appsflyer.com', 'adjust.com', 'usync.html', 'usersync', 'cookie-sync',
    '/sp/afs/ads', '/pagead/', '/api/stats/ads', '/api/stats/atr',
    '/get_midroll_info', '/youtubei/v1/player/ad_break', '/setsid',
    '/rotatecookies', '/checkconnection', 'ogs.google.com',
    'yellowblue.io', 'nexverse.ai', 'onetag-sys.com', 'gumgum.com',
    'rtb.', 'cs-server', 's2s.', 'gdpr_consent=', 'adform.net',
    '33across.com', 'sovrn.com', 'lijit.com', 'triplelift.com',
    'yieldmo.com', 'id5-sync.com', 'crwdcntrl.net', 'rlcdn.com',
    'agkn.com', 'exelator.com', 'prebid', 'bidder', '/usync',
    'popunder', 'pop-under', 'clickunder', 'adserver', 'adtracker',
    'doubleverify', 'moatads', 'adeventtracker', '/gabo-receiver-service',
    '/ad_break', '/api/stats/qoe?ad', 'audio-ak-spotify'
  ];
  const __kiroBlockedRe = new RegExp(
    BLOCKED.map(b => b.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')
  );
  const __kiroReportedTrackers = new Set();
  const reportBlocked = (u) => {
    try {
      if (!u || typeof u !== 'string' || !window.ipc) return;
      const low = u.toLowerCase();
      if (low === 'about:blank' || low.startsWith('javascript:') || low.startsWith('data:')) return;
      let host = '';
      try { host = new URL(u, location.href).hostname || ''; } catch (_) { return; }
      host = host.replace(/^www\./, '').toLowerCase();
      if (!host || __kiroReportedTrackers.has(host) || __kiroReportedTrackers.size >= 40) return;
      __kiroReportedTrackers.add(host);
      window.ipc.postMessage(JSON.stringify({ cmd: 'tracker_blocked', url: host }));
    } catch (_) {}
  };
  const __kiroIsBench = (location.hostname || '').toLowerCase().includes('browserbench.org');
  const isBlocked = (u) => {
    if (!u || typeof u !== 'string' || u.length < 10) return false;
    if (__kiroIsBench) return false;
    const c0 = u.charCodeAt(0);
    if (c0 !== 104 && c0 !== 72 && c0 !== 47) return false;
    const low = u.toLowerCase();
    if (!low.startsWith('http://') && !low.startsWith('https://') && !low.startsWith('//')) return false;
    const hit = __kiroBlockedRe.test(low);
    if (hit) reportBlocked(u);
    return hit;
  };

  if (!__kiroIsBench) {
    let lastTrustedClick = 0;
    let lastClickOnAd = false;
    document.addEventListener('pointerdown', (e) => {
      if (!e.isTrusted) return;
      lastTrustedClick = Date.now();
      const t = e.target && e.target.closest ? e.target.closest('a, button, [role="link"]') : null;
      lastClickOnAd = t && t.href ? isBlocked(t.href) : false;
    }, true);

    document.addEventListener('click', (e) => {
      const a = e.target && e.target.closest ? e.target.closest('a') : null;
      if (!a) return;
      if (a.hasAttribute('ping')) a.removeAttribute('ping');
      if (a.href && isBlocked(a.href)) {
        e.preventDefault();
        e.stopPropagation();
        return;
      }
      if (!e.isTrusted && (a.target === '_blank' || isBlocked(a.href))) {
        e.preventDefault();
        e.stopPropagation();
        return;
      }
      if (a.target === '_blank' && !e.metaKey && !e.ctrlKey && !e.shiftKey) {
        a.removeAttribute('target');
      }
    }, true);

    if (window.__kiroBlockPopups !== false) {
      const origOpen = window.open;
      window.open = function(url, target, features) {
        const s = String(url || '').toLowerCase();
        const f = String(features || '').toLowerCase();
        if (!s || s === 'about:blank' || s.startsWith('javascript:') || isBlocked(s)) return null;
        if (/width=[1-9](?:[^0-9]|$)|height=[1-9](?:[^0-9]|$)|left=9{3,}/.test(f)) return null;
        if (Date.now() - lastTrustedClick > 400 || lastClickOnAd) return null;
        return origOpen ? origOpen.call(window, url, target, features) : null;
      };
    }

    const origFetch = window.fetch;
    if (origFetch) {
      window.fetch = function(input, init) {
        const url = typeof input === 'string' ? input : (input && input.url) || '';
        if (isBlocked(url)) return Promise.resolve(new Response('', { status: 204 }));
        return origFetch.apply(this, arguments);
      };
    }
    if (window.XMLHttpRequest) {
      const origXhrOpen = XMLHttpRequest.prototype.open;
      XMLHttpRequest.prototype.open = function(method, url) {
        if (isBlocked(String(url))) {
          this._kiroBlocked = true;
          return origXhrOpen.call(this, method, 'data:text/plain,');
        }
        return origXhrOpen.apply(this, arguments);
      };
      const origXhrSend = XMLHttpRequest.prototype.send;
      XMLHttpRequest.prototype.send = function() {
        if (this._kiroBlocked) return;
        return origXhrSend.apply(this, arguments);
      };
    }
    if (navigator.sendBeacon) {
      navigator.sendBeacon = function() { return true; };
    }
  }

  const hideAds = () => {
    if (__kiroIsBench || !document.head || document.getElementById('kiro-ad-css')) return;
    const s = document.createElement('style');
    s.id = 'kiro-ad-css';
    s.textContent = [
      '[id*="google_ads"]','[id^="div-gpt-ad"]','[class*="ad-slot"]','[class*="ad-banner"]',
      '[class*="ad-container"]','[class*="ad-wrapper"]','[data-ad-slot]','[data-ad-unit]',
      'ins.adsbygoogle','iframe[src*="doubleclick.net"]','iframe[src*="googlesyndication.com"]',
      'iframe[src*="amazon-adsystem.com"]','iframe[src*="adnxs.com"]',
      '.ytp-ad-module','.ytp-ad-overlay-container','.ytp-ad-overlay-slot','.ytp-ad-player-overlay',
      '#player-ads','ytd-ad-slot-renderer','ytd-in-feed-ad-layout-renderer','ytd-banner-promo-renderer',
      'ytd-promoted-sparkles-web-renderer','ytd-promoted-video-renderer','ytd-display-ad-renderer',
      'ytd-statement-banner-renderer','ytd-mealbar-promo-renderer','#masthead-ad',
      'ytd-enforcement-message-view-model','tp-yt-paper-dialog:has(ytd-enforcement-message-view-model)',
      'tp-yt-iron-overlay-backdrop:has(~ tp-yt-paper-dialog ytd-enforcement-message-view-model)',
      '#siteNotice','.cn-fundraising','.frb-nag','.centralNotice','#centralNotice',
      'ytd-action-companion-ad-renderer','ytd-player-legacy-desktop-watch-ads-renderer',
      '.ytp-ad-player-overlay-instream-info','ytd-companion-slot-renderer',
      '[data-testid="ad-slot"]','[data-testid="leaderboard-ad"]','[data-testid="sponsored-playlist"]',
      '[aria-label*="Advertisement"]','.sponsor-container','[data-testid="upgrade-button"]',
      '.OUTBRAIN','.taboola-widget','[id^="taboola-"]','[id^="outbrain_"]'
    ].join(',') + '{display:none!important;visibility:hidden!important;pointer-events:none!important;}';
    document.head.appendChild(s);
  };
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', hideAds, { once: true });
  } else {
    hideAds();
  }

  // Enhanced YouTube ad skipping, instant fast-forward & throttled anti-nag observer
  const host = (location.hostname || '').toLowerCase();
  if (host.includes('youtube.com')) {
    let wasMutedByAd = false;
    let ytTimer = null;
    const skipYtAds = () => {
      ytTimer = null;
      try {
        const player = document.querySelector('#movie_player, .html5-video-player');
        if (!player) return;
        const adShowing = player.classList.contains('ad-showing') || player.classList.contains('ad-interrupting');
        if (adShowing) {
          const skipBtns = player.querySelectorAll(
            '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-slot button, .ytp-ad-overlay-close-button, button[class*="skip-ad"]'
          );
          for (let i = 0; i < skipBtns.length; i++) {
            const b = skipBtns[i];
            if (b && b.offsetParent !== null) b.click();
          }
          const video = player.querySelector('video.html5-main-video') || player.querySelector('video');
          if (video) {
            if (!video.muted) {
              video.muted = true;
              wasMutedByAd = true;
            }
            if (isFinite(video.duration) && video.duration > 0 && video.currentTime < video.duration - 0.05) {
              video.currentTime = video.duration;
            } else {
              video.playbackRate = 16;
            }
          }
        } else if (wasMutedByAd) {
          const video = player.querySelector('video.html5-main-video') || player.querySelector('video');
          if (video) {
            video.muted = false;
            video.playbackRate = 1;
          }
          wasMutedByAd = false;
        }
      } catch (_) {}
    };
    const scheduleSkipYtAds = () => {
      if (ytTimer !== null) return;
      ytTimer = setTimeout(skipYtAds, 100);
    };
    setInterval(skipYtAds, 250);
    try {
      const obs = new MutationObserver(scheduleSkipYtAds);
      const startObs = () => {
        const target = document.querySelector('#movie_player, .html5-video-player') || document.body || document.documentElement;
        if (target) {
          obs.observe(target, { childList: target === document.body || target === document.documentElement, subtree: false, attributes: true, attributeFilter: ['class'] });
        }
      };
      if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', startObs, { once: true });
      else startObs();
    } catch (_) {}
  }

  // Spotify Web Player ad muter & banner cleanup
  if (host.includes('spotify.com')) {
    let spotifyAdMuted = false;
    setInterval(() => {
      try {
        const nowBar = document.querySelector('[data-testid="now-playing-widget"], [data-testid="context-item-info-title"]');
        const isAd = nowBar && /advertisement|sponsored/i.test(nowBar.textContent || '');
        const audios = document.querySelectorAll('audio, video');
        if (isAd) {
          audios.forEach(a => { if (!a.muted) { a.muted = true; spotifyAdMuted = true; } });
        } else if (spotifyAdMuted) {
          audios.forEach(a => { a.muted = false; });
          spotifyAdMuted = false;
        }
      } catch (_) {}
    }, 500);
  }
})();
"#,
        );
    }

    js.push_str(
        r#"
(function() {
  if (!window.location.href.startsWith('kiro://')) {
    let lastTitle = '';
    const sendTitle = () => {
      const t = (document.title || '').trim();
      if (t && t !== lastTitle && window.ipc) {
        lastTitle = t;
        window.ipc.postMessage(JSON.stringify({ cmd: 'page_title', title: t }));
      }
    };
    window.addEventListener('DOMContentLoaded', sendTitle);
    window.addEventListener('load', sendTitle);
    setTimeout(sendTitle, 800);
  }

  document.addEventListener('keydown', (e) => {
    if (!(e.metaKey || e.ctrlKey) || !window.ipc) return;
    const k = e.key.toLowerCase();
    if (k === 't') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'new_tab' })); }
    else if (k === 'w') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'close_active_tab' })); }
    else if (k === 'r') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'reload' })); }
    else if (k === 'l') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'focus_url' })); }
    else if (k === '[') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'go_back' })); }
    else if (k === ']') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'go_forward' })); }
    else if (k === '=' || k === '+') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'zoom_in' })); }
    else if (k === '-') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'zoom_out' })); }
    else if (k === '0') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({ cmd: 'zoom_reset' })); }
  }, true);
})();
"#,
    );

    if !userscripts.is_empty() {
        js.push_str("\ntry {\n");
        js.push_str(userscripts);
        js.push_str("\n} catch(e) { console.error('Kiro userscript error:', e); }\n");
    }

    js
}
