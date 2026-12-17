use crate::config::{extensions_dir, load_accounts_state, KiroConfig};
use crate::passwords::detect_password_managers;
use crate::ui::{KIRO_LOGO_SVG, SEARCH_TIERS_OPTIONS};

pub fn render_settings_html(cfg: &KiroConfig) -> String {
    let cfg_json = serde_json::to_string(cfg).unwrap_or_else(|_| "{}".to_string());
    let accounts_json = serde_json::to_string(&load_accounts_state()).unwrap_or_else(|_| "{}".to_string());
    let pw_status_json = serde_json::to_string(&detect_password_managers()).unwrap_or_else(|_| "{}".to_string());
    let ext_path = extensions_dir().display().to_string();
    let anim_scale = if cfg.animation_speed <= 0.0 { 0.0 } else { cfg.animation_speed };
    let anim_body_class = if cfg.animation_speed <= 0.0 { "no-anim" } else { "" };
    let mac_haptics_display = if cfg!(target_os = "macos") { "block" } else { "none" };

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
  body.no-anim *, body.no-anim *::before, body.no-anim *::after {{ transition-duration: 0s !important; animation-duration: 0s !important; }}
  @keyframes paneFadeIn {{
    from {{ opacity: 0; transform: translateY(8px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    background:
      radial-gradient(640px circle at 16% 12%, rgba(212,175,55,0.14), transparent 62%),
      radial-gradient(680px circle at 86% 84%, rgba(86,136,255,0.13), transparent 64%),
      var(--bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", sans-serif;
    min-height: 100vh;
  }}
  .topbar {{ display: flex; align-items: center; justify-content: space-between; margin-bottom: 24px; gap: 16px; flex-wrap: wrap; }}
  .topbar-title {{ display: flex; align-items: center; gap: 10px; font-size: 20px; font-weight: 600; }}
  .nav-pills {{ display: flex; gap: 8px; }}
  .search-wrap {{ position: relative; flex: 1; min-width: 190px; max-width: 300px; }}
  .search-icon {{ position: absolute; left: 11px; top: 50%; transform: translateY(-50%); font-size: 13px; opacity: 0.65; pointer-events: none; }}
  .settings-search {{
    width: 100%; padding: 8px 12px 8px 32px; border-radius: 20px;
    border: 1px solid rgba(255,255,255,0.22); background: rgba(255,255,255,0.07);
    color: var(--text); font-size: 12.5px; outline: none;
    backdrop-filter: blur(18px); -webkit-backdrop-filter: blur(18px);
    transition: border-color calc(0.18s * var(--anim-scale)) ease, background calc(0.18s * var(--anim-scale)) ease, box-shadow calc(0.18s * var(--anim-scale)) ease;
  }}
  .settings-search::placeholder {{ color: var(--muted); }}
  .settings-search:focus {{ border-color: var(--accent); background: rgba(255,255,255,0.11); box-shadow: 0 0 0 2px rgba(212,175,55,0.22); }}
  .search-results {{
    display: none; position: absolute; top: calc(100% + 6px); left: 0; right: 0;
    background: rgba(24,24,30,0.94); border: 1px solid rgba(255,255,255,0.22);
    border-radius: 14px; padding: 6px; z-index: 9999;
    backdrop-filter: blur(28px) saturate(180%); -webkit-backdrop-filter: blur(28px) saturate(180%);
    box-shadow: 0 18px 42px rgba(0,0,0,0.55); max-height: 310px; overflow-y: auto;
  }}
  .search-results.open {{ display: block; }}
  .search-item {{
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 8px 10px; border-radius: 9px; cursor: pointer; font-size: 12.5px;
    transition: background calc(0.12s * var(--anim-scale)) ease;
  }}
  .search-item:hover {{ background: rgba(255,255,255,0.12); }}
  .search-item-title {{ font-weight: 600; color: var(--text); }}
  .search-item-sub {{ font-size: 11px; color: var(--muted); }}
  .search-item-tab {{ font-size: 10.5px; padding: 2px 7px; border-radius: 8px; background: rgba(255,255,255,0.10); color: var(--accent); white-space: nowrap; }}
  @keyframes cardFlash {{
    0% {{ box-shadow: 0 0 0 0 var(--accent), 0 12px 30px rgba(0,0,0,0.28); border-color: var(--accent); }}
    40% {{ box-shadow: 0 0 0 3px var(--accent), 0 0 28px rgba(212,175,55,0.35); border-color: var(--accent); }}
    100% {{ box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.30), inset 0 -1px 0 rgba(0,0,0,0.22), 0 12px 30px rgba(0,0,0,0.28); border-color: rgba(255,255,255,0.24); }}
  }}
  .card.card-highlight {{ animation: cardFlash 1.4s ease-out; }}
  .nav-item {{ padding: 8px 16px; border-radius: 20px; font-size: 13px; color: var(--text); cursor: pointer; border: 1px solid rgba(255,255,255,0.22); background: rgba(255,255,255,0.06); backdrop-filter: blur(18px); -webkit-backdrop-filter: blur(18px); transition: all calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1); }}
  .nav-item:hover {{ background: rgba(255,255,255,0.12); transform: translateY(-1px); }}
  .nav-item.active {{ background: var(--accent); color: #111; font-weight: 600; border-color: var(--accent); }}
  .main {{ margin: 0 auto; padding: 30px 28px 48px; max-width: 880px; }}
  .tab-pane {{ display: none; }}
  .tab-pane.active {{ display: block; animation: paneFadeIn calc(0.24s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1); }}
  .card {{ background: linear-gradient(155deg, rgba(255,255,255,0.12) 0%, rgba(255,255,255,0.03) 60%, rgba(255,255,255,0.06) 100%), var(--surface); border: 1px solid rgba(255,255,255,0.24); border-radius: 18px; padding: 18px 20px; margin-bottom: 18px; backdrop-filter: blur(30px) saturate(200%); -webkit-backdrop-filter: blur(30px) saturate(200%); box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.30), inset 0 -1px 0 rgba(0,0,0,0.22), 0 12px 30px rgba(0,0,0,0.28); }}
  body[data-preset="oled"] {{ background: #000000 !important; }}
  body[data-preset="oled"] .card {{ background: #000000 !important; border-color: rgba(255,255,255,0.16); box-shadow: none; backdrop-filter: none; -webkit-backdrop-filter: none; }}
  .card h2 {{ margin: 0 0 6px 0; font-size: 15px; }}
  .sub {{ margin: 0 0 14px 0; color: var(--muted); font-size: 12.5px; line-height: 1.45; }}
  .btn-row {{ display: flex; flex-wrap: wrap; gap: 8px; margin-top: 10px; }}
  .btn {{
    padding: 7px 12px; border-radius: 6px; border: 1px solid var(--accent);
    background: transparent; color: var(--accent); font-weight: 600; font-size: 12px; cursor: pointer;
  }}
  .btn:hover {{ background: rgba(128,128,140,0.12); }}
  .row {{ display: flex; align-items: center; justify-content: space-between; padding: 10px 0; border-bottom: 1px solid var(--border); gap: 12px; }}
  .row:last-child {{ border-bottom: none; }}
  .themes {{ display: flex; flex-wrap: wrap; gap: 8px; }}
  .theme-chip {{ padding: 7px 12px; border-radius: 8px; border: 1px solid var(--border); cursor: pointer; font-size: 12.5px; background: rgba(128,128,140,0.08); }}
  .color-swatches {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }}
  .color-swatch {{
    width: 24px; height: 24px; border-radius: 50%; cursor: pointer;
    border: 2px solid rgba(255,255,255,0.28);
    transition: transform calc(0.16s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), border-color calc(0.16s * var(--anim-scale)) ease, box-shadow calc(0.16s * var(--anim-scale)) ease;
  }}
  .color-swatch:hover {{ transform: scale(1.15); border-color: #ffffff; }}
  .color-swatch.active {{ border-color: #ffffff; box-shadow: 0 0 0 2px var(--accent); transform: scale(1.12); }}
  .tier-badge {{ display: inline-block; padding: 2px 7px; border-radius: 5px; font-size: 11px; font-weight: 600; margin-right: 6px; }}
  .tier-high {{ background: rgba(46,204,113,0.18); color: #2ECC71; }}
  .tier-mid {{ background: rgba(241,196,15,0.18); color: #F1C40F; }}
  .tier-low {{ background: rgba(231,76,60,0.18); color: #E74C3C; }}
  select, input[type="color"] {{ background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: 6px; padding: 6px 10px; font-size: 12.5px; }}
  textarea {{
    width: 100%; min-height: 74px; margin-top: 8px; padding: 10px;
    background: var(--bg); color: var(--text); border: 1px solid var(--border);
    border-radius: 8px; font-family: ui-monospace, SFMono-Regular, monospace; font-size: 12px;
  }}
  code {{ background: rgba(128,128,140,0.16); padding: 2px 5px; border-radius: 4px; font-size: 11.5px; }}
</style>
</head>
<body data-preset="{preset}" class="{anim_body_class}">
  <div class="main">
    <div class="topbar">
      <div class="topbar-title">{logo} <span>Settings</span> <span style="font-size:11.5px;font-weight:700;padding:2px 8px;border-radius:10px;background:rgba(212,175,55,0.20);color:var(--accent);border:1px solid var(--accent);">v1.1.0</span></div>
      <div class="search-wrap">
        <span class="search-icon">🔍</span>
        <input id="settingsSearch" class="settings-search" type="search" placeholder="Search settings (e.g. cookies, password)…" autocomplete="off" />
        <div id="searchResults" class="search-results"></div>
      </div>
      <div class="nav-pills">
        <div class="nav-item active" id="nav-basic" onclick="showTab('basic')">Basic Settings</div>
        <div class="nav-item" id="nav-advanced" onclick="showTab('advanced')">Advanced Settings</div>
      </div>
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
            <option value="default">Use Kiro Default (~/Downloads)</option>
            <option value="custom">Always Use Custom Program</option>
          </select>
        </div>
        <div class="row" style="padding-top:8px;">
          <input id="downloadProgram" type="text" placeholder="Custom download app or CLI (e.g. qBittorrent, Folx, Downie 4, aria2c)" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <button class="btn" onclick="save()">Save Program</button>
          <button class="btn" onclick="testDownloader()">Test App</button>
        </div>
      </div>

      <div class="card" id="card-search">
        <h2>Web Search (Sorted by Privacy Tier)</h2>
        <p class="sub">Startpage is the default. Pick any search engine below:</p>
        <div class="row">
          <div>
            <div><span class="tier-badge tier-high">Very Private</span> Startpage, DuckDuckGo, Qwant, Brave Search, Mojeek, Kagi</div>
            <div style="margin-top:6px;"><span class="tier-badge tier-mid">Mid Privacy</span> Ecosia, Swisscows, Wikipedia</div>
            <div style="margin-top:6px;"><span class="tier-badge tier-low">Low Privacy</span> Google</div>
          </div>
          <select id="searchEngine" onchange="save()">{search_options}</select>
        </div>
      </div>

      <div class="card" id="card-appearance">
        <h2>Appearance &amp; Toolbar Background</h2>
        <div class="themes" style="margin-bottom:14px;">
          <div class="theme-chip" onclick="applyPreset('kiro-gold','#D4AF37','#141418','#1F1F26','#FBFBFE','#9E9EA9')">🟡 Kiro Gold</div>
          <div class="theme-chip" onclick="applyPreset('oled','#A882FF','#000000','#000000','#FFFFFF','#8E8E98')">🌑 OLED Black</div>
          <div class="theme-chip" onclick="applyPreset('dark','#A882FF','#1C1B22','#2B2A33','#FBFBFE','#9E9EA9')">🌙 Dark</div>
          <div class="theme-chip" onclick="applyPreset('light','#6E44FF','#F5F5F7','#FFFFFF','#1D1D1F','#6E6E73')">☀️ Light</div>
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
        <h2>Passwords &amp; Autofill (KeePassXC / Keychain / Custom)</h2>
        <p class="sub">Choose your trusted password manager installed on this computer, then click <strong>🔑</strong> in the address bar to autofill logins. Kiro never stores your master password.</p>
        <div id="pwDetectBadges" style="display:flex;flex-wrap:wrap;gap:8px;margin-bottom:10px;"></div>
        <div class="row">
          <div><strong>Password Manager</strong><div style="color:var(--muted);font-size:12px;">Used when you click 🔑 or save a login</div></div>
          <select id="passwordManager" onchange="onPwManagerChange()">
            <option value="keepassxc">KeePassXC (.kdbx via keepassxc-cli)</option>
            <option value="keychain">OS Keychain (macOS / Linux Secret Service)</option>
            <option value="custom">Custom Installed Manager (CLI)</option>
          </select>
        </div>
        <div id="keepassxcWrap" class="row" style="display:none;">
          <div style="flex:1;">
            <strong>KeePassXC Database Path (.kdbx)</strong>
            <div style="color:var(--muted);font-size:11.5px;margin-bottom:6px;">You'll be prompted securely for your master password only when unlocking.</div>
            <input id="keepassxcDbPath" type="text" placeholder="~/Documents/Passwords.kdbx" style="width:100%;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" onchange="save()" />
          </div>
        </div>
        <div id="customPwWrap" class="row" style="display:none;">
          <div style="flex:1;">
            <strong>Custom Password Manager Command</strong>
            <div style="color:var(--muted);font-size:11.5px;margin-bottom:6px;">Must already be installed on your computer. Use <code>{{domain}}</code> or <code>{{url}}</code> (e.g. <code>pass show {{domain}}</code> or <code>bw get password {{domain}}</code>).</div>
            <input id="customPwCmd" type="text" placeholder="pass show {{domain}}" style="width:100%;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" onchange="save()" />
          </div>
        </div>
        <div class="row" style="padding-top:10px;">
          <input id="pwDomain" type="text" placeholder="Website (e.g. github.com)" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <input id="pwUser" type="text" placeholder="Username / Email" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <input id="pwPass" type="password" placeholder="Password" style="flex:1;padding:7px 10px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);" />
          <button class="btn" id="pwSaveBtn" style="margin-top:0;" onclick="saveLogin()">Save Login</button>
          <button class="btn" style="margin-top:0;" onclick="testPwManager()">Test Connection</button>
        </div>
        <div id="pwStatus" style="margin-top:8px;font-size:12px;color:var(--accent);"></div>
      </div>

      <button class="btn" onclick="showTab('advanced')">Open Advanced Settings →</button>
    </div>

    <div class="tab-pane" id="tab-advanced">
      <div class="card" id="card-layout">
        <h2>Layout &amp; Sizing</h2>
        <p class="sub">Customize tab placement, tab shape, toolbar buttons, UI scale, and default window size.</p>
        <div class="row">
          <div><strong>Tab Bar Position</strong><div style="color:var(--muted);font-size:12px;">Top, Bottom, Left Side, or Right Side</div></div>
          <select id="tabPosition" onchange="saveLayout()">
            <option value="top">Top (Default)</option>
            <option value="bottom">Bottom</option>
            <option value="left">Left Side</option>
            <option value="right">Right Side</option>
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
          <div><strong>UI &amp; Toolbar Size</strong><div style="color:var(--muted);font-size:12px;">Scale tabs, address bar, and icons</div></div>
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
        <div class="row">
          <div><strong>Default Window Size</strong><div style="color:var(--muted);font-size:12px;">Initial size when Kiro opens</div></div>
          <div style="display:flex;gap:8px;align-items:center;">
            <select id="winSize" onchange="applyWinSize(this.value)">
              <option value="1280x820">1280 × 820 (Default)</option>
              <option value="1440x900">1440 × 900</option>
              <option value="1600x1000">1600 × 1000</option>
              <option value="1920x1080">1920 × 1080</option>
            </select>
            <button class="btn" onclick="resetDefaultSize()">Reset Size</button>
          </div>
        </div>
        <div class="row">
          <div><strong>Show Bookmarks Bar</strong><div style="color:var(--muted);font-size:12px;">Keep your saved bookmarks and folders visible below the address bar</div></div>
          <input type="checkbox" id="showBookmarksBar" onchange="saveLayout()" />
        </div>
        <div class="row">
          <div><strong>Show Private Tab Button</strong><div style="color:var(--muted);font-size:12px;">Show the 👻 button in the toolbar to open a Private Window</div></div>
          <input type="checkbox" id="showPrivateBtn" onchange="saveLayout()" />
        </div>
        <div class="row">
          <div><strong>Show History Button</strong><div style="color:var(--muted);font-size:12px;">Show the 🕒 button in the toolbar to view recently visited sites</div></div>
          <input type="checkbox" id="showHistoryBtn" onchange="saveLayout()" />
        </div>
        <div class="row">
          <div><strong>Inverted Scrolling</strong><div style="color:var(--muted);font-size:12px;">Reverse mouse wheel and trackpad scroll direction on web pages</div></div>
          <input type="checkbox" id="invertScroll" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>Trackpad Gestures</strong><div style="color:var(--muted);font-size:12px;">Two-finger swipe left/right for Back/Forward &amp; pinch to zoom (MacBook, ThinkPad, Linux &amp; Windows trackpads)</div></div>
          <input type="checkbox" id="trackpadGestures" onchange="save()" />
        </div>
        <div class="row">
          <div><strong>HDR &amp; Wide Color Preference</strong><div style="color:var(--muted);font-size:12px;">Allow compatible displays to render high dynamic range media without dimming</div></div>
          <input type="checkbox" id="hdrPreferred" onchange="save()" />
        </div>
        <div id="macHapticsSection" style="display:{mac_haptics_display};margin-top:8px;padding-top:8px;border-top:1px dashed var(--border);">
          <div class="row">
            <div><strong>Trackpad Haptics (macOS)</strong><div style="color:var(--muted);font-size:12px;">Subtle Force Touch ticks while scrolling, zooming to 100%, or navigating back/forward</div></div>
            <input type="checkbox" id="scrollHapticsEnabled" onchange="save()" />
          </div>
          <div class="row">
            <div><strong>Feel Pattern</strong><div style="color:var(--muted);font-size:12px;">Pick one of Apple's built-in Force Touch sensations</div></div>
            <select id="scrollHapticsPattern" onchange="save()">
              <option value="level_change">Firm Notch (Recommended)</option>
              <option value="alignment">Crisp Tick</option>
              <option value="generic">Soft Tap</option>
            </select>
          </div>
          <div class="row">
            <div style="flex:1;">
              <strong>Scroll Tick Spacing</strong>
              <div style="color:var(--muted);font-size:12px;">One tick every <span id="scrollHapticsStepVal">48</span> px scrolled</div>
              <input type="range" id="scrollHapticsStep" min="20" max="200" step="5" value="48" style="width:100%;margin-top:6px;" oninput="document.getElementById('scrollHapticsStepVal').textContent=this.value" onchange="save()" />
            </div>
            <button class="btn" onclick="testHaptic()">Test Feel</button>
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



      <button class="btn" onclick="showTab('basic')">← Back to Basic Settings</button>
    </div>
  </div>

<script>
  let cfg = {cfg_json};
  const accountsState = {accounts_json};
  const pwStatusInfo = {pw_status_json};

  function showTab(name) {{
    document.getElementById('tab-basic').classList.toggle('active', name === 'basic');
    document.getElementById('tab-advanced').classList.toggle('active', name === 'advanced');
    document.getElementById('nav-basic').classList.toggle('active', name === 'basic');
    document.getElementById('nav-advanced').classList.toggle('active', name === 'advanced');
  }}

  function init() {{
    document.getElementById('adblock').checked = cfg.adblock_enabled;
    document.getElementById('blockPopups').checked = cfg.block_popups !== false;
    document.getElementById('stripTrackers').checked = cfg.strip_trackers !== false;
    document.getElementById('httpsOnly').checked = cfg.https_only;
    document.getElementById('strictPrivacy').checked = cfg.strict_privacy;
    document.getElementById('privateDefault').checked = cfg.private_by_default;
    document.getElementById('searchEngine').value = cfg.search_engine;
    document.getElementById('accentPicker').value = cfg.theme.accent_color;
    syncAccentSwatches(cfg.theme.accent_color);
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
    document.getElementById('showPrivateBtn').checked = cfg.show_private_btn !== false;
    document.getElementById('showHistoryBtn').checked = cfg.show_history_btn !== false;
    document.getElementById('invertScroll').checked = !!cfg.invert_scroll;
    document.getElementById('trackpadGestures').checked = cfg.trackpad_gestures !== false;
    document.getElementById('hdrPreferred').checked = cfg.hdr_preferred !== false;
    const hEn = document.getElementById('scrollHapticsEnabled');
    if (hEn) hEn.checked = !!cfg.scroll_haptics_enabled;
    const hPat = document.getElementById('scrollHapticsPattern');
    if (hPat) hPat.value = cfg.scroll_haptics_pattern || 'level_change';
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
    document.getElementById('passwordManager').value = cfg.password_manager || 'keychain';
    document.getElementById('keepassxcDbPath').value = cfg.keepassxc_db_path || '';
    document.getElementById('customPwCmd').value = cfg.custom_pw_cmd || '';
    renderPwBadges();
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
    {{ tab: 'basic', card: 'card-accounts', title: 'Kiro Accounts & Profiles', sub: 'Separate cookies, logins, bookmarks, history', keys: 'account accounts profile profiles personal work separate isolate' }},
    {{ tab: 'basic', card: 'card-home', title: 'Home Screen & New Tab Page', sub: 'Set custom start page URL', keys: 'home newtab start screen default page link url' }},
    {{ tab: 'basic', card: 'card-downloads', title: 'Downloads & Download Manager', sub: 'Ask, default ~/Downloads, or custom app (qBittorrent, Folx)', keys: 'download downloads manager qbittorrent torrent magnet folx downie aria2c custom app program' }},
    {{ tab: 'basic', card: 'card-search', title: 'Web Search Engine', sub: 'Startpage, DuckDuckGo, Qwant, Brave, Google', keys: 'search engine startpage duckduckgo qwant brave mojeek kagi ecosia wikipedia google privacy tier' }},
    {{ tab: 'basic', card: 'card-appearance', title: 'Appearance & Accent Color', sub: 'Themes, presets, accent swatches, toolbar image/GIF', keys: 'theme appearance preset gold oled dark light accent color purple blue green toolbar background image gif' }},
    {{ tab: 'advanced', card: 'card-layout', title: 'Tab Bar Position & Shape', sub: 'Top, bottom, left, right, rounded, pill, sharp', keys: 'layout tab bar position top bottom left right shape rounded pill sharp' }},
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
    {{ tab: 'basic', card: 'card-passwords', title: 'Passwords & Autofill', sub: 'KeePassXC (.kdbx), OS Keychain, or custom CLI manager', keys: 'password passwords autofill key keychain keepassxc kdbx login credentials custom cli' }}
  ];

  function jumpToSetting(tab, cardId) {{
    showTab(tab);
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

  function applyPreset(preset, accent, bg, surface, text, muted) {{
    cfg.theme = {{ preset, accent_color: accent, bg_color: bg, surface_color: surface, text_color: text, muted_color: muted }};
    document.body.dataset.preset = preset;
    document.documentElement.style.setProperty('--accent', accent);
    document.documentElement.style.setProperty('--bg', bg);
    document.documentElement.style.setProperty('--surface', surface);
    document.documentElement.style.setProperty('--text', text);
    document.documentElement.style.setProperty('--muted', muted);
    document.getElementById('accentPicker').value = accent;
    document.getElementById('bgPicker').value = bg;
    document.getElementById('surfacePicker').value = surface;
    document.getElementById('textPicker').value = text;
    syncAccentSwatches(accent);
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
      cfg.theme.muted_color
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
    cfg.show_private_btn = document.getElementById('showPrivateBtn').checked;
    cfg.show_history_btn = document.getElementById('showHistoryBtn').checked;
    cfg.invert_scroll = document.getElementById('invertScroll').checked;
    cfg.trackpad_gestures = document.getElementById('trackpadGestures').checked;
    cfg.hdr_preferred = document.getElementById('hdrPreferred').checked;
    const hEn = document.getElementById('scrollHapticsEnabled');
    if (hEn) cfg.scroll_haptics_enabled = hEn.checked;
    const hPat = document.getElementById('scrollHapticsPattern');
    if (hPat) cfg.scroll_haptics_pattern = hPat.value;
    const hStep = document.getElementById('scrollHapticsStep');
    if (hStep) cfg.scroll_haptics_step = parseInt(hStep.value, 10) || 48;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', config: cfg }}));
  }}

  function saveCustomCss() {{
    cfg.custom_css = document.getElementById('customCss').value;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', config: cfg }}));
  }}

  function applyWinSize(val) {{
    const [w, h] = val.split('x').map(Number);
    cfg.window_width = w || 1280;
    cfg.window_height = h || 820;
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', config: cfg }}));
  }}

  function resetDefaultSize() {{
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
    window.ipc.postMessage(JSON.stringify({{ cmd: 'apply_layout', config: cfg }}));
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
    cfg.search_engine = document.getElementById('searchEngine').value;
    cfg.download_mode = document.getElementById('downloadMode').value;
    cfg.download_program = document.getElementById('downloadProgram').value.trim();
    cfg.invert_scroll = document.getElementById('invertScroll').checked;
    cfg.trackpad_gestures = document.getElementById('trackpadGestures').checked;
    cfg.hdr_preferred = document.getElementById('hdrPreferred').checked;
    const hEn = document.getElementById('scrollHapticsEnabled');
    if (hEn) cfg.scroll_haptics_enabled = hEn.checked;
    const hPat = document.getElementById('scrollHapticsPattern');
    if (hPat) cfg.scroll_haptics_pattern = hPat.value;
    const hStep = document.getElementById('scrollHapticsStep');
    if (hStep) cfg.scroll_haptics_step = parseInt(hStep.value, 10) || 48;
    cfg.efficiency_mode = document.getElementById('efficiencyMode').value;
    cfg.auto_sleep_tabs = document.getElementById('autoSleepTabs').checked;
    cfg.adaptive_refresh_rate = document.getElementById('adaptiveRefreshRate').checked;
    cfg.password_manager = document.getElementById('passwordManager').value;
    cfg.keepassxc_db_path = document.getElementById('keepassxcDbPath').value.trim();
    cfg.custom_pw_cmd = document.getElementById('customPwCmd').value.trim();
    window.ipc.postMessage(JSON.stringify({{ cmd: 'save_config', config: cfg }}));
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
    wrap.appendChild(mk(pwStatusInfo.keepassxc_installed ? 'KeePassXC: Installed' : 'KeePassXC: Not found', !!pwStatusInfo.keepassxc_installed));
    wrap.appendChild(mk(pwStatusInfo.keychain_available ? (pwStatusInfo.keychain_label + ': Ready') : (pwStatusInfo.keychain_label), !!pwStatusInfo.keychain_available));
  }}

  function syncPwFields() {{
    const mode = document.getElementById('passwordManager').value;
    document.getElementById('keepassxcWrap').style.display = mode === 'keepassxc' ? 'flex' : 'none';
    document.getElementById('customPwWrap').style.display = mode === 'custom' ? 'flex' : 'none';
    const btn = document.getElementById('pwSaveBtn');
    if (btn) {{
      btn.textContent = mode === 'keepassxc' ? 'Save to KeePassXC' : (mode === 'custom' ? 'Custom (Read-Only CLI)' : 'Save to Keychain');
    }}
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
    window.ipc.postMessage(JSON.stringify({{ cmd: 'test_haptic', url: pat }}));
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
        mac_haptics_display = mac_haptics_display,
        logo = KIRO_LOGO_SVG,
        search_options = SEARCH_TIERS_OPTIONS,
        ext_path = ext_path,
        cfg_json = cfg_json,
        accounts_json = accounts_json,
        pw_status_json = pw_status_json
    )
}
