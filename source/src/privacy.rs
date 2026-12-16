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
        "usync.html",
        "usersync",
        "cookie-sync",
        "cookiesync",
        "pixel.",
        "/sp/afs/ads",
    ];
    blocked.iter().any(|p| lower.contains(p))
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
    '/rotatecookies', '/checkconnection', 'ogs.google.com'
  ];
  const isBlocked = (u) => {
    if (!u || typeof u !== 'string') return false;
    const low = u.toLowerCase();
    return low === 'about:blank' || low.startsWith('javascript:') || BLOCKED.some(b => low.includes(b));
  };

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
    if (a.target === '_blank' && !e.metaKey && !e.ctrlKey && !e.shiftKey) {
      a.removeAttribute('target');
    }
  }, true);

  if (window.__kiroBlockPopups !== false) {
    const origOpen = window.open;
    window.open = function(url, target, features) {
      if (!url || isBlocked(String(url))) return null;
      if (Date.now() - lastTrustedClick > 550 || lastClickOnAd) return null;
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

  const hideAds = () => {
    if (!document.head || document.getElementById('kiro-ad-css')) return;
    const s = document.createElement('style');
    s.id = 'kiro-ad-css';
    s.textContent = '[id*="google_ads"],[class*="ad-slot"],[class*="ad-banner"],[data-ad-slot],ins.adsbygoogle,.ytp-ad-module,.ytp-ad-overlay-container,#player-ads,ytd-ad-slot-renderer,ytd-banner-promo-renderer,ytd-promoted-sparkles-web-renderer,ytd-display-ad-renderer{display:none!important;}';
    document.head.appendChild(s);
  };
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', hideAds, { once: true });
  } else {
    hideAds();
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
