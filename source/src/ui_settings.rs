use crate::config::{extensions_dir, load_accounts_state, KiroConfig};
use crate::passwords::detect_password_managers;
use crate::ui::SEARCH_TIERS_OPTIONS;

pub fn render_settings_html(cfg: &KiroConfig) -> String {
    let cfg_json = serde_json::to_string(cfg).unwrap_or_else(|_| "{}".to_string());
    let accounts_json = serde_json::to_string(&load_accounts_state()).unwrap_or_else(|_| "{}".to_string());
    let pw_status_json = serde_json::to_string(&detect_password_managers()).unwrap_or_else(|_| "{}".to_string());
    let dl_apps_json = serde_json::to_string(&crate::detect_download_managers()).unwrap_or_else(|_| "[]".to_string());
    let apple_pw_option = if cfg!(target_os = "macos") {
        "<option value=\"apple_passwords\">Apple Passwords (macOS App)</option>"
    } else {
        ""
    };
    let ext_path = extensions_dir().display().to_string();
    let anim_scale = if cfg.animation_speed <= 0.0 { 0.0 } else { cfg.animation_speed };
    let anim_body_class = if cfg.animation_speed <= 0.0 { "no-anim" } else { "" };
    let (haptics_supported, mac_status_note) = crate::has_force_touch_trackpad();
    let mac_disabled_attr = if haptics_supported { "" } else { "disabled" };
    let mac_card_opacity = if haptics_supported { "1" } else { "0.45" };
    let mac_section_style = if haptics_supported { "" } else { "pointer-events:none;user-select:none;" };

    format!(
        r##"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>Settings</title>
<style>
  :root {{
    --accent: {accent};
    --bg: {bg};
    --surface: {surface};
    --text: {text};
    --muted: {muted};
    --border: rgba(128,128,140,0.2);
    --anim-scale: {anim_scale};
  }}
  body.no-anim *, body.no-anim *::before, body.no-anim *::after {{ transition: none !important; animation: none !important; scroll-behavior: auto !important; }}
  button, select, input, a, .chip, .btn, .status-badge, .setting-row, .card {{
    transition: background calc(0.16s * var(--anim-scale)) ease, border-color calc(0.16s * var(--anim-scale)) ease, color calc(0.16s * var(--anim-scale)) ease, box-shadow calc(0.18s * var(--anim-scale)) ease, transform calc(0.14s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), opacity calc(0.16s * var(--anim-scale)) ease;
  }}
  button:hover, .btn:hover, .chip:hover {{ transform: translateY(-1px); }}
  button:active, .btn:active, .chip:active {{ transform: scale(0.96); }}
  @keyframes paneFadeIn {{
    from {{ opacity: 0; transform: translateY(8px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  * {{ box-sizing: border-box; }}
  html {{
    min-height: 100%;
    background: var(--bg);
  }}
  body {{
    margin: 0;
    background: transparent;
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", sans-serif;
    min-height: 100vh;
    position: relative;
    -webkit-font-smoothing: antialiased;
  }}
  body::before {{
    content: "";
    position: fixed; inset: 0; z-index: -1; pointer-events: none;
    background:
      radial-gradient(640px circle at 16% 10%, rgba(212,175,55,0.09), transparent 62%),
      radial-gradient(680px circle at 88% 86%, rgba(86,136,255,0.08), transparent 64%),
      var(--bg);
    transform: translateZ(0);
  }}
  .settings-shell {{
    display: grid;
    grid-template-columns: 236px minmax(0, 1fr);
    min-height: 100vh;
  }}
  .sidebar {{
    position: sticky;
    top: 0;
    height: 100vh;
    padding: 24px 14px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    border-right: 1px solid var(--border);
    background: rgba(14,16,22,0.58);
    overflow-y: auto;
    transform: translateZ(0);
  }}
  body[data-preset="light"] .sidebar {{ background: rgba(242,243,247,0.92); border-right-color: rgba(0,0,0,0.09); }}
  body[data-preset="oled"] .sidebar {{ background: #000000; border-right-color: rgba(255,255,255,0.12); }}
  .topbar-title {{
    display: flex; align-items: center; justify-content: space-between;
    padding: 0 8px; font-size: 17px; font-weight: 700; letter-spacing: -0.3px;
  }}
  .version-pill {{
    font-size: 10.5px; font-weight: 700; padding: 2px 7px; border-radius: 999px;
    background: rgba(212,175,55,0.16); color: var(--accent); border: 1px solid rgba(212,175,55,0.45);
  }}
  .search-wrap {{ position: relative; }}
  .search-icon {{ position: absolute; left: 10px; top: 50%; transform: translateY(-50%); font-size: 12px; opacity: 0.58; pointer-events: none; }}
  .settings-search {{
    width: 100%; padding: 8px 10px 8px 30px; border-radius: 10px;
    border: 1px solid var(--border); background: rgba(255,255,255,0.06);
    color: var(--text); font-size: 12.5px; outline: none;
  }}
  body[data-preset="light"] .settings-search {{ background: rgba(0,0,0,0.04); border-color: rgba(0,0,0,0.12); }}
  .settings-search::placeholder {{ color: var(--muted); }}
  .settings-search:focus {{ border-color: var(--accent); background: rgba(255,255,255,0.09); box-shadow: 0 0 0 2px rgba(212,175,55,0.18); }}
  .search-results {{
    display: none; position: absolute; top: calc(100% + 6px); left: 0; right: 0;
    background: #1b1e28; border: 1px solid rgba(255,255,255,0.18);
    border-radius: 12px; padding: 5px; z-index: 9999;
    box-shadow: 0 14px 36px rgba(0,0,0,0.5); max-height: 300px; overflow-y: auto;
  }}
  body[data-preset="light"] .search-results {{ background: #ffffff; border-color: rgba(0,0,0,0.12); box-shadow: 0 14px 32px rgba(0,0,0,0.14); }}
  .search-results.open {{ display: block; }}
  .search-item {{
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 8px 9px; border-radius: 8px; cursor: pointer; font-size: 12px;
  }}
  .search-item:hover {{ background: rgba(128,128,140,0.16); }}
  .search-item-title {{ font-weight: 600; color: var(--text); }}
  .search-item-sub {{ font-size: 10.5px; color: var(--muted); }}
  .search-item-tab {{ font-size: 10px; padding: 2px 6px; border-radius: 6px; background: rgba(128,128,140,0.16); color: var(--accent); white-space: nowrap; }}
  .nav-pills {{ display: flex; flex-direction: column; gap: 3px; }}
  .nav-item {{
    display: flex; align-items: center; gap: 9px;
    padding: 9px 11px; border-radius: 10px; font-size: 13px; font-weight: 500;
    color: var(--text); cursor: pointer; border: 1px solid transparent; background: transparent;
    opacity: 0.84;
  }}
  .nav-item:hover {{ background: rgba(128,128,140,0.12); opacity: 1; }}
  .nav-item.active {{
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    border-color: color-mix(in srgb, var(--accent) 36%, transparent);
    color: var(--accent); font-weight: 600; opacity: 1;
  }}
  .nav-ic {{ font-size: 14px; width: 18px; text-align: center; opacity: 0.9; }}
  .sidebar-foot {{
    margin-top: auto; padding: 10px 10px 0; font-size: 11px; color: var(--muted);
    border-top: 1px solid var(--border); opacity: 0.78;
  }}
  .main {{
    padding: 32px 38px 64px;
    max-width: 780px;
    width: 100%;
  }}
  .section-head {{
    margin: 0 0 22px 0;
  }}
  .section-head h1 {{
    margin: 0 0 4px 0; font-size: 24px; font-weight: 700; letter-spacing: -0.4px;
  }}
  .section-head p {{
    margin: 0; font-size: 13px; color: var(--muted);
  }}
  @keyframes cardFlash {{
    0% {{ box-shadow: 0 0 0 2px var(--accent); border-color: var(--accent); }}
    100% {{ box-shadow: 0 2px 10px rgba(0,0,0,0.14); border-color: var(--border); }}
  }}
  .card.card-highlight {{ animation: cardFlash 1.2s ease-out; }}
  .tab-pane {{ display: block; }}
  .card {{
    background: var(--surface);
    border: 1px solid rgba(255,255,255,0.10);
    border-radius: 13px;
    padding: 15px 18px;
    margin-bottom: 12px;
    box-shadow: 0 2px 8px rgba(0,0,0,0.12);
  }}
  .card.cat-hidden {{ display: none !important; }}
  body[data-preset="light"] .card {{ background: #ffffff; border-color: rgba(0,0,0,0.09); box-shadow: 0 1px 4px rgba(0,0,0,0.05); }}
  body[data-preset="oled"] {{ background: #000000 !important; }}
  body[data-preset="oled"] .card {{ background: #09090b !important; border-color: rgba(255,255,255,0.14); box-shadow: none; }}
  body[data-preset="dark"] .card {{ background: #16181d !important; border-color: rgba(255,255,255,0.08); }}
  .card h2 {{ margin: 0 0 4px 0; font-size: 14.5px; font-weight: 650; }}
  .sub {{ margin: 0 0 11px 0; color: var(--muted); font-size: 12px; line-height: 1.44; }}
  .btn-row {{ display: flex; flex-wrap: wrap; gap: 7px; margin-top: 8px; }}
  .btn {{
    padding: 6px 12px; border-radius: 8px; border: 1px solid color-mix(in srgb, var(--accent-text, var(--accent)) 45%, var(--border));
    background: color-mix(in srgb, var(--accent-text, var(--accent)) 10%, transparent); color: var(--accent-text, var(--accent)); font-weight: 600; font-size: 12px; cursor: pointer;
  }}
  .btn:hover {{ background: color-mix(in srgb, var(--accent-text, var(--accent)) 18%, transparent); }}
  .row {{ display: flex; align-items: center; justify-content: space-between; padding: 8px 0; border-bottom: 1px solid var(--border); gap: 12px; }}
  .row:last-child {{ border-bottom: none; }}
  .themes {{ display: flex; flex-wrap: wrap; gap: 7px; }}
  .theme-chip {{ padding: 6px 12px; border-radius: 8px; border: 1px solid var(--border); cursor: pointer; font-size: 12px; background: rgba(128,128,140,0.09); color: var(--text); }}
  .theme-chip:hover {{ border-color: var(--accent-text, var(--accent)); }}
  .theme-chip.active {{ border-color: var(--accent-text, var(--accent)); background: color-mix(in srgb, var(--accent-text, var(--accent)) 16%, transparent); font-weight: 600; }}
  .color-swatches {{ display: flex; flex-wrap: wrap; gap: 7px; align-items: center; }}
  .color-swatch {{
    width: 23px; height: 23px; border-radius: 50%; cursor: pointer;
    border: 2px solid rgba(255,255,255,0.28);
  }}
  .color-swatch:hover {{ transform: scale(1.12); border-color: #ffffff; }}
  .color-swatch.active {{ border-color: #ffffff; box-shadow: 0 0 0 2px var(--accent-text, var(--accent)); transform: scale(1.1); }}
  .tier-badge {{ display: inline-block; padding: 2px 7px; border-radius: 5px; font-size: 11px; font-weight: 600; margin-right: 6px; }}
  .tier-high {{ background: rgba(46,204,113,0.16); color: #2ECC71; }}
  .tier-mid {{ background: rgba(241,196,15,0.16); color: #F1C40F; }}
  .tier-low {{ background: rgba(231,76,60,0.16); color: #E74C3C; }}
  select {{ background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: 8px; padding: 6px 10px; font-size: 12px; }}
  input[type="color"] {{
    -webkit-appearance: none;
    appearance: none;
    width: 42px; height: 26px; padding: 0;
    border: 1.5px solid rgba(255,255,255,0.32);
    border-radius: 8px; background: transparent; cursor: pointer;
    overflow: hidden; vertical-align: middle; flex-shrink: 0;
  }}
  body[data-preset="light"] input[type="color"] {{ border-color: rgba(0,0,0,0.22); }}
  input[type="color"]::-webkit-color-swatch-wrapper {{ padding: 0; }}
  input[type="color"]::-webkit-color-swatch {{ border: none; border-radius: 6px; }}
  textarea {{
    width: 100%; min-height: 68px; margin-top: 8px; padding: 9px;
    background: var(--bg); color: var(--text); border: 1px solid var(--border);
    border-radius: 8px; font-family: ui-monospace, SFMono-Regular, monospace; font-size: 11.5px;
  }}
  code {{ background: rgba(128,128,140,0.16); padding: 2px 5px; border-radius: 4px; font-size: 11px; }}
  .nav-section-label {{
    margin: 12px 10px 4px;
    padding-top: 10px;
    border-top: 1px solid var(--border);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.7px;
    text-transform: uppercase;
    color: var(--muted);
  }}
  @media (max-width: 720px) {{
    .settings-shell {{ grid-template-columns: 1fr; }}
    .sidebar {{ position: relative; height: auto; border-right: none; border-bottom: 1px solid var(--border); }}
    .nav-pills {{ flex-direction: row; flex-wrap: wrap; align-items: center; }}
    .nav-section-label {{ flex: 0 0 100%; width: 100%; margin: 6px 2px 2px; padding-top: 8px; }}
    .main {{ padding: 22px 18px 48px; }}
  }}
</style>
</head>
<body data-preset="{preset}" class="{anim_body_class}">
  <div class="settings-shell">
    <aside class="sidebar">
      <div class="topbar-title"><span>Settings</span> <span class="version-pill">v{version}</span></div>
      <div class="search-wrap">
        <span class="search-icon">🔍</span>
        <input id="settingsSearch" class="settings-search" type="search" placeholder="Search settings…" autocomplete="off" />
        <div id="searchResults" class="search-results"></div>
      </div>
      <nav class="nav-pills">
        <div class="nav-item active" id="nav-general" onclick="showTab('general')"><span class="nav-ic">⚙️</span>General</div>
        <div class="nav-item" id="nav-appearance" onclick="showTab('appearance')"><span class="nav-ic">🎨</span>Appearance</div>
        <div class="nav-item" id="nav-layout" onclick="showTab('layout')"><span class="nav-ic">📐</span>Layout &amp; Input</div>
        <div class="nav-item" id="nav-privacy" onclick="showTab('privacy')"><span class="nav-ic">🛡️</span>Privacy &amp; Vault</div>
        <div class="nav-item" id="nav-accounts" onclick="showTab('accounts')"><span class="nav-ic">👤</span>Accounts &amp; Data</div>
        <div class="nav-item" id="nav-system" onclick="showTab('system')"><span class="nav-ic">⚡</span>System &amp; Media</div>
        <div class="nav-section-label">For MacBook Only</div>
        <div class="nav-item" id="nav-macos" onclick="showTab('macos')"><span class="nav-ic">🍎</span>Trackpad &amp; Haptics</div>
      </nav>
      <div class="sidebar-foot">Kiro Web Browser · Clean &amp; fast</div>
    </aside>

    <main class="main">
      <div class="section-head">
        <h1 id="sectionTitle">General</h1>
        <p id="sectionSub">Home screen, search engine, and download preferences.</p>
      </div>
    <div class="tab-pane active" id="tab-basic">
      <div class="card" id="card-accounts">
        <h2>Kiro Accounts (Separate Profiles)</h2>
        <p class="sub">Create separate accounts (e.g. Personal, YouTube, Work). Each account has its own isolated cookies, logins, pinned bookmarks, pinned start-screen sites, and history.</p>
        <div id="accountsList" style="display:flex;flex-wrap:wrap;gap:8px;margin-bottom:12px;"></div>
        <div class="row" style="padding-top:6px;">
          <input id="newAccIcon" type="text" value="⭐" style="width:48px;text-align:center;padding:7px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <input id="newAccName" type="text" placeholder="New account name (e.g. YouTube, School)" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <button class="btn" onclick="createAccount()">+ Create Account</button>
        </div>
      </div>


      <div class="card" id="card-home">
        <h2>Home Screen &amp; New Tab Page</h2>
        <p class="sub">Use Kiro's Start Screen or set any custom website link as your Home Screen and New Tab page.</p>
        <div class="row" style="padding-top:4px;">
          <input id="homeUrlInput" type="text" placeholder="kiro://newtab or https://example.com" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <button class="btn" onclick="saveHomeUrl()">Save Home Link</button>
          <button class="btn" onclick="resetHomeUrl()">Reset Default</button>
        </div>
        <div id="homeStatus" style="margin-top:6px;font-size:12px;color:var(--accent);"></div>
      </div>

      <div class="card" id="card-downloads">
        <h2>Downloads &amp; Download Manager</h2>
        <p class="sub">Choose whether Kiro asks before downloading, uses its built-in downloader, or opens downloads in your preferred download program (e.g. Folx, Downie 4, Free Download Manager, aria2c).</p>
        <div class="row">
          <div><strong>When a download starts</strong></div>
          <select id="downloadMode" onchange="save()">
            <option value="ask">Ask Every Time (Recommended)</option>
            <option value="default">Auto-Allow Downloads (~/Downloads — Skip Prompt)</option>
            <option value="custom">Always Use Custom Program</option>
          </select>
        </div>
        <p class="sub" style="margin-top:6px;margin-bottom:4px;font-size:11.5px;color:#f5b041;">&#9888;&#65039; <strong>Risk note:</strong> Choosing <em>Auto-Allow Downloads</em> lets websites save files to your Downloads folder without asking first, which increases the risk of unwanted or malicious drive-by downloads. Keep <strong>Ask Every Time</strong> enabled unless you trust the sites you visit.</p>
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;margin-top:8px;margin-bottom:4px;">
          <div id="dlDetectBadges" style="display:flex;flex-wrap:wrap;gap:8px;flex:1;"></div>
          <button class="btn" type="button" style="margin-top:0;padding:4px 9px;font-size:11px;" onclick="rescanDownloadManagers()">Rescan Apps</button>
        </div>
        <div class="row" style="padding-top:8px;">
          <input id="downloadProgram" type="text" placeholder="Custom download app or CLI (e.g. qBittorrent, Folx, Downie 4, aria2c)" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" onchange="save()" />
          <button class="btn" type="button" style="margin-top:0;white-space:nowrap;" onclick="browseDownloadManager()">Browse…</button>
          <button class="btn" type="button" style="margin-top:0;" onclick="save()">Save</button>
          <button class="btn" type="button" style="margin-top:0;" onclick="testDownloader()">Test App</button>
        </div>
        <div id="dlStatus" style="margin-top:6px;font-size:12px;color:var(--accent);"></div>
      </div>

      <div class="card" id="card-search">
        <h2>Web Search</h2>
        <p class="sub">Startpage is the default. Compare privacy tiers and pick your search engine:</p>
        <div style="display:flex;flex-direction:column;gap:8px;margin-bottom:12px;">
          <div style="display:grid;grid-template-columns:108px 1fr;align-items:center;gap:10px;font-size:12.5px;">
            <span class="tier-badge tier-high" style="margin:0;text-align:center;">Very Private</span>
            <span style="color:var(--text);">Startpage, DuckDuckGo, Qwant, Brave Search, Mojeek, Kagi</span>
          </div>
          <div style="display:grid;grid-template-columns:108px 1fr;align-items:center;gap:10px;font-size:12.5px;">
            <span class="tier-badge tier-mid" style="margin:0;text-align:center;">Mid Privacy</span>
            <span style="color:var(--text);">Ecosia, Swisscows, Wikipedia</span>
          </div>
          <div style="display:grid;grid-template-columns:108px 1fr;align-items:center;gap:10px;font-size:12.5px;">
            <span class="tier-badge tier-low" style="margin:0;text-align:center;">Low Privacy</span>
            <span style="color:var(--text);">Google</span>
          </div>
        </div>
        <div class="row" style="padding-top:10px;">
          <div><strong>Default Search Engine</strong></div>
          <select id="searchEngine" onchange="onSearchSelectChange()" style="min-width:220px;">{search_options}</select>
        </div>
        <div style="margin-top:12px;padding-top:12px;border-top:1px dashed var(--border);">
          <div style="font-size:13px;font-weight:700;margin-bottom:3px;">Custom Search Engine URL</div>
          <div style="color:var(--muted);font-size:12px;margin-bottom:8px;">Use any search engine you want — paste its search prefix (ending with <code>?q=</code>) or include <code>{{query}}</code> where your search text goes.</div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;">
            <input id="customSearchUrl" type="text" placeholder="Search URL (use {{query}} or end with ?q=)" style="flex:1;min-width:240px;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
            <button class="btn" onclick="applyCustomSearch()">Use Custom</button>
            <button class="btn" onclick="testCustomSearch()">Test Search</button>
          </div>
          <div id="customSearchStatus" style="color:var(--muted);font-size:11.5px;margin-top:6px;"></div>
        </div>
      </div>

      <div class="card" id="card-appearance">
        <h2>Appearance &amp; Toolbar Background</h2>
        <div class="themes" style="margin-bottom:12px;">
          <div class="theme-chip" data-preset-chip="kiro-gold" onclick="applyPreset('kiro-gold','#D4AF37','#141418','#1F1F26','#FBFBFE','#9E9EA9',true)">🟡 Kiro Gold</div>
          <div class="theme-chip" data-preset-chip="oled" onclick="applyPreset('oled','#E5E7EB','#000000','#09090B','#FFFFFF','#8E8E98',true)">🌑 OLED Black</div>
          <div class="theme-chip" data-preset-chip="dark" onclick="applyPreset('dark','#E5E7EB','#0E0F12','#16181D','#F3F4F6','#9CA3AF',true)">🌙 Dark</div>
          <div class="theme-chip" data-preset-chip="light" onclick="applyPreset('light','#2563EB','#F3F4F6','#FFFFFF','#111827','#4B5563',true)">☀️ Light</div>
        </div>
        <div class="row">
          <div><strong>Website Theme</strong><div style="color:var(--muted);font-size:11.5px;">Switch websites between Smart Dark Mode and bright Light Mode</div></div>
          <div class="themes">
            <div class="theme-chip" id="siteDarkChip" onclick="setWebsiteDarkMode(true)">🌙 Dark Websites</div>
            <div class="theme-chip" id="siteLightChip" onclick="setWebsiteDarkMode(false)">☀️ Light Websites</div>
          </div>
        </div>
        <div class="row">
          <div><strong>Accent Color</strong><div style="color:var(--muted);font-size:12px;">Change highlight color for tabs, split view, and buttons</div></div>
          <div class="color-swatches">
            <div class="color-swatch" data-color="#D4AF37" style="background:#D4AF37;" title="Kiro Gold" onclick="setAccentColor('#D4AF37')"></div>
            <div class="color-swatch" data-color="#A882FF" style="background:#A882FF;" title="Purple" onclick="setAccentColor('#A882FF')"></div>
            <div class="color-swatch" data-color="#3B82F6" style="background:#3B82F6;" title="Blue" onclick="setAccentColor('#3B82F6')"></div>
            <div class="color-swatch" data-color="#10B981" style="background:#10B981;" title="Emerald" onclick="setAccentColor('#10B981')"></div>
            <div class="color-swatch" data-color="#F43F5E" style="background:#F43F5E;" title="Rose" onclick="setAccentColor('#F43F5E')"></div>
            <div class="color-swatch" data-color="#F97316" style="background:#F97316;" title="Orange" onclick="setAccentColor('#F97316')"></div>
            <div class="color-swatch" data-color="#06B6D4" style="background:#06B6D4;" title="Cyan" onclick="setAccentColor('#06B6D4')"></div>
            <div class="color-swatch" data-color="#E5E7EB" style="background:#E5E7EB;" title="Silver" onclick="setAccentColor('#E5E7EB')"></div>
            <input type="color" id="basicAccentPicker" title="Custom Accent Color" onchange="setAccentColor(this.value)" />
          </div>
        </div>
        <div class="row">
          <div><strong>Toolbar Background Color</strong><div style="color:var(--muted);font-size:12px;">Tint the top tab &amp; address bar</div></div>
          <div style="display:flex;gap:8px;align-items:center;">
            <input type="color" id="chromeBgColor" onchange="saveChromeBgColor()" />
            <button class="btn" onclick="resetChromeBgColor()">Reset Color</button>
          </div>
        </div>
        <div class="row">
          <div style="flex:1;">
            <strong>Toolbar Image or GIF</strong>
            <div style="color:var(--muted);font-size:12px;margin-bottom:6px;">Paste an image/GIF link or pick a file from your device</div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;">
              <input id="chromeBgImageUrl" type="text" placeholder="https://...image.gif or .png / .jpg" style="flex:1;min-width:180px;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
              <button class="btn" onclick="saveChromeBgUrl()">Apply Link</button>
              <label class="btn" style="display:inline-flex;align-items:center;cursor:pointer;">Choose Image / GIF<input id="chromeBgFile" type="file" accept="image/*,.gif,.webp,.png,.jpg,.jpeg" style="display:none;" onchange="uploadChromeBgFile(this)" /></label>
              <button class="btn" onclick="clearChromeBg()">Clear</button>
            </div>
            <div id="chromeBgStatus" style="margin-top:6px;font-size:12px;color:var(--accent);"></div>
          </div>
        </div>
      </div>

      <div class="card" id="card-passwords">
        <h2>Passwords &amp; Autofill</h2>
        <p class="sub">Use <strong>Kiro Vault</strong> (built-in local storage) or <strong>KeePassXC</strong>, protected by <strong>Touch ID</strong> (macOS) or <strong>Windows Hello</strong> (Windows). Click <strong>🔑</strong> on any login form to autofill.</p>
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:10px;">
          <div id="pwDetectBadges" style="display:flex;flex-wrap:wrap;gap:8px;flex:1;"></div>
          <button class="btn" type="button" style="margin-top:0;padding:4px 9px;font-size:11px;" onclick="rescanPasswordManagers()">Rescan</button>
        </div>
        <div class="row">
          <div><strong>Password Manager</strong><div style="color:var(--muted);font-size:12px;">Used when you click 🔑 or save a login</div></div>
          <select id="passwordManager" onchange="onPwManagerChange()">
            <option value="kiro">Kiro Vault (Built-in + Touch ID / Windows Hello)</option>
            <option value="keepassxc">KeePassXC (Plug-in App / .kdbx)</option>
            <option value="bitwarden">Bitwarden (Plug-in App)</option>
            <option value="1password">1Password (Plug-in App)</option>
            <option value="protonpass">Proton Pass (Plug-in App)</option>
            {apple_pw_option}
            <option value="custom">Custom Installed Manager (CLI)</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Biometric Unlock (Touch ID / Windows Hello)</strong><div style="color:var(--muted);font-size:12px;">After unlocking with your master password once this session, use fingerprint/face/PIN for autofill</div></div>
          <input id="biometricUnlock" type="checkbox" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Require Master Password After Restart</strong><div style="color:var(--muted);font-size:12px;">Resets Touch ID / Windows Hello when Kiro closes so someone can't force your finger on it (recommended)</div></div>
          <input id="requireMasterOnRestart" type="checkbox" onchange="save()" />
        </div>
        <div id="kiroVaultWrap" class="row" style="display:flex;">
          <div style="flex:1;">
            <strong>Kiro Vault Master Password (AES-256-GCM + Argon2id)</strong>
            <div id="kiroVaultHint" style="color:var(--muted);font-size:11.5px;margin-bottom:6px;">Encrypts <code>~/.kiro/vault.enc</code> so only your master password can open it. Never saved on disk. 5 wrong tries triggers a cooldown timer.</div>
            <div style="display:flex;gap:8px;align-items:center;">
              <input id="kiroMasterPw" type="password" placeholder="Enter master password…" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
              <button class="btn" type="button" id="kiroVaultUnlockBtn" style="margin-top:0;white-space:nowrap;" onclick="unlockKiroVault()">Unlock Vault</button>
              <button class="btn" type="button" id="kiroVaultLockBtn" style="margin-top:0;white-space:nowrap;" onclick="lockKiroVault()">Lock Now</button>
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:8px;">
              <button class="btn" type="button" style="margin-top:0;" onclick="openVaultWizard()">Vault Setup Wizard</button>
              <button class="btn" type="button" style="margin-top:0;" onclick="importKiroVault()">Import (.csv / .json / .1pux / .opvault / .kdb)</button>
              <button class="btn" type="button" style="margin-top:0;" onclick="exportKiroVault('csv')">Export .csv</button>
              <button class="btn" type="button" style="margin-top:0;" onclick="exportKiroVault('json')">Export .json</button>
            </div>
          </div>
        </div>
        <div id="keepassxcWrap" class="row" style="display:none;">
          <div style="flex:1;">
            <strong>KeePassXC Database Path (.kdbx)</strong>
            <div style="color:var(--muted);font-size:11.5px;margin-bottom:6px;">Enter your master password once; with Biometric Unlock on, Touch ID / Windows Hello auto-unlocks it next time.</div>
            <div style="display:flex;gap:8px;align-items:center;">
              <input id="keepassxcDbPath" type="text" placeholder="~/Documents/Passwords.kdbx" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" onchange="save()" />
              <button class="btn" type="button" style="margin-top:0;white-space:nowrap;" onclick="browseKeePassDb()">Browse…</button>
            </div>
          </div>
        </div>
        <div id="customPwWrap" class="row" style="display:none;">
          <div style="flex:1;">
            <strong>Custom Password Manager Command</strong>
            <div style="color:var(--muted);font-size:11.5px;margin-bottom:6px;">Must already be installed on your computer. Use <code>{{domain}}</code> or <code>{{url}}</code> (e.g. <code>pass show {{domain}}</code> or <code>bw get password {{domain}}</code>).</div>
            <input id="customPwCmd" type="text" placeholder="pass show {{domain}}" style="width:100%;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" onchange="save()" />
          </div>
        </div>
        <div class="row" style="padding-top:10px;flex-direction:column;align-items:stretch;gap:8px;">
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            <input id="pwDomain" type="text" placeholder="Website (e.g. github.com)" style="flex:1;min-width:150px;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
            <input id="pwUser" type="text" placeholder="Username / Email" style="flex:1;min-width:150px;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
            <input id="pwPass" type="password" placeholder="Password" style="flex:1;min-width:140px;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          </div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;">
            <button class="btn" id="pwSaveBtn" style="margin-top:0;white-space:nowrap;" onclick="saveLogin()">Save Login</button>
            <button class="btn" id="pwAuthBtn" style="margin-top:0;white-space:nowrap;display:none;" onclick="openPwManagerApp()">Authenticate (Open App)</button>
            <button class="btn" style="margin-top:0;white-space:nowrap;" onclick="testPwManager()">Test Connection</button>
          </div>
        </div>
        <div id="pwStatus" style="margin-top:8px;font-size:12px;color:var(--accent);"></div>
      </div>

      <div class="card" id="card-import">
        <h2>Import Bookmarks (Chrome, Firefox, Brave, Edge, Safari)</h2>
        <p class="sub">Auto-import directly from Chrome/Brave/Edge on this computer, or pick an exported <code>bookmarks.html</code> file from any browser.</p>
        <div class="row" style="gap:10px;flex-wrap:wrap;">
          <button class="btn primary" onclick="triggerAutoImport()">Auto-Import Chrome / Brave / Edge</button>
          <label class="btn" style="cursor:pointer;">
            Import bookmarks.html…
            <input type="file" accept=".html,.htm" style="display:none;" onchange="importBookmarksFile(this)" />
          </label>
        </div>
        <div id="importStatus" style="margin-top:8px;font-size:12px;color:var(--accent);"></div>
      </div>

      <div class="card" id="card-uninstall">
        <h2>Reset, Backup &amp; Uninstall</h2>
        <p class="sub">Reset all settings back to factory defaults for a clean slate, back up your data to the Desktop, or uninstall Kiro completely.</p>
        <div class="row" style="gap:10px;flex-wrap:wrap;">
          <button class="btn" onclick="factoryResetSettings()">Reset Settings to Default</button>
          <button class="btn" onclick="send('backup_kiro_data')">Back Up Data to Desktop</button>
          <button class="btn" style="border-color:#ff6b6b;color:#ff8787;" onclick="confirmUninstall()">Uninstall Kiro…</button>
        </div>
      </div>

      <div class="card" id="card-media">
        <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;">
          <h2 style="margin:0;">Camera, Microphone &amp; Speakers</h2>
          <button class="btn" onclick="refreshMediaDevices()">Refresh Devices</button>
        </div>
        <p class="sub">Auto-detects connected audio and video devices. Pick your defaults for calls and test them directly below.</p>
        <div class="row" style="gap:10px;flex-wrap:wrap;">
          <div><strong>Preferred Microphone</strong><div id="micStatus" style="color:var(--muted);font-size:11.5px;">Ready</div></div>
          <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
            <select id="defaultMic" onchange="save()" style="min-width:220px;max-width:290px;"><option value="">System Default Microphone</option></select>
            <button class="btn" id="btnTestMic" onclick="toggleMicTest()">Test Mic</button>
          </div>
        </div>
        <div id="micMeterWrap" style="display:none;margin:-2px 0 8px 0;">
          <div style="height:8px;border-radius:999px;background:rgba(128,128,140,0.22);overflow:hidden;">
            <div id="micMeterBar" style="height:100%;width:0%;background:var(--accent);transition:width 0.06s linear;"></div>
          </div>
        </div>
        <div class="row" style="gap:10px;flex-wrap:wrap;">
          <div><strong>Preferred Camera</strong><div id="camStatus" style="color:var(--muted);font-size:11.5px;">Ready</div></div>
          <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
            <select id="defaultCam" onchange="save()" style="min-width:220px;max-width:290px;"><option value="">System Default Camera</option></select>
            <button class="btn" id="btnTestCam" onclick="toggleCamTest()">Test Camera</button>
          </div>
        </div>
        <div id="camPreviewWrap" style="display:none;margin:-2px 0 10px 0;">
          <video id="camPreviewVideo" autoplay playsinline muted style="width:100%;max-width:340px;border-radius:10px;border:1px solid var(--border);background:#000;display:block;"></video>
        </div>
        <div class="row" style="gap:10px;flex-wrap:wrap;">
          <div><strong>Preferred Speakers / Headphones</strong><div id="speakerStatus" style="color:var(--muted);font-size:11.5px;">Plays a soft test chime</div></div>
          <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
            <select id="defaultSpeaker" onchange="save()" style="min-width:220px;max-width:290px;"><option value="">System Default Output</option></select>
            <button class="btn" onclick="testSpeakers()">Test Speakers</button>
          </div>
        </div>
        <div style="margin-top:10px;">
          <strong style="font-size:12.5px;">Site Permissions</strong>
          <div id="mediaPermList" style="margin-top:6px;display:flex;flex-direction:column;gap:6px;"></div>
        </div>
      </div>


    </div>

    <div class="tab-pane" id="tab-advanced">
      <div class="card" id="card-layout">
        <h2>Layout &amp; Sizing</h2>
        <p class="sub">Customize taskbar placement, tab shape, taskbar size, and default window size.</p>
        <div class="row">
          <div><strong>Taskbar Position</strong><div style="color:var(--muted);font-size:12px;">Keep the taskbar at the top or bottom without resizing your window</div></div>
          <select id="tabPosition" onchange="saveLayout()">
            <option value="top">Top (Default)</option>
            <option value="bottom">Bottom</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Tab Shape</strong><div style="color:var(--muted);font-size:12px;">Corner style for browser tabs</div></div>
          <select id="tabStyle" onchange="saveLayout()">
            <option value="rounded">Rounded (Default)</option>
            <option value="pill">Pill</option>
            <option value="sharp">Sharp / Minimal</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Taskbar Size</strong><div style="color:var(--muted);font-size:12px;">Scale tabs, address bar, bookmarks bar, and icons</div></div>
          <select id="uiScale" onchange="saveLayout()">
            <option value="0.85">Compact (85%)</option>
            <option value="1">Default (100%)</option>
            <option value="1.15">Large (115%)</option>
            <option value="1.3">Extra Large (130%)</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Animation Speed</strong><div style="color:var(--muted);font-size:12px;">Control motion speed for tabs, split view, and menus</div></div>
          <select id="animationSpeed" onchange="saveLayout()">
            <option value="1">1x (Default)</option>
            <option value="0.5">0.5x (Fast)</option>
            <option value="0.3">0.3x (Ultra Fast)</option>
            <option value="0">0x (Off / Instant)</option>
          </select>
        </div>
        <div class="row" style="gap:10px;flex-wrap:wrap;">
          <div><strong>Default Window Size</strong><div style="color:var(--muted);font-size:12px;">Only resizes when you pick a size here or press Reset Size</div></div>
          <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
            <select id="winSize" onchange="applyWinSize(this.value)">
              <option value="900x640">900 × 640 (Small)</option>
              <option value="1024x700">1024 × 700 (Compact)</option>
              <option value="1280x820">1280 × 820 (Default)</option>
              <option value="1440x900">1440 × 900</option>
              <option value="1600x1000">1600 × 1000</option>
              <option value="1920x1080">1920 × 1080</option>
              <option value="fullscreen">Fullscreen</option>
              <option value="custom">Custom Size…</option>
            </select>
            <button class="btn" onclick="resetDefaultSize()">Reset Size</button>
          </div>
        </div>
        <div id="customWinSizeRow" style="display:none;align-items:center;justify-content:flex-end;gap:8px;padding:4px 0 8px;flex-wrap:wrap;">
          <input id="customWinW" type="number" min="640" max="7680" placeholder="Width" style="width:92px;padding:6px 8px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <span style="color:var(--muted);font-size:12px;">×</span>
          <input id="customWinH" type="number" min="480" max="4320" placeholder="Height" style="width:92px;padding:6px 8px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <button class="btn" onclick="applyCustomWinSize()">Apply Size</button>
        </div>
        <div class="row">
          <div><strong>Show Bookmarks Bar</strong><div style="color:var(--muted);font-size:12px;">Keep your saved bookmarks and folders visible below the address bar</div></div>
          <input type="checkbox" id="showBookmarksBar" onchange="saveLayout()" />
        </div>
        <div class="row">
          <div><strong>Inverted Scrolling</strong><div style="color:var(--muted);font-size:12px;">Reverse mouse wheel and trackpad scroll direction on web pages</div></div>
          <input type="checkbox" id="invertScroll" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Trackpad Gestures</strong><div style="color:var(--muted);font-size:12px;">Two-finger swipe left/right for Back/Forward &amp; pinch to zoom (MacBook, ThinkPad, Linux &amp; Windows trackpads)</div></div>
          <input type="checkbox" id="trackpadGestures" onchange="save()" />
        </div>
      </div>

      <div class="card" id="card-macos" style="opacity:{mac_card_opacity};">
        <h2>Trackpad &amp; Haptics</h2>
        <p class="sub">{mac_status_note}</p>
        <div id="macHapticsSection" style="{mac_section_style}">
          <div class="row">
            <div><strong>Trackpad Haptics (macOS)</strong><div style="color:var(--muted);font-size:12px;">Subtle Force Touch ticks while scrolling, zooming to 100%, or navigating back/forward</div></div>
            <input type="checkbox" id="scrollHapticsEnabled" onchange="save()" {mac_disabled_attr} />
          </div>
          <div class="row" style="padding:8px 0;">
            <div><strong>Haptic Hover (Links &amp; Tabs)</strong><div style="color:var(--muted);font-size:12px;">Crisp Force Touch tick when hovering over links, buttons, and moving across tabs</div></div>
            <input type="checkbox" id="hoverHapticsEnabled" onchange="save()" {mac_disabled_attr} />
          </div>
          <div class="row" style="padding:8px 0;">
            <div><strong>Pinch-Zoom Haptics (macOS)</strong><div style="color:var(--muted);font-size:12px;">Tactile Force Touch ticks as you pinch in and out with the trackpad, matching your speed</div></div>
            <input type="checkbox" id="zoomHapticsEnabled" onchange="save()" {mac_disabled_attr} />
          </div>
          <div class="row">
            <div><strong>Feel Pattern</strong><div style="color:var(--muted);font-size:12px;">Pick one of Apple's built-in Force Touch sensations</div></div>
            <select id="scrollHapticsPattern" onchange="save()" {mac_disabled_attr}>
              <option value="level_change">Firm Notch (Recommended)</option>
              <option value="alignment">Crisp Tick</option>
              <option value="generic">Soft Tap</option>
            </select>
          </div>
          <div class="row">
            <div style="flex:1;">
              <strong>Haptic Strength</strong>
              <div style="color:var(--muted);font-size:12px;">Level <span id="scrollHapticsStrengthVal">3</span>/5 — higher levels fire a stronger multi-pulse Force Touch burst</div>
              <input type="range" id="scrollHapticsStrength" min="1" max="5" step="1" value="3" style="width:100%;margin-top:6px;" oninput="document.getElementById('scrollHapticsStrengthVal').textContent=this.value" onchange="save()" {mac_disabled_attr} />
            </div>
          </div>
          <div class="row">
            <div style="flex:1;">
              <strong>Scroll Tick Spacing</strong>
              <div style="color:var(--muted);font-size:12px;">One tick every <span id="scrollHapticsStepVal">48</span> px scrolled</div>
              <input type="range" id="scrollHapticsStep" min="20" max="200" step="5" value="48" style="width:100%;margin-top:6px;" oninput="document.getElementById('scrollHapticsStepVal').textContent=this.value" onchange="save()" {mac_disabled_attr} />
            </div>
            <button class="btn" onclick="testHaptic()" {mac_disabled_attr}>Test Feel</button>
          </div>
        </div>
      </div>

      <div class="card" id="card-efficiency">
        <h2>Smart Efficiency &amp; Power (CPU / RAM / Battery)</h2>
        <p class="sub">Kiro monitors system load, memory pressure, and battery status to stay ultra-light and automatically put idle background tabs to sleep when needed.</p>
        <div id="effStatsGrid" style="display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin-bottom:12px;">
          <div style="background:rgba(128,128,140,0.10);border:1px solid var(--border);border-radius:10px;padding:9px 11px;">
            <div style="font-size:10.5px;color:var(--muted);text-transform:uppercase;letter-spacing:0.4px;">CPU</div>
            <div id="statCpu" style="font-size:13.5px;font-weight:600;margin-top:2px;">—</div>
          </div>
          <div style="background:rgba(128,128,140,0.10);border:1px solid var(--border);border-radius:10px;padding:9px 11px;">
            <div style="font-size:10.5px;color:var(--muted);text-transform:uppercase;letter-spacing:0.4px;">RAM</div>
            <div id="statRam" style="font-size:13.5px;font-weight:600;margin-top:2px;">—</div>
          </div>
          <div style="background:rgba(128,128,140,0.10);border:1px solid var(--border);border-radius:10px;padding:9px 11px;">
            <div style="font-size:10.5px;color:var(--muted);text-transform:uppercase;letter-spacing:0.4px;">Power</div>
            <div id="statPower" style="font-size:13.5px;font-weight:600;margin-top:2px;">—</div>
          </div>
          <div style="background:rgba(128,128,140,0.10);border:1px solid var(--border);border-radius:10px;padding:9px 11px;">
            <div style="font-size:10.5px;color:var(--muted);text-transform:uppercase;letter-spacing:0.4px;">Tabs</div>
            <div id="statTabs" style="font-size:13.5px;font-weight:600;margin-top:2px;">—</div>
          </div>
        </div>
        <div class="row">
          <div><strong>Efficiency Mode</strong><div id="statEffective" style="color:var(--accent);font-size:12px;">Smart Auto watches CPU, RAM &amp; Battery</div></div>
          <select id="efficiencyMode" onchange="save()">
            <option value="auto">Smart Auto (Recommended)</option>
            <option value="performance">Performance (Keep Tabs Awake)</option>
            <option value="battery">Eco / Battery Saver (3 min sleep)</option>
            <option value="ultra">Ultra Saver (1 min sleep)</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Auto-Sleep Idle Background Tabs</strong><div style="color:var(--muted);font-size:12px;">Frees RAM &amp; stops background timers; tabs reload instantly when clicked</div></div>
          <input type="checkbox" id="autoSleepTabs" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Smart Adaptive Refresh Rate (ProMotion / VRR)</strong><div style="color:var(--muted);font-size:12px;">Full 120Hz/144Hz+ smoothness while active; pauses idle background animations so your display can drop down to its lowest Hz (e.g. 10Hz on MacBook Pro)</div></div>
          <input type="checkbox" id="adaptiveRefreshRate" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Smart Dark Mode (Websites)</strong><div style="color:var(--muted);font-size:12px;">Switches bright white websites to charcoal black with readable light text without inverting photos or colors</div></div>
          <input type="checkbox" id="smartDarkMode" onchange="save()" />
        </div>
        <div class="btn-row">
          <button class="btn" onclick="window.ipc.postMessage(JSON.stringify({{cmd:'sleep_idle_tabs'}}))">💤 Sleep Idle Tabs Now</button>
          <button class="btn" onclick="window.ipc.postMessage(JSON.stringify({{cmd:'request_efficiency_stats'}}))">Refresh Stats</button>
        </div>
      </div>

      <div class="card" id="card-theme-studio">
        <h2>Theme Studio &amp; Custom CSS</h2>
        <p class="sub">Fine-tune every color in Kiro or write custom CSS for the browser toolbar. Drop <code>.js</code> userscripts into <code>{ext_path}</code>.</p>
        <div class="row">
          <div><strong>Accent Color</strong></div>
          <input type="color" id="accentPicker" onchange="updateColors()" />
        </div>
        <div class="row">
          <div><strong>Background Color</strong></div>
          <input type="color" id="bgPicker" onchange="updateColors()" />
        </div>
        <div class="row">
          <div><strong>Toolbar / Surface Color</strong></div>
          <input type="color" id="surfacePicker" onchange="updateColors()" />
        </div>
        <div class="row">
          <div><strong>Text Color</strong></div>
          <input type="color" id="textPicker" onchange="updateColors()" />
        </div>
        <div style="margin-top:10px;">
          <strong>Custom Toolbar CSS</strong>
          <textarea id="customCss" placeholder="/* Example: .url-wrap {{ border-radius: 6px; }} */"></textarea>
          <div class="btn-row">
            <button class="btn" onclick="saveCustomCss()">Apply CSS</button>
            <button class="btn" onclick="applyPreset('kiro-gold','#D4AF37','#141418','#1F1F26','#FBFBFE','#9E9EA9')">Reset Theme</button>
          </div>
        </div>
      </div>

      <div class="card" id="card-privacy">
        <h2>Privacy &amp; Security</h2>
        <div class="row">
          <div><strong>Ad &amp; Tracker Shield</strong><div style="color:var(--muted);font-size:12px;">Blocks ad-sync requests, analytics &amp; sendBeacon (turn off if a site breaks)</div></div>
          <input type="checkbox" id="adblock" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Block Unwanted Popups</strong><div style="color:var(--muted);font-size:12px;">Blocks ad popups (turn off temporarily if a bank or login popup is blocked)</div></div>
          <input type="checkbox" id="blockPopups" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Strip URL Tracking Parameters</strong><div style="color:var(--muted);font-size:12px;">Removes <code>utm_*</code>, <code>fbclid</code>, <code>gclid</code>, etc. from links</div></div>
          <input type="checkbox" id="stripTrackers" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>HTTPS-Only Mode</strong><div style="color:var(--muted);font-size:12px;">Automatically upgrades HTTP connections to HTTPS</div></div>
          <input type="checkbox" id="httpsOnly" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Strict Fingerprint Protection</strong><div style="color:var(--muted);font-size:12px;">Sends DoNotTrack &amp; GlobalPrivacyControl</div></div>
          <input type="checkbox" id="strictPrivacy" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Private Tabs by Default</strong><div style="color:var(--muted);font-size:12px;">Opens new tabs without saving history or cookies</div></div>
          <input type="checkbox" id="privateDefault" onchange="save()" />
        </div>
        <div class="btn-row">
          <button class="btn" onclick="window.ipc.postMessage(JSON.stringify({{cmd:'clear_history'}}))">Clear History</button>
          <button class="btn" onclick="window.ipc.postMessage(JSON.stringify({{cmd:'clear_cookies'}}))">Clear Cookies &amp; Site Data</button>
          <button class="btn" onclick="window.ipc.postMessage(JSON.stringify({{cmd:'clear_all_data'}}))">Clear All Tracking Data</button>
        </div>
        <div id="privacyStatus" style="margin-top:8px;font-size:12px;color:var(--accent);"></div>
      </div>



    </div>
    </main>
  </div>

  <div id="vaultWizardModal" style="display:none;position:fixed;inset:0;background:rgba(0,0,0,0.68);backdrop-filter:blur(10px);-webkit-backdrop-filter:blur(10px);z-index:10000;align-items:center;justify-content:center;padding:20px;">
    <div class="card" style="max-width:520px;width:100%;margin:0;padding:24px;">
      <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:10px;">
        <h2 style="margin:0;">Kiro Vault Setup Wizard</h2>
        <button class="btn" type="button" style="margin-top:0;padding:4px 9px;" onclick="closeVaultWizard()">×</button>
      </div>
      <div id="vwStepDots" style="display:flex;gap:6px;margin-bottom:16px;">
        <span class="tier-badge tier-high" id="vwDot1">1. Master Password</span>
        <span class="tier-badge tier-mid" id="vwDot2">2. Biometrics</span>
        <span class="tier-badge tier-mid" id="vwDot3">3. Import / Export</span>
        <span class="tier-badge tier-mid" id="vwDot4">4. Done</span>
      </div>

      <div id="vwStep1">
        <p class="sub">Your Kiro Vault is encrypted locally with <strong>AES-256-GCM + Argon2id</strong>. Your master password is never stored on disk, and 5 wrong tries triggers a cooldown timer.</p>
        <input id="vwMasterPw" type="password" placeholder="Create or enter your Master Password…" style="width:100%;padding:9px 11px;border-radius:7px;border:1px solid var(--border);background:var(--bg);color:var(--text);margin-bottom:10px;" />
        <div style="display:flex;gap:8px;justify-content:flex-end;">
          <button class="btn" type="button" onclick="vwUnlockOrCreate()">Unlock / Set Master Password →</button>
        </div>
      </div>

      <div id="vwStep2" style="display:none;">
        <p class="sub">Choose how Kiro Vault behaves after you close and reopen the browser:</p>
        <div class="row">
          <div><strong>Touch ID / Windows Hello</strong><div style="color:var(--muted);font-size:12px;">Use biometrics for autofill after unlocking once</div></div>
          <input id="vwBio" type="checkbox" checked />
        </div>
        <div class="row">
          <div><strong>Require Master Password After Restart</strong><div style="color:var(--muted);font-size:12px;">Recommended: resets biometrics on browser close</div></div>
          <input id="vwReqRestart" type="checkbox" checked />
        </div>
        <div style="display:flex;gap:8px;justify-content:space-between;margin-top:14px;">
          <button class="btn" type="button" onclick="vwGo(1)">← Back</button>
          <button class="btn" type="button" onclick="vwSaveBioAndNext()">Save &amp; Continue →</button>
        </div>
      </div>

      <div id="vwStep3" style="display:none;">
        <p class="sub">Import existing logins or export an encrypted-verified backup. Supported imports: <code>.csv</code>, <code>.json</code>, <code>.1pux</code>, <code>.opvault</code> (info), <code>.kdb</code> / <code>.kdbx</code>.</p>
        <div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:10px;">
          <button class="btn" type="button" onclick="importKiroVault()">Import From File…</button>
          <button class="btn" type="button" onclick="exportKiroVault('csv')">Export .csv</button>
          <button class="btn" type="button" onclick="exportKiroVault('json')">Export .json</button>
        </div>
        <div style="display:flex;gap:8px;justify-content:space-between;margin-top:14px;">
          <button class="btn" type="button" onclick="vwGo(2)">← Back</button>
          <button class="btn" type="button" onclick="vwGo(4)">Continue →</button>
        </div>
      </div>

      <div id="vwStep4" style="display:none;">
        <p class="sub" id="vwSummaryText">Your encrypted Kiro Vault is set up and ready to use.</p>
        <div style="display:flex;gap:8px;justify-content:flex-end;margin-top:14px;">
          <button class="btn" type="button" onclick="closeVaultWizard()">Finish</button>
        </div>
      </div>

      <div id="vwStatus" style="margin-top:10px;font-size:12px;color:var(--accent);"></div>
    </div>
  </div>
<script>
  function send(cmd, extra = {{}}) {{
    if (window.ipc && window.ipc.postMessage) {{
      window.ipc.postMessage(JSON.stringify(Object.assign({{ cmd }}, extra)));
    }}
  }}
  function importBookmarksFile(input) {{
    const f = input && input.files && input.files[0];
    if (!f) return;
    const st = document.getElementById('importStatus');
    if (st) st.textContent = 'Reading ' + f.name + '…';
    const reader = new FileReader();
    reader.onload = () => {{
      send('import_bookmarks_html', {{ title: String(reader.result || '') }});
      if (st) st.textContent = 'Sent ' + f.name + ' for import — check toolbar toast.';
      input.value = '';
    }};
    reader.onerror = () => {{
      if (st) st.textContent = 'Could not read file.';
    }};
    reader.readAsText(f);
  }}
  function triggerAutoImport() {{
    const st = document.getElementById('importStatus');
    if (st) st.textContent = 'Scanning Chrome, Brave, and Edge bookmarks…';
    send('import_bookmarks_auto');
  }}
  function factoryResetSettings() {{
    let modal = document.getElementById('kiroResetModal');
    if (modal) modal.remove();
    modal = document.createElement('div');
    modal.id = 'kiroResetModal';
    modal.style.cssText = 'position:fixed;inset:0;z-index:9999;background:rgba(0,0,0,0.62);backdrop-filter:blur(10px);-webkit-backdrop-filter:blur(10px);display:flex;align-items:center;justify-content:center;padding:20px;';
    const box = document.createElement('div');
    box.style.cssText = 'max-width:420px;width:100%;background:var(--surface,#1c202a);border:1px solid var(--border,rgba(255,255,255,0.16));border-radius:16px;padding:22px;box-shadow:0 24px 64px rgba(0,0,0,0.55);color:var(--text,#f4f6fb);';
    const h = document.createElement('h3');
    h.textContent = 'Reset Settings to Default?';
    h.style.cssText = 'margin:0 0 8px;font-size:17px;';
    const p = document.createElement('p');
    p.textContent = 'This resets all Kiro preferences back to factory defaults. Your bookmarks, saved logins, and notes will stay safe.';
    p.style.cssText = 'margin:0 0 18px;font-size:13px;color:var(--muted,#9aa2b1);line-height:1.45;';
    const actions = document.createElement('div');
    actions.style.cssText = 'display:flex;justify-content:flex-end;gap:10px;';
    const cancelBtn = document.createElement('button');
    cancelBtn.className = 'btn';
    cancelBtn.textContent = 'Cancel';
    cancelBtn.onclick = () => modal.remove();
    const confirmBtn = document.createElement('button');
    confirmBtn.className = 'btn';
    confirmBtn.textContent = 'Reset to Default';
    confirmBtn.style.cssText = 'background:var(--accent,#D4AF37);color:#111;border-color:transparent;font-weight:700;';
    confirmBtn.onclick = () => {{
      modal.remove();
      requestAnimationFrame(() => {{
        setTimeout(() => send('factory_reset_settings'), 16);
      }});
    }};
    actions.appendChild(cancelBtn);
    actions.appendChild(confirmBtn);
    box.appendChild(h);
    box.appendChild(p);
    box.appendChild(actions);
    modal.appendChild(box);
    modal.addEventListener('click', (e) => {{ if (e.target === modal) modal.remove(); }});
    document.body.appendChild(modal);
  }}

  function confirmUninstall() {{
    let modal = document.getElementById('kiroUninstallModal');
    if (modal) modal.remove();
    modal = document.createElement('div');
    modal.id = 'kiroUninstallModal';
    modal.style.cssText = 'position:fixed;inset:0;z-index:9999;background:rgba(0,0,0,0.62);backdrop-filter:blur(10px);-webkit-backdrop-filter:blur(10px);display:flex;align-items:center;justify-content:center;padding:20px;';
    const box = document.createElement('div');
    box.style.cssText = 'max-width:460px;width:100%;background:var(--surface,#1c202a);border:1px solid var(--border,rgba(255,255,255,0.16));border-radius:16px;padding:22px;box-shadow:0 24px 64px rgba(0,0,0,0.55);color:var(--text,#f4f6fb);';
    box.innerHTML = `
      <h2 style="margin:0 0 8px;font-size:18px;">Uninstall Kiro</h2>
      <p style="margin:0 0 14px;font-size:13px;line-height:1.5;opacity:0.86;">Before uninstalling, do you want to save or export your data (bookmarks, profiles, notes, or Kiro Vault passwords) so you can recover it later?</p>
      <div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:16px;">
        <button type="button" class="btn" id="uninstBackupBtn">Back Up All Data to Desktop</button>
        <button type="button" class="btn" id="uninstVaultBtn">Export Passwords…</button>
      </div>
      <div id="uninstMsg" style="font-size:12px;color:#4ade80;margin-bottom:12px;min-height:16px;"></div>
      <div style="display:flex;gap:8px;flex-wrap:wrap;justify-content:flex-end;border-top:1px solid rgba(255,255,255,0.12);padding-top:14px;">
        <button type="button" class="btn" id="uninstCancelBtn">Cancel</button>
        <button type="button" class="btn" id="uninstKeepBtn">Uninstall (Keep Data)</button>
        <button type="button" class="btn" id="uninstWipeBtn" style="border-color:#ff6b6b;color:#ff8787;">Uninstall &amp; Wipe All Data</button>
      </div>`;
    modal.appendChild(box);
    document.body.appendChild(modal);
    document.getElementById('uninstCancelBtn').onclick = () => modal.remove();
    document.getElementById('uninstBackupBtn').onclick = () => {{
      send('backup_kiro_data');
      document.getElementById('uninstMsg').textContent = 'Backup started — check your Desktop before wiping.';
    }};
    document.getElementById('uninstVaultBtn').onclick = () => {{
      modal.remove();
      const pw = document.getElementById('card-passwords');
      if (pw) pw.scrollIntoView({{ behavior: 'smooth', block: 'center' }});
    }};
    document.getElementById('uninstKeepBtn').onclick = () => {{
      modal.remove();
      send('uninstall_kiro', {{ id: 0 }});
    }};
    document.getElementById('uninstWipeBtn').onclick = () => {{
      modal.remove();
      send('uninstall_kiro', {{ id: 1 }});
    }};
  }}
  let cfg = {cfg_json};
  const accountsState = {accounts_json};
  let pwStatusInfo = {pw_status_json};
  let dlAppsInfo = {dl_apps_json};

  const SETTINGS_CATS = {{
    general: {{ title: 'General', sub: 'Home screen, search engine, and download preferences.', cards: ['card-home', 'card-search', 'card-downloads'] }},
    appearance: {{ title: 'Appearance', sub: 'Presets, accent colors, toolbar background, and custom CSS.', cards: ['card-appearance', 'card-theme-studio'] }},
    layout: {{ title: 'Layout & Input', sub: 'Taskbar position, shape, size, scrolling, and gestures.', cards: ['card-layout'] }},
    macos: {{ title: 'Trackpad & Haptics', sub: 'For MacBook only — automatically enabled on macOS with a Force Touch trackpad.', cards: ['card-macos'] }},
    privacy: {{ title: 'Privacy & Vault', sub: 'Ad & tracker shield, passwords, and autofill security.', cards: ['card-privacy', 'card-passwords'] }},
    accounts: {{ title: 'Accounts & Data', sub: 'Profiles, bookmark imports, backups, and uninstall.', cards: ['card-accounts', 'card-import', 'card-uninstall'] }},
    system: {{ title: 'System & Media', sub: 'Performance, battery efficiency, camera, mic, and audio.', cards: ['card-efficiency', 'card-media'] }}
  }};

  function categoryForCard(cardId) {{
    for (const [k, meta] of Object.entries(SETTINGS_CATS)) {{
      if (meta.cards.includes(cardId)) return k;
    }}
    return 'general';
  }}

  function showTab(name) {{
    let target = name;
    if (name === 'basic') target = 'general';
    else if (name === 'advanced') target = 'layout';
    if (!SETTINGS_CATS[target]) target = 'general';
    const meta = SETTINGS_CATS[target];
    const tEl = document.getElementById('sectionTitle');
    const sEl = document.getElementById('sectionSub');
    if (tEl) tEl.textContent = meta.title;
    if (sEl) sEl.textContent = meta.sub;
    Object.keys(SETTINGS_CATS).forEach(k => {{
      const nav = document.getElementById('nav-' + k);
      if (nav) nav.classList.toggle('active', k === target);
    }});
    const showSet = new Set(meta.cards);
    document.querySelectorAll('.main .card[id]').forEach(card => {{
      card.classList.toggle('cat-hidden', !showSet.has(card.id));
    }});
    window.scrollTo({{ top: 0, behavior: 'auto' }});
  }}

  function init() {{
    showTab('general');
    document.getElementById('adblock').checked = cfg.adblock_enabled;
    document.getElementById('blockPopups').checked = cfg.block_popups !== false;
    document.getElementById('stripTrackers').checked = cfg.strip_trackers !== false;
    document.getElementById('httpsOnly').checked = cfg.https_only;
    document.getElementById('strictPrivacy').checked = cfg.strict_privacy;
    document.getElementById('privateDefault').checked = cfg.private_by_default;
    syncCustomSearchInput();
    document.getElementById('accentPicker').value = cfg.theme.accent_color;
    syncAccentSwatches(cfg.theme.accent_color);
    syncSafeAccentText(cfg.theme.accent_color, cfg.theme.bg_color);
    syncThemeChips();
    document.getElementById('bgPicker').value = cfg.theme.bg_color;
    document.getElementById('surfacePicker').value = cfg.theme.surface_color;
    document.getElementById('textPicker').value = cfg.theme.text_color;
    document.getElementById('tabPosition').value = cfg.tab_position || 'top';
    document.getElementById('tabStyle').value = cfg.tab_style || 'rounded';
    document.getElementById('uiScale').value = String(cfg.ui_scale || 1);
    const animSpd = cfg.animation_speed !== undefined ? cfg.animation_speed : 1;
    document.getElementById('animationSpeed').value = String(animSpd);
    applyAnimSpeed(animSpd);
    document.getElementById('winSize').value = Math.round(cfg.window_width || 1280) + 'x' + Math.round(cfg.window_height || 820);
    document.getElementById('showBookmarksBar').checked = cfg.show_bookmarks_bar !== false;
    const _spb = document.getElementById('showPrivateBtn'); if (_spb) _spb.checked = cfg.show_private_btn !== false;
    const _shb = document.getElementById('showHistoryBtn'); if (_shb) _shb.checked = cfg.show_history_btn !== false;
    document.getElementById('invertScroll').checked = !!cfg.invert_scroll;
    document.getElementById('trackpadGestures').checked = cfg.trackpad_gestures !== false;
    const _hdr = document.getElementById('hdrPreferred'); if (_hdr) _hdr.checked = cfg.hdr_preferred !== false;
    const hEn = document.getElementById('scrollHapticsEnabled');
    if (hEn) hEn.checked = !!cfg.scroll_haptics_enabled;
    const hhEn = document.getElementById('hoverHapticsEnabled');
    if (hhEn) hhEn.checked = !!cfg.hover_haptics_enabled;
    const zhEn = document.getElementById('zoomHapticsEnabled');
    if (zhEn) zhEn.checked = !!cfg.zoom_haptics_enabled;
    const hPat = document.getElementById('scrollHapticsPattern');
    if (hPat) hPat.value = cfg.scroll_haptics_pattern || 'level_change';
    const hStr = document.getElementById('scrollHapticsStrength');
    const hStrVal = document.getElementById('scrollHapticsStrengthVal');
    if (hStr) {{
      const sv = Math.min(5, Math.max(1, Number(cfg.scroll_haptics_strength || 3)));
      hStr.value = String(sv);
      if (hStrVal) hStrVal.textContent = String(sv);
    }}
    const hStep = document.getElementById('scrollHapticsStep');
    const hStepVal = document.getElementById('scrollHapticsStepVal');
    if (hStep) {{
      const v = Math.min(200, Math.max(20, Number(cfg.scroll_haptics_step || 48)));
      hStep.value = String(v);
      if (hStepVal) hStepVal.textContent = String(v);
    }}
    document.getElementById('efficiencyMode').value = cfg.efficiency_mode || 'auto';
    document.getElementById('autoSleepTabs').checked = cfg.auto_sleep_tabs !== false;
    document.getElementById('adaptiveRefreshRate').checked = cfg.adaptive_refresh_rate !== false;
    document.getElementById('smartDarkMode').checked = cfg.smart_dark_mode !== false;
    document.getElementById('passwordManager').value = (cfg.password_manager === 'keychain' || !cfg.password_manager) ? 'kiro' : cfg.password_manager;
    const bioEl = document.getElementById('biometricUnlock');
    if (bioEl) bioEl.checked = cfg.biometric_unlock !== false;
    const reqMasterEl = document.getElementById('requireMasterOnRestart');
    if (reqMasterEl) reqMasterEl.checked = cfg.require_master_on_restart !== false;
    document.getElementById('keepassxcDbPath').value = cfg.keepassxc_db_path || '';
    document.getElementById('customPwCmd').value = cfg.custom_pw_cmd || '';
    const dm = document.getElementById('defaultMic'); if (dm) dm.value = cfg.default_mic || '';
    const dc = document.getElementById('defaultCam'); if (dc) dc.value = cfg.default_cam || '';
    const ds = document.getElementById('defaultSpeaker'); if (ds) ds.value = cfg.default_speaker || '';
    renderMediaPerms();
    renderPwBadges();
    renderDlBadges();
    syncPwFields();
    window.ipc.postMessage(JSON.stringify({{ cmd: 'request_efficiency_stats' }}));
    document.getElementById('customCss').value = cfg.custom_css || '';
    document.getElementById('homeUrlInput').value = cfg.home_url || 'kiro://newtab';
    document.getElementById('downloadMode').value = cfg.download_mode || 'ask';
    document.getElementById('downloadProgram').value = cfg.download_program || '';
    document.getElementById('chromeBgColor').value = cfg.chrome_bg_color || '#141822';
    const imgVal = cfg.chrome_bg_image || '';
    document.getElementById('chromeBgImageUrl').value = imgVal.startsWith('data:') ? '(Uploaded local image / GIF)' : imgVal;
    renderAccounts();
    initSettingsSearch();
    handleHashDeepLink();
  }}

  const SETTINGS_INDEX = [
    {{ tab: 'basic', card: 'card-import', title: 'Import Bookmarks', sub: 'Chrome, Firefox, Brave, Edge, Safari, HTML', keys: 'import bookmarks chrome firefox brave edge safari html migrate' }},
    {{ tab: 'basic', card: 'card-uninstall', title: 'Uninstall Kiro & Backup', sub: 'Back up data or cleanly remove Kiro', keys: 'uninstall remove delete backup reset clean' }},
    {{ tab: 'basic', card: 'card-accounts', title: 'Kiro Accounts & Profiles', sub: 'Separate cookies, logins, bookmarks, history', keys: 'account accounts profile profiles personal work separate isolate' }},
    {{ tab: 'basic', card: 'card-home', title: 'Home Screen & New Tab Page', sub: 'Set custom start page URL', keys: 'home newtab start screen default page link url' }},
    {{ tab: 'basic', card: 'card-downloads', title: 'Downloads & Download Manager', sub: 'Ask, default ~/Downloads, or custom app (qBittorrent, Folx)', keys: 'download downloads manager qbittorrent torrent magnet folx downie aria2c custom app program' }},
    {{ tab: 'basic', card: 'card-search', title: 'Web Search Engine', sub: 'Startpage, DuckDuckGo, Qwant, Brave, Google', keys: 'search engine startpage duckduckgo qwant brave mojeek kagi ecosia wikipedia google privacy tier' }},
    {{ tab: 'basic', card: 'card-appearance', title: 'Appearance & Accent Color', sub: 'Themes, presets, accent swatches, toolbar image/GIF', keys: 'theme appearance preset gold oled dark light accent color purple blue green toolbar background image gif' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'Tab Bar Position & Shape', sub: 'Top, bottom, rounded, pill, sharp', keys: 'layout tab bar position top bottom shape rounded pill sharp' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'UI Scale & Default Window Size', sub: 'Resize icons, toolbar, and startup window', keys: 'ui scale size compact large zoom window width height reset' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'Animation Speed', sub: '1x default, 0.5x fast, 0.3x ultra fast, 0x instant', keys: 'animation animations speed motion fast instant 0x 0.5x 0.3x 1x' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'Bookmarks Bar & Toolbar Buttons', sub: 'Toggle bookmarks bar, private button, history button', keys: 'bookmarks bar private button history button toolbar show hide' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'Inverted Scrolling', sub: 'Reverse mouse wheel and trackpad scroll direction', keys: 'scroll scrolling invert inverted reverse wheel trackpad natural' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'Trackpad Gestures', sub: 'Two-finger swipe left/right and pinch to zoom', keys: 'gesture gestures trackpad swipe back forward pinch zoom thinkpad macbook' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'HDR & Wide Color Preference', sub: 'Allow compatible displays to render high dynamic range media', keys: 'hdr wide color display video brightness dynamic range' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'Scroll Haptic Feedback (macOS)', sub: 'Force Touch trackpad ticks with pattern and step distance', keys: 'haptic haptics feedback force touch trackpad macos tick vibration' }},
    {{ tab: 'advanced', card: 'card-efficiency', title: 'Smart Adaptive Refresh Rate (ProMotion / VRR)', sub: '120Hz/144Hz+ active smoothness, pauses idle animations for low Hz', keys: 'refresh rate hz 120hz 144hz 240hz promotion vrr idle fps 10hz battery smooth' }},
    {{ tab: 'advanced', card: 'card-efficiency', title: 'Smart Efficiency & Power', sub: 'CPU, RAM, battery monitoring and idle tab sleeping', keys: 'efficiency power battery cpu ram memory sleep idle tabs eco ultra performance' }},
    {{ tab: 'advanced', card: 'card-theme-studio', title: 'Theme Studio & Custom CSS', sub: 'Fine-tune colors and custom toolbar stylesheet', keys: 'theme studio custom css stylesheet colors accent surface background text userscript extension' }},
    {{ tab: 'advanced', card: 'card-privacy', title: 'Ad & Tracker Shield / Popups', sub: 'Block ads, trackers, popups, strip URL params', keys: 'privacy security adblock ads tracker tracking shield popup popups strip utm fbclid gclid https fingerprint' }},
    {{ tab: 'advanced', card: 'card-privacy', title: 'Clear Cookies, History & Tracking Data', sub: 'Wipe cookies, site storage, cache, and history', keys: 'clear cookies cookie history tracking data wipe delete site storage cache private' }},
    {{ tab: 'basic', card: 'card-passwords', title: 'Passwords & Autofill', sub: 'Kiro Built-in Vault, Touch ID / Windows Hello, KeePassXC, or custom CLI', keys: 'password passwords autofill key vault touch id windows hello biometric fingerprint keepassxc kdbx login credentials custom cli' }},
    {{ tab: 'basic', card: 'card-media', title: 'Camera, Microphone & Speakers', sub: 'Default audio/video devices and per-site Allow/Block rules', keys: 'camera mic microphone speaker headphones audio video zoom meet permissions allow block' }}
  ];

  function jumpToSetting(tab, cardId) {{
    showTab(cardId ? categoryForCard(cardId) : tab);
    const resBox = document.getElementById('searchResults');
    if (resBox) resBox.classList.remove('open');
    const el = document.getElementById(cardId);
    if (!el) return;
    requestAnimationFrame(() => {{
      el.scrollIntoView({{ behavior: 'smooth', block: 'center' }});
      el.classList.remove('card-highlight');
      void el.offsetWidth;
      el.classList.add('card-highlight');
      setTimeout(() => el.classList.remove('card-highlight'), 1500);
    }});
  }}

  window.kiroOpenSection = function(sec) {{
    const s = (sec || '').toLowerCase().replace(/^#/, '');
    if (!s) return;
    const map = {{
      passwords: ['basic', 'card-passwords'],
      password: ['basic', 'card-passwords'],
      autofill: ['basic', 'card-passwords'],
      keepassxc: ['basic', 'card-passwords'],
      keychain: ['basic', 'card-passwords'],
      privacy: ['advanced', 'card-privacy'],
      cookies: ['advanced', 'card-privacy'],
      cookie: ['advanced', 'card-privacy'],
      efficiency: ['advanced', 'card-efficiency'],
      power: ['advanced', 'card-efficiency'],
      battery: ['advanced', 'card-efficiency'],
      layout: ['advanced', 'card-layout'],
      scroll: ['advanced', 'card-layout'],
      theme: ['advanced', 'card-theme-studio'],
      appearance: ['basic', 'card-appearance'],
      downloads: ['basic', 'card-downloads'],
      search: ['basic', 'card-search'],
      home: ['basic', 'card-home'],
      accounts: ['basic', 'card-accounts'],
      advanced: ['advanced', 'card-layout'],
      basic: ['basic', 'card-accounts']
    }};
    const target = map[s];
    if (target) {{
      jumpToSetting(target[0], target[1]);
    }}
  }};

  function handleHashDeepLink() {{
    if (window.location.hash) {{
      window.kiroOpenSection(window.location.hash);
    }}
    window.addEventListener('hashchange', () => window.kiroOpenSection(window.location.hash));
  }}

  function initSettingsSearch() {{
    const input = document.getElementById('settingsSearch');
    const box = document.getElementById('searchResults');
    if (!input || !box) return;
    const render = () => {{
      const q = input.value.trim().toLowerCase();
      box.textContent = '';
      if (!q) {{
        box.classList.remove('open');
        return;
      }}
      const terms = q.split(/\s+/).filter(Boolean);
      const matches = SETTINGS_INDEX.filter(item => {{
        const hay = (item.title + ' ' + item.sub + ' ' + item.keys).toLowerCase();
        return terms.every(t => hay.includes(t));
      }});
      if (!matches.length) {{
        const empty = document.createElement('div');
        empty.className = 'search-item';
        empty.style.cursor = 'default';
        empty.innerHTML = '<span class="search-item-sub">No matching settings found.</span>';
        box.appendChild(empty);
      }} else {{
        matches.forEach(m => {{
          const row = document.createElement('div');
          row.className = 'search-item';
          row.innerHTML = '<div><div class="search-item-title"></div><div class="search-item-sub"></div></div><span class="search-item-tab"></span>';
          row.querySelector('.search-item-title').textContent = m.title;
          row.querySelector('.search-item-sub').textContent = m.sub;
          row.querySelector('.search-item-tab').textContent = m.tab === 'advanced' ? 'Advanced' : 'Basic';
          row.onclick = () => jumpToSetting(m.tab, m.card);
          box.appendChild(row);
        }});
      }}
      box.classList.add('open');
    }};
    input.addEventListener('input', render);
    input.addEventListener('focus', render);
    input.addEventListener('keydown', (e) => {{
      if (e.key === 'Escape') {{
        box.classList.remove('open');
        input.blur();
      }} else if (e.key === 'Enter') {{
        const first = box.querySelector('.search-item');
        if (first && first.onclick) first.onclick();
      }}
    }});
    document.addEventListener('click', (e) => {{
      if (!e.target.closest('.search-wrap')) box.classList.remove('open');
    }});
  }}

  function renderAccounts() {{
    const wrap = document.getElementById('accountsList');
    wrap.textContent = '';
    (accountsState.accounts || []).forEach(a => {{
      const chip = document.createElement('div');
      chip.className = 'theme-chip';
      if (a.id === accountsState.active_id) {{
        chip.style.borderColor = 'var(--accent)';
        chip.style.boxShadow = '0 0 0 1px var(--accent)';
      }}
      chip.textContent = a.icon + ' ' + a.name + (a.id === accountsState.active_id ? ' (Active)' : '');
      chip.onclick = () => window.ipc.postMessage(JSON.stringify({{ cmd: 'switch_account', core: a.id }}));
      if (a.id !== 'personal') {{
        const del = document.createElement('span');
        del.textContent = ' ×';
        del.style.marginLeft = '6px';
        del.style.opacity = '0.7';
        del.onclick = (e) => {{
          e.stopPropagation();
          window.ipc.postMessage(JSON.stringify({{ cmd: 'delete_account', core: a.id }}));
        }};
        chip.appendChild(del);
      }}
      wrap.appendChild(chip);
    }});
  }}


  function createAccount() {{
    const name = document.getElementById('newAccName').value.trim();
    const icon = document.getElementById('newAccIcon').value.trim() || '⭐';
    if (!name) return;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'create_account', title: name, core: icon }}));
  }}

  function kiroLuminance(hex) {{
    const h = (hex || '').replace('#', '').trim();
    if (h.length !== 3 && h.length !== 6) return 0.1;
    const full = h.length === 3 ? h[0]+h[0]+h[1]+h[1]+h[2]+h[2] : h;
    const r = parseInt(full.slice(0,2), 16) / 255;
    const g = parseInt(full.slice(2,4), 16) / 255;
    const b = parseInt(full.slice(4,6), 16) / 255;
    const f = c => c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
  }}

  function syncSafeAccentText(accent, bg) {{
    const bgLum = kiroLuminance(bg || '#141418');
    const accLum = kiroLuminance(accent || '#D4AF37');
    let safe = accent || '#D4AF37';
    if (bgLum < 0.4 && accLum < 0.22) safe = '#F3F4F6';
    else if (bgLum >= 0.4 && accLum > 0.65) safe = '#111827';
    document.documentElement.style.setProperty('--accent-text', safe);
  }}

  function syncThemeChips() {{
    const p = (cfg.theme && cfg.theme.preset) || '';
    document.querySelectorAll('[data-preset-chip]').forEach(el => {{
      el.classList.toggle('active', el.dataset.presetChip === p);
    }});
    const sd = document.getElementById('smartDarkMode');
    const isDarkSite = sd ? sd.checked : (cfg.smart_dark_mode !== false);
    const dChip = document.getElementById('siteDarkChip');
    const lChip = document.getElementById('siteLightChip');
    if (dChip) dChip.classList.toggle('active', isDarkSite);
    if (lChip) lChip.classList.toggle('active', !isDarkSite);
  }}

  function setWebsiteDarkMode(enabled) {{
    cfg.smart_dark_mode = !!enabled;
    const sd = document.getElementById('smartDarkMode');
    if (sd) sd.checked = !!enabled;
    syncThemeChips();
    save();
  }}

  function applyPreset(preset, accent, bg, surface, text, muted, clearChromeBg = false) {{
    cfg.theme = {{ preset, accent_color: accent, bg_color: bg, surface_color: surface, text_color: text, muted_color: muted }};
    if (clearChromeBg) {{
      cfg.chrome_bg_color = '';
      const cb = document.getElementById('chromeBgColor');
      if (cb) cb.value = bg;
    }}
    document.body.dataset.preset = preset;
    document.documentElement.style.setProperty('--accent', accent);
    document.documentElement.style.setProperty('--bg', bg);
    document.documentElement.style.setProperty('--surface', surface);
    document.documentElement.style.setProperty('--text', text);
    document.documentElement.style.setProperty('--muted', muted);
    syncSafeAccentText(accent, bg);
    document.getElementById('accentPicker').value = accent;
    document.getElementById('bgPicker').value = bg;
    document.getElementById('surfacePicker').value = surface;
    document.getElementById('textPicker').value = text;
    syncAccentSwatches(accent);
    syncThemeChips();
    save();
  }}

  function syncAccentSwatches(col) {{
    const low = (col || '').toLowerCase();
    const bp = document.getElementById('basicAccentPicker');
    if (bp && col) bp.value = col;
    document.querySelectorAll('.color-swatch').forEach(el => {{
      el.classList.toggle('active', (el.dataset.color || '').toLowerCase() === low);
    }});
  }}

  function setAccentColor(col) {{
    if (!col) return;
    cfg.theme.accent_color = col;
    document.documentElement.style.setProperty('--accent', col);
    syncSafeAccentText(col, cfg.theme.bg_color);
    document.getElementById('accentPicker').value = col;
    syncAccentSwatches(col);
    save();
  }}

  function updateColors() {{
    applyPreset(
      'custom',
      document.getElementById('accentPicker').value,
      document.getElementById('bgPicker').value,
      document.getElementById('surfacePicker').value,
      document.getElementById('textPicker').value,
      cfg.theme.muted_color,
      false
    );
  }}

  function applyAnimSpeed(spd) {{
    const s = Number(spd);
    const val = isNaN(s) ? 1 : (s <= 0 ? 0 : s);
    document.documentElement.style.setProperty('--anim-scale', String(val));
    document.body.classList.toggle('no-anim', val <= 0);
  }}
  window.updateKiroAnim = applyAnimSpeed;

  function saveLayout() {{
    cfg.tab_position = document.getElementById('tabPosition').value;
    cfg.tab_style = document.getElementById('tabStyle').value;
    cfg.ui_scale = parseFloat(document.getElementById('uiScale').value) || 1.0;
    const rawSpd = parseFloat(document.getElementById('animationSpeed').value);
    cfg.animation_speed = isNaN(rawSpd) ? 1.0 : rawSpd;
    applyAnimSpeed(cfg.animation_speed);
    cfg.show_bookmarks_bar = document.getElementById('showBookmarksBar').checked;
    const _spb = document.getElementById('showPrivateBtn'); if (_spb) cfg.show_private_btn = _spb.checked;
    const _shb = document.getElementById('showHistoryBtn'); if (_shb) cfg.show_history_btn = _shb.checked;
    cfg.invert_scroll = document.getElementById('invertScroll').checked;
    cfg.trackpad_gestures = document.getElementById('trackpadGestures').checked;
    const _hdr = document.getElementById('hdrPreferred'); if (_hdr) cfg.hdr_preferred = _hdr.checked;
    const hEn = document.getElementById('scrollHapticsEnabled');
    if (hEn) cfg.scroll_haptics_enabled = hEn.checked;
    const hPat = document.getElementById('scrollHapticsPattern');
    if (hPat) cfg.scroll_haptics_pattern = hPat.value;
    const hStr = document.getElementById('scrollHapticsStrength');
    if (hStr) cfg.scroll_haptics_strength = Math.min(5, Math.max(1, parseInt(hStr.value, 10) || 3));
    const hStep = document.getElementById('scrollHapticsStep');
    if (hStep) cfg.scroll_haptics_step = parseInt(hStep.value, 10) || 48;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', config: cfg }}));
  }}

  function saveCustomCss() {{
    cfg.custom_css = document.getElementById('customCss').value;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', config: cfg }}));
  }}

  function applyWinSize(val) {{
    const row = document.getElementById('customWinSizeRow');
    if (val === 'custom') {{
      if (row) row.style.display = 'flex';
      const wIn = document.getElementById('customWinW');
      const hIn = document.getElementById('customWinH');
      if (wIn) wIn.value = Math.round(cfg.window_width || 1280);
      if (hIn) hIn.value = Math.round(cfg.window_height || 820);
      return;
    }}
    if (row) row.style.display = 'none';
    if (val === 'fullscreen') {{
      window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', id: 2, config: cfg }}));
      return;
    }}
    const [w, h] = val.split('x').map(Number);
    cfg.window_width = Math.max(640, w || 1280);
    cfg.window_height = Math.max(480, h || 820);
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', id: 1, config: cfg }}));
  }}

  function applyCustomWinSize() {{
    const wIn = document.getElementById('customWinW');
    const hIn = document.getElementById('customWinH');
    const w = Math.max(640, Math.min(7680, parseInt(wIn && wIn.value, 10) || 1280));
    const h = Math.max(480, Math.min(4320, parseInt(hIn && hIn.value, 10) || 820));
    cfg.window_width = w;
    cfg.window_height = h;
    if (wIn) wIn.value = w;
    if (hIn) hIn.value = h;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', id: 1, config: cfg }}));
  }}

  function resetDefaultSize() {{
    const row = document.getElementById('customWinSizeRow');
    if (row) row.style.display = 'none';
    cfg.tab_position = 'top';
    cfg.tab_style = 'rounded';
    cfg.ui_scale = 1.0;
    cfg.animation_speed = 1.0;
    cfg.window_width = 1280;
    cfg.window_height = 820;
    cfg.show_bookmarks_bar = true;
    cfg.show_private_btn = true;
    cfg.show_history_btn = true;
    init();
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', id: 1, config: cfg }}));
  }}

  function saveHomeUrl() {{
    let u = document.getElementById('homeUrlInput').value.trim();
    if (!u) u = 'kiro://newtab';
    if (u !== 'kiro://newtab' && !u.startsWith('http://') && !u.startsWith('https://') && !u.startsWith('kiro://')) {{
      u = 'https://' + u;
    }}
    cfg.home_url = u;
    document.getElementById('homeUrlInput').value = u;
    save();
    document.getElementById('homeStatus').textContent = 'Home screen updated to ' + u;
  }}

  function resetHomeUrl() {{
    cfg.home_url = 'kiro://newtab';
    document.getElementById('homeUrlInput').value = 'kiro://newtab';
    save();
    document.getElementById('homeStatus').textContent = 'Reset to Kiro Start Screen.';
  }}

  function saveChromeBgColor() {{
    cfg.chrome_bg_color = document.getElementById('chromeBgColor').value;
    save();
    document.getElementById('chromeBgStatus').textContent = 'Toolbar background color updated.';
  }}

  function resetChromeBgColor() {{
    cfg.chrome_bg_color = '';
    document.getElementById('chromeBgColor').value = '#141822';
    save();
    document.getElementById('chromeBgStatus').textContent = 'Toolbar color reset to default.';
  }}

  function saveChromeBgUrl() {{
    const val = document.getElementById('chromeBgImageUrl').value.trim();
    if (val === '(Uploaded local image / GIF)') return;
    cfg.chrome_bg_image = val;
    save();
    document.getElementById('chromeBgStatus').textContent = val ? 'Toolbar image/GIF applied!' : 'Toolbar image cleared.';
  }}

  function uploadChromeBgFile(input) {{
    const file = input.files && input.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {{
      cfg.chrome_bg_image = String(reader.result || '');
      document.getElementById('chromeBgImageUrl').value = '(Uploaded: ' + file.name + ')';
      save();
      document.getElementById('chromeBgStatus').textContent = 'Applied ' + file.name + ' to toolbar!';
    }};
    reader.readAsDataURL(file);
  }}

  function clearChromeBg() {{
    cfg.chrome_bg_color = '';
    cfg.chrome_bg_image = '';
    document.getElementById('chromeBgColor').value = '#141822';
    document.getElementById('chromeBgImageUrl').value = '';
    save();
    document.getElementById('chromeBgStatus').textContent = 'Toolbar background cleared.';
  }}

  function save() {{
    cfg.adblock_enabled = document.getElementById('adblock').checked;
    cfg.block_popups = document.getElementById('blockPopups').checked;
    cfg.strip_trackers = document.getElementById('stripTrackers').checked;
    cfg.https_only = document.getElementById('httpsOnly').checked;
    cfg.strict_privacy = document.getElementById('strictPrivacy').checked;
    cfg.private_by_default = document.getElementById('privateDefault').checked;
    const _seSel = document.getElementById('searchEngine');
    if (_seSel) {{
      if (_seSel.value === '__custom__') {{
        const _csInp = document.getElementById('customSearchUrl');
        const _csVal = _csInp ? _csInp.value.trim() : '';
        if (/^https?:\/\//i.test(_csVal) && !_csVal.includes(' ')) {{
          cfg.search_engine = _csVal;
        }}
      }} else if (_seSel.value) {{
        cfg.search_engine = _seSel.value;
      }}
    }}
    cfg.download_mode = document.getElementById('downloadMode').value;
    cfg.download_program = document.getElementById('downloadProgram').value.trim();
    cfg.invert_scroll = document.getElementById('invertScroll').checked;
    cfg.trackpad_gestures = document.getElementById('trackpadGestures').checked;
    const _hdr = document.getElementById('hdrPreferred'); if (_hdr) cfg.hdr_preferred = _hdr.checked;
    const hEn = document.getElementById('scrollHapticsEnabled');
    if (hEn) cfg.scroll_haptics_enabled = hEn.checked;
    const hhEn = document.getElementById('hoverHapticsEnabled');
    if (hhEn) cfg.hover_haptics_enabled = hhEn.checked;
    const zhEn = document.getElementById('zoomHapticsEnabled');
    if (zhEn) cfg.zoom_haptics_enabled = zhEn.checked;
    const hPat = document.getElementById('scrollHapticsPattern');
    if (hPat) cfg.scroll_haptics_pattern = hPat.value;
    const hStr = document.getElementById('scrollHapticsStrength');
    if (hStr) cfg.scroll_haptics_strength = Math.min(5, Math.max(1, parseInt(hStr.value, 10) || 3));
    const hStep = document.getElementById('scrollHapticsStep');
    if (hStep) cfg.scroll_haptics_step = parseInt(hStep.value, 10) || 48;
    cfg.efficiency_mode = document.getElementById('efficiencyMode').value;
    cfg.auto_sleep_tabs = document.getElementById('autoSleepTabs').checked;
    cfg.adaptive_refresh_rate = document.getElementById('adaptiveRefreshRate').checked;
    cfg.smart_dark_mode = document.getElementById('smartDarkMode').checked;
    cfg.password_manager = document.getElementById('passwordManager').value;
    const bioElS = document.getElementById('biometricUnlock');
    if (bioElS) cfg.biometric_unlock = bioElS.checked;
    const reqMasterS = document.getElementById('requireMasterOnRestart');
    if (reqMasterS) cfg.require_master_on_restart = reqMasterS.checked;
    cfg.keepassxc_db_path = document.getElementById('keepassxcDbPath').value.trim();
    cfg.custom_pw_cmd = document.getElementById('customPwCmd').value.trim();
    const dm = document.getElementById('defaultMic'); if (dm) cfg.default_mic = dm.value.trim();
    const dc = document.getElementById('defaultCam'); if (dc) cfg.default_cam = dc.value.trim();
    const ds = document.getElementById('defaultSpeaker'); if (ds) cfg.default_speaker = ds.value.trim();
    window.ipc.postMessage(JSON.stringify({{ cmd: 'save_config', config: cfg }}));
  }}

  function renderMediaPerms() {{
    const wrap = document.getElementById('mediaPermList');
    if (!wrap) return;
    wrap.textContent = '';
    const map = cfg.site_media_permissions || {{}};
    const entries = Object.entries(map);
    if (!entries.length) {{
      const empty = document.createElement('div');
      empty.style.cssText = 'font-size:12px;color:var(--muted);';
      empty.textContent = 'No saved site permissions yet. Websites will ask when they need camera or microphone access.';
      wrap.appendChild(empty);
      return;
    }}
    entries.forEach(([host, perm]) => {{
      const row = document.createElement('div');
      row.style.cssText = 'display:flex;align-items:center;justify-content:space-between;padding:6px 10px;border-radius:8px;background:rgba(128,128,140,0.10);font-size:12.5px;';
      const lbl = document.createElement('span');
      lbl.textContent = host + ' — ' + (perm === 'allow' ? 'Allowed' : 'Blocked');
      const del = document.createElement('button');
      del.className = 'btn';
      del.style.cssText = 'padding:3px 8px;font-size:11px;';
      del.textContent = 'Remove';
      del.onclick = () => {{ delete cfg.site_media_permissions[host]; save(); renderMediaPerms(); }};
      row.appendChild(lbl); row.appendChild(del);
      wrap.appendChild(row);
    }});
  }}

  function renderPwBadges() {{
    const wrap = document.getElementById('pwDetectBadges');
    if (!wrap) return;
    wrap.textContent = '';
    const mk = (text, ok) => {{
      const b = document.createElement('span');
      b.className = 'tier-badge ' + (ok ? 'tier-high' : 'tier-mid');
      b.textContent = text;
      return b;
    }};
    const vState = !pwStatusInfo.vault_encrypted
      ? 'Kiro Vault: Set Master Password'
      : (pwStatusInfo.vault_unlocked ? ('Kiro Vault: Encrypted & Unlocked (' + (pwStatusInfo.vault_count || 0) + ')') : 'Kiro Vault: Encrypted & Locked');
    wrap.appendChild(mk(vState, !!(pwStatusInfo.vault_encrypted && pwStatusInfo.vault_unlocked)));
    wrap.appendChild(mk(pwStatusInfo.biometric_label || 'Biometrics', !!pwStatusInfo.biometric_available));
    const apps = pwStatusInfo.installed_apps || [];
    const foundApps = apps.filter(a => a.installed);
    if (foundApps.length > 0) {{
      foundApps.forEach(a => wrap.appendChild(mk('Detected: ' + a.name + ' ✓', true)));
    }} else {{
      wrap.appendChild(mk('No external password apps detected', false));
    }}
  }}

  function syncPwFields() {{
    const mode = document.getElementById('passwordManager').value;
    const isPlugInApp = ['keepassxc', 'bitwarden', '1password', 'protonpass', 'apple_passwords'].includes(mode);
    const kvWrap = document.getElementById('kiroVaultWrap');
    if (kvWrap) kvWrap.style.display = mode === 'kiro' ? 'flex' : 'none';
    const kvBtn = document.getElementById('kiroVaultUnlockBtn');
    if (kvBtn) kvBtn.textContent = pwStatusInfo.vault_encrypted ? (pwStatusInfo.vault_unlocked ? 'Unlocked ✓' : 'Unlock Vault') : 'Set Master Password';
    const kvLock = document.getElementById('kiroVaultLockBtn');
    if (kvLock) kvLock.style.display = (pwStatusInfo.vault_encrypted && pwStatusInfo.vault_unlocked) ? '' : 'none';
    document.getElementById('keepassxcWrap').style.display = mode === 'keepassxc' ? 'flex' : 'none';
    document.getElementById('customPwWrap').style.display = mode === 'custom' ? 'flex' : 'none';
    const btn = document.getElementById('pwSaveBtn');
    if (btn) {{
      btn.style.display = (mode === 'kiro' || mode === 'keepassxc') ? '' : 'none';
      btn.textContent = mode === 'keepassxc' ? 'Save to KeePassXC' : 'Save to Kiro Vault';
    }}
    const authBtn = document.getElementById('pwAuthBtn');
    if (authBtn) {{
      authBtn.style.display = isPlugInApp ? '' : 'none';
      const labels = {{
        keepassxc: 'Authenticate in KeePassXC',
        bitwarden: 'Authenticate in Bitwarden',
        '1password': 'Authenticate in 1Password',
        protonpass: 'Authenticate in Proton Pass',
        apple_passwords: 'Authenticate in Apple Passwords'
      }};
      authBtn.textContent = labels[mode] || 'Authenticate (Open App)';
    }}
  }}

  function unlockKiroVault() {{
    const inp = document.getElementById('kiroMasterPw');
    const mp = inp ? inp.value : '';
    if (!mp) {{
      const st = document.getElementById('pwStatus');
      if (st) st.textContent = 'Enter your master password first.';
      return;
    }}
    window.ipc.postMessage(JSON.stringify({{ cmd: 'unlock_kiro_vault', core: mp }}));
    if (inp) inp.value = '';
  }}

  function lockKiroVault() {{
    window.ipc.postMessage(JSON.stringify({{ cmd: 'lock_kiro_vault' }}));
  }}

  function importKiroVault() {{
    const st = document.getElementById('pwStatus');
    if (st) st.textContent = 'Opening file picker for import…';
    const vs = document.getElementById('vwStatus');
    if (vs) vs.textContent = 'Opening file picker for import…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'import_kiro_vault' }}));
  }}

  function exportKiroVault(fmt) {{
    const st = document.getElementById('pwStatus');
    if (st) st.textContent = 'Opening save dialog (master password required)…';
    const vs = document.getElementById('vwStatus');
    if (vs) vs.textContent = 'Opening save dialog (master password required)…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'export_kiro_vault', url: fmt || 'csv' }}));
  }}

  function openVaultWizard() {{
    const m = document.getElementById('vaultWizardModal');
    if (!m) return;
    const bio = document.getElementById('vwBio');
    const req = document.getElementById('vwReqRestart');
    if (bio) bio.checked = cfg.biometric_unlock !== false;
    if (req) req.checked = cfg.require_master_on_restart !== false;
    const vs = document.getElementById('vwStatus');
    if (vs) vs.textContent = '';
    m.style.display = 'flex';
    vwGo(pwStatusInfo.vault_unlocked ? 2 : 1);
  }}

  function closeVaultWizard() {{
    const m = document.getElementById('vaultWizardModal');
    if (m) m.style.display = 'none';
  }}

  function vwGo(step) {{
    for (let i = 1; i <= 4; i++) {{
      const s = document.getElementById('vwStep' + i);
      const d = document.getElementById('vwDot' + i);
      if (s) s.style.display = (i === step) ? 'block' : 'none';
      if (d) d.className = 'tier-badge ' + (i === step ? 'tier-high' : 'tier-mid');
    }}
    if (step === 4) {{
      const sum = document.getElementById('vwSummaryText');
      if (sum) sum.textContent = 'Kiro Vault is ' + (pwStatusInfo.vault_encrypted ? 'encrypted (AES-256-GCM + Argon2id)' : 'ready') + ' with ' + (pwStatusInfo.vault_count || 0) + ' saved login(s).';
    }}
  }}

  function vwUnlockOrCreate() {{
    const inp = document.getElementById('vwMasterPw');
    const mp = inp ? inp.value : '';
    const vs = document.getElementById('vwStatus');
    if (!mp) {{
      if (vs) vs.textContent = 'Enter a master password (at least 4 characters).';
      return;
    }}
    if (vs) vs.textContent = 'Unlocking encrypted vault…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'unlock_kiro_vault', core: mp }}));
    if (inp) inp.value = '';
    window.__vwAdvanceOnUnlock = true;
  }}

  function vwSaveBioAndNext() {{
    const bio = document.getElementById('vwBio');
    const req = document.getElementById('vwReqRestart');
    const bEl = document.getElementById('biometricUnlock');
    const rEl = document.getElementById('requireMasterOnRestart');
    if (bio && bEl) bEl.checked = bio.checked;
    if (req && rEl) rEl.checked = req.checked;
    save();
    vwGo(3);
  }}

  window.onVaultStateChanged = function(encrypted, unlocked, count) {{
    pwStatusInfo.vault_encrypted = !!encrypted;
    pwStatusInfo.vault_unlocked = !!unlocked;
    pwStatusInfo.vault_count = count || 0;
    renderPwBadges();
    syncPwFields();
    if (window.__vwAdvanceOnUnlock && unlocked) {{
      window.__vwAdvanceOnUnlock = false;
      vwGo(2);
    }}
  }};

  function rescanPasswordManagers() {{
    const st = document.getElementById('pwStatus');
    if (st) st.textContent = 'Scanning this device for password managers & biometrics…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'rescan_password_managers' }}));
  }}

  window.onPwStatusRefreshed = function(info) {{
    if (!info) return;
    pwStatusInfo = info;
    renderPwBadges();
    syncPwFields();
    const st = document.getElementById('pwStatus');
    if (st) st.textContent = 'Updated live device status.';
  }};

  function renderDlBadges() {{
    const wrap = document.getElementById('dlDetectBadges');
    if (!wrap) return;
    wrap.textContent = '';
    const apps = dlAppsInfo || [];
    if (!apps.length) {{
      const b = document.createElement('span');
      b.className = 'tier-badge tier-mid';
      b.textContent = 'No download managers detected — click Browse… to pick one';
      wrap.appendChild(b);
      return;
    }}
    apps.forEach(a => {{
      const b = document.createElement('span');
      const isSelected = (cfg.download_program || '').trim() === a.path || (cfg.download_program || '').trim().toLowerCase() === a.name.toLowerCase();
      b.className = 'tier-badge ' + (isSelected ? 'tier-high' : 'tier-mid');
      b.style.cursor = 'pointer';
      b.title = 'Click to use ' + a.name + ' (' + a.path + ')';
      b.textContent = 'Detected: ' + a.name + (isSelected ? ' (Selected)' : ' ✓');
      b.onclick = () => {{
        document.getElementById('downloadProgram').value = a.path;
        document.getElementById('downloadMode').value = 'custom';
        save();
        renderDlBadges();
        const ds = document.getElementById('dlStatus');
        if (ds) ds.textContent = 'Routing downloads to ' + a.name + ' (' + a.path + ').';
      }};
      wrap.appendChild(b);
    }});
  }}

  function rescanDownloadManagers() {{
    const ds = document.getElementById('dlStatus');
    if (ds) ds.textContent = 'Scanning installed download managers…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'rescan_download_managers' }}));
  }}

  window.onDlAppsRefreshed = function(list) {{
    dlAppsInfo = Array.isArray(list) ? list : [];
    renderDlBadges();
    const ds = document.getElementById('dlStatus');
    if (ds) ds.textContent = dlAppsInfo.length ? ('Found ' + dlAppsInfo.length + ' download manager(s). Click one to use it.') : 'No download managers found in standard folders. Click Browse… to select one.';
  }};

  function browseDownloadManager() {{
    const ds = document.getElementById('dlStatus');
    if (ds) ds.textContent = 'Opening file picker…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'browse_download_manager' }}));
  }}

  window.onDownloadManagerPicked = function(path) {{
    const ds = document.getElementById('dlStatus');
    if (!path) {{
      if (ds) ds.textContent = '';
      return;
    }}
    document.getElementById('downloadProgram').value = path;
    document.getElementById('downloadMode').value = 'custom';
    save();
    renderDlBadges();
    if (ds) ds.textContent = 'Downloads will route to: ' + path;
  }};

  function openPwManagerApp() {{
    save();
    const st = document.getElementById('pwStatus');
    if (st) st.textContent = 'Opening password manager app to authenticate…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'open_password_manager' }}));
  }}

  function onPwManagerChange() {{
    syncPwFields();
    save();
  }}

  window.updateEfficiencyStats = function(st) {{
    if (!st) return;
    const cpu = document.getElementById('statCpu');
    const ram = document.getElementById('statRam');
    const pwr = document.getElementById('statPower');
    const tabs = document.getElementById('statTabs');
    const eff = document.getElementById('statEffective');
    if (cpu) cpu.textContent = st.cpu_load_pct + '% (' + st.cpu_cores + ' cores)';
    if (ram) ram.textContent = st.ram_used_pct + '% of ' + st.ram_total_gb + ' GB';
    if (pwr) pwr.textContent = st.on_battery ? ('Battery ' + (st.battery_pct != null ? st.battery_pct + '%' : '')) : 'AC Power';
    if (tabs) tabs.textContent = st.active_tabs + ' awake · ' + st.sleeping_tabs + ' asleep';
    if (eff) eff.textContent = 'Active: ' + st.effective_mode + (st.sleep_timeout_secs > 0 ? (' · Sleeps idle tabs after ' + Math.round(st.sleep_timeout_secs / 60) + 'm') : ' · Auto-sleep off');
  }};

  function browseKeePassDb() {{
    const st = document.getElementById('pwStatus');
    if (st) st.textContent = 'Opening file browser…';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'browse_keepassxc_db' }}));
  }}

  window.onKeepassDbPicked = function(path) {{
    if (!path) {{
      const st = document.getElementById('pwStatus');
      if (st) st.textContent = '';
      return;
    }}
    const inp = document.getElementById('keepassxcDbPath');
    if (inp) inp.value = path;
    save();
    const st = document.getElementById('pwStatus');
    if (st) st.textContent = 'Selected database: ' + path;
  }};

  function testPwManager() {{
    save();
    document.getElementById('pwStatus').textContent = 'Checking connection & permissions...';
    window.ipc.postMessage(JSON.stringify({{ cmd: 'test_password_manager' }}));
  }}

  function testDownloader() {{
    save();
    window.ipc.postMessage(JSON.stringify({{ cmd: 'test_downloader' }}));
  }}

  function testHaptic() {{
    save();
    const patEl = document.getElementById('scrollHapticsPattern');
    const pat = patEl ? patEl.value : 'level_change';
    const strEl = document.getElementById('scrollHapticsStrength');
    const strg = strEl ? (parseInt(strEl.value, 10) || 3) : 3;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'test_haptic', url: pat, id: strg }}));
  }}

  window.onPrivacyResult = function(msg) {{
    const el = document.getElementById('privacyStatus');
    if (el) el.textContent = msg;
  }};

  function saveLogin() {{
    const domain = document.getElementById('pwDomain').value.trim();
    const user = document.getElementById('pwUser').value.trim();
    const pass = document.getElementById('pwPass').value;
    if (!domain || !user || !pass) {{
      document.getElementById('pwStatus').textContent = 'Enter website, username, and password.';
      return;
    }}
    window.ipc.postMessage(JSON.stringify({{ cmd: 'save_keychain_login', url: domain, title: user, core: pass }}));
  }}

  window.onKeychainResult = function(msg) {{
    const pw = document.getElementById('pwStatus');
    if (pw) pw.textContent = msg;
    const vs = document.getElementById('vwStatus');
    if (vs) vs.textContent = msg;
  }};

  window.updateKiroTheme = function(t) {{
    if (!t) return;
    cfg.theme = t;
    document.body.dataset.preset = t.preset || '';
    document.documentElement.style.setProperty('--accent', t.accent_color);
    document.documentElement.style.setProperty('--bg', t.bg_color);
    document.documentElement.style.setProperty('--surface', t.surface_color);
    document.documentElement.style.setProperty('--text', t.text_color);
    document.documentElement.style.setProperty('--muted', t.muted_color);
    document.getElementById('accentPicker').value = t.accent_color;
    syncAccentSwatches(t.accent_color);
    document.getElementById('bgPicker').value = t.bg_color;
    document.getElementById('surfacePicker').value = t.surface_color;
    document.getElementById('textPicker').value = t.text_color;
  }};

  init();

  let _micStream = null, _micRaf = 0, _micCtx = null;
  let _camStream = null;
  async function refreshMediaDevices() {{
    const micSel = document.getElementById('defaultMic');
    const camSel = document.getElementById('defaultCam');
    const spkSel = document.getElementById('defaultSpeaker');
    if (!navigator.mediaDevices || !navigator.mediaDevices.enumerateDevices) return;
    try {{
      const devs = await navigator.mediaDevices.enumerateDevices();
      const fill = (sel, kind, fallback) => {{
        if (!sel) return;
        const prev = sel.value || fallback || '';
        const items = devs.filter(d => d.kind === kind);
        sel.innerHTML = '';
        const def = document.createElement('option');
        def.value = '';
        def.textContent = kind === 'audioinput' ? 'System Default Microphone' : (kind === 'videoinput' ? 'System Default Camera' : 'System Default Output');
        sel.appendChild(def);
        items.forEach((d, idx) => {{
          const opt = document.createElement('option');
          opt.value = d.deviceId || d.label || ('device-' + idx);
          opt.textContent = d.label || (kind === 'audioinput' ? 'Microphone ' + (idx + 1) : (kind === 'videoinput' ? 'Camera ' + (idx + 1) : 'Speakers ' + (idx + 1)));
          sel.appendChild(opt);
        }});
        if (prev && Array.from(sel.options).some(o => o.value === prev)) sel.value = prev;
      }};
      fill(micSel, 'audioinput', cfg.default_mic);
      fill(camSel, 'videoinput', cfg.default_cam);
      fill(spkSel, 'audiooutput', cfg.default_speaker);
    }} catch (e) {{}}
  }}
  function testSpeakers() {{
    const st = document.getElementById('speakerStatus');
    try {{
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      const ctx = new AudioCtx();
      const now = ctx.currentTime;
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(523.25, now);
      osc.frequency.exponentialRampToValueAtTime(783.99, now + 0.16);
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.exponentialRampToValueAtTime(0.18, now + 0.03);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.42);
      osc.connect(gain); gain.connect(ctx.destination);
      osc.start(now); osc.stop(now + 0.45);
      if (st) st.textContent = 'Played test chime ✓';
      setTimeout(() => {{ ctx.close().catch(() => {{}}); if (st) st.textContent = 'Plays a soft test chime'; }}, 1500);
    }} catch (e) {{
      if (st) st.textContent = 'Could not play audio';
    }}
  }}
  async function toggleMicTest() {{
    const btn = document.getElementById('btnTestMic');
    const st = document.getElementById('micStatus');
    const wrap = document.getElementById('micMeterWrap');
    const bar = document.getElementById('micMeterBar');
    if (_micStream) {{
      cancelAnimationFrame(_micRaf);
      _micStream.getTracks().forEach(t => t.stop());
      _micStream = null;
      if (_micCtx) {{ _micCtx.close().catch(() => {{}}); _micCtx = null; }}
      if (wrap) wrap.style.display = 'none';
      if (bar) bar.style.width = '0%';
      if (btn) btn.textContent = 'Test Mic';
      if (st) st.textContent = 'Stopped';
      return;
    }}
    try {{
      const micId = (document.getElementById('defaultMic') || {{}}).value;
      const constraints = {{ audio: micId ? {{ deviceId: {{ exact: micId }} }} : true }};
      _micStream = await navigator.mediaDevices.getUserMedia(constraints);
      refreshMediaDevices();
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      _micCtx = new AudioCtx();
      const srcNode = _micCtx.createMediaStreamSource(_micStream);
      const analyser = _micCtx.createAnalyser();
      analyser.fftSize = 256;
      srcNode.connect(analyser);
      const data = new Uint8Array(analyser.frequencyBinCount);
      if (wrap) wrap.style.display = 'block';
      if (btn) btn.textContent = 'Stop Mic';
      if (st) st.textContent = 'Listening… speak into your mic';
      const loop = () => {{
        if (!_micStream) return;
        analyser.getByteFrequencyData(data);
        let sum = 0;
        for (let i = 0; i < data.length; i++) sum += data[i];
        const avg = sum / data.length;
        const pct = Math.min(100, Math.round((avg / 85) * 100));
        if (bar) bar.style.width = pct + '%';
        _micRaf = requestAnimationFrame(loop);
      }};
      loop();
    }} catch (e) {{
      if (st) st.textContent = 'Mic blocked — allow Kiro in System Settings → Privacy & Security → Microphone';
    }}
  }}
  async function toggleCamTest() {{
    const btn = document.getElementById('btnTestCam');
    const st = document.getElementById('camStatus');
    const wrap = document.getElementById('camPreviewWrap');
    const vid = document.getElementById('camPreviewVideo');
    if (_camStream) {{
      _camStream.getTracks().forEach(t => t.stop());
      _camStream = null;
      if (vid) vid.srcObject = null;
      if (wrap) wrap.style.display = 'none';
      if (btn) btn.textContent = 'Test Camera';
      if (st) st.textContent = 'Stopped';
      return;
    }}
    try {{
      const camId = (document.getElementById('defaultCam') || {{}}).value;
      const constraints = {{ video: camId ? {{ deviceId: {{ exact: camId }} }} : true }};
      _camStream = await navigator.mediaDevices.getUserMedia(constraints);
      refreshMediaDevices();
      if (vid) vid.srcObject = _camStream;
      if (wrap) wrap.style.display = 'block';
      if (btn) btn.textContent = 'Stop Camera';
      if (st) st.textContent = 'Camera active';
    }} catch (e) {{
      if (st) st.textContent = 'Camera blocked — allow Kiro in System Settings → Privacy & Security → Camera';
    }}
  }}
  if (navigator.mediaDevices && navigator.mediaDevices.addEventListener) {{
    navigator.mediaDevices.addEventListener('devicechange', refreshMediaDevices);
  }}
  setTimeout(refreshMediaDevices, 120);

  function ensureCustomSearchOption(sel) {{
    if (!sel) return null;
    let opt = Array.from(sel.options).find(o => o.value === '__custom__');
    if (!opt) {{
      opt = document.createElement('option');
      opt.value = '__custom__';
      opt.textContent = 'Custom Search Engine';
      sel.appendChild(opt);
    }}
    return opt;
  }}
  function syncCustomSearchInput() {{
    const sel = document.getElementById('searchEngine');
    const inp = document.getElementById('customSearchUrl');
    const st = document.getElementById('customSearchStatus');
    if (!sel) return;
    const cur = (cfg.search_engine || '').trim();
    const hasMatch = Array.from(sel.options).some(o => o.value !== '__custom__' && o.value === cur);
    if (cur && !hasMatch) {{
      ensureCustomSearchOption(sel);
      sel.value = '__custom__';
      if (inp) inp.value = cur;
      if (st) st.textContent = 'Active: using your custom search URL.';
    }} else if (hasMatch) {{
      sel.value = cur;
    }}
  }}
  function onSearchSelectChange() {{
    const sel = document.getElementById('searchEngine');
    const inp = document.getElementById('customSearchUrl');
    const st = document.getElementById('customSearchStatus');
    if (sel && sel.value === '__custom__') {{
      if (inp) inp.focus();
      if (st) st.textContent = 'Paste your custom URL below and click Use Custom.';
      return;
    }}
    if (st) st.textContent = '';
    save();
  }}
  function normalizeCustomSearch(raw) {{
    const v = (raw || '').trim();
    if (!v) return {{ ok: false, msg: 'Enter a search URL starting with https:// or http://.' }};
    if (!/^https?:\/\//i.test(v)) return {{ ok: false, msg: 'URL must start with https:// or http://.' }};
    if (v.includes(' ') || v.includes('\n')) return {{ ok: false, msg: 'Remove spaces from the URL.' }};
    return {{ ok: true, url: v }};
  }}
  function applyCustomSearch() {{
    const sel = document.getElementById('searchEngine');
    const inp = document.getElementById('customSearchUrl');
    const st = document.getElementById('customSearchStatus');
    const res = normalizeCustomSearch(inp ? inp.value : '');
    if (!res.ok) {{
      if (st) st.textContent = res.msg;
      return;
    }}
    cfg.search_engine = res.url;
    ensureCustomSearchOption(sel);
    if (sel) sel.value = '__custom__';
    send('save_config', {{ config: cfg }});
    if (st) st.textContent = 'Saved! Address bar searches now use your custom URL.';
  }}
  function testCustomSearch() {{
    const inp = document.getElementById('customSearchUrl');
    const st = document.getElementById('customSearchStatus');
    const res = normalizeCustomSearch((inp && inp.value.trim()) ? inp.value : (cfg.search_engine || ''));
    if (!res.ok) {{
      if (st) st.textContent = res.msg;
      return;
    }}
    const testUrl = res.url.includes('{{query}}') ? res.url.replace('{{query}}', 'kiro+browser') : (res.url + 'kiro+browser');
    send('new_tab', {{ url: testUrl }});
    if (st) st.textContent = 'Opened a test search tab to verify it works.';
  }}
  setTimeout(syncCustomSearchInput, 60);
</script>
</body>
</html>"##,
        accent = cfg.theme.accent_color,
        bg = cfg.theme.bg_color,
        surface = cfg.theme.surface_color,
        text = cfg.theme.text_color,
        muted = cfg.theme.muted_color,
        preset = cfg.theme.preset,
        anim_scale = anim_scale,
        anim_body_class = anim_body_class,
        mac_disabled_attr = mac_disabled_attr,
        mac_card_opacity = mac_card_opacity,
        mac_status_note = mac_status_note,
        version = env!("CARGO_PKG_VERSION").strip_suffix(".0").unwrap_or(env!("CARGO_PKG_VERSION")),
        search_options = SEARCH_TIERS_OPTIONS,
        ext_path = ext_path,
        cfg_json = cfg_json,
        accounts_json = accounts_json,
        pw_status_json = pw_status_json,
        dl_apps_json = dl_apps_json,
        apple_pw_option = apple_pw_option
    )
}
