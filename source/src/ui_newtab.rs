use crate::config::KiroConfig;

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render_newtab_html(cfg: &KiroConfig) -> String {
    let pinned_json = serde_json::to_string(&cfg.pinned_sites).unwrap_or_else(|_| "[]".to_string());
    let home_title_html = if cfg.home_title.trim().is_empty() {
        "Kiro Web Browser".to_string()
    } else {
        html_escape(&cfg.home_title)
    };
    let home_title_json = serde_json::to_string(&cfg.home_title).unwrap_or_else(|_| "\"Kiro Web Browser\"".to_string());
    let home_url_json = serde_json::to_string(&cfg.home_url).unwrap_or_else(|_| "\"kiro://newtab\"".to_string());
    let search_display = if cfg.show_newtab_search { "flex" } else { "none" };
    let pins_display = if cfg.show_newtab_pins { "grid" } else { "none" };

    format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>New Tab</title>
<style>
  :root {{
    --accent: {accent};
    --bg: {bg};
    --surface: {surface};
    --text: {text};
    --muted: {muted};
    --border: rgba(255,255,255,0.22);
  }}
  * {{ box-sizing: border-box; }}
  html {{
    min-height: 100%;
    background: var(--bg);
  }}
  body {{
    margin: 0; min-height: 100vh;
    background: transparent;
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", sans-serif;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    padding: 28px;
    position: relative;
  }}
  body::before {{
    content: "";
    position: fixed; inset: 0; z-index: -1; pointer-events: none;
    background:
      radial-gradient(620px circle at 22% 18%, rgba(212,175,55,0.14), transparent 62%),
      radial-gradient(680px circle at 80% 78%, rgba(86,136,255,0.12), transparent 64%),
      var(--bg);
    transform: translateZ(0);
  }}
  .gear-btn {{
    position: fixed; top: 18px; right: 22px;
    width: 40px; height: 40px; border-radius: 50%;
    display: flex; align-items: center; justify-content: center;
    background: rgba(34,38,52,0.88);
    color: var(--text);
    border: 1px solid rgba(255,255,255,0.22);
    box-shadow: 0 6px 18px rgba(0,0,0,0.28);
    font-size: 17px; cursor: pointer;
    transition: transform 0.16s ease, border-color 0.16s ease;
  }}
  .gear-btn:hover {{ border-color: var(--accent); transform: rotate(30deg) scale(1.05); }}
  @keyframes heroIn {{
    from {{ opacity: 0; transform: translateY(10px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  .brand {{
    display: flex; flex-direction: column; align-items: center; gap: 10px;
    margin-bottom: 26px; text-align: center;
    animation: heroIn 0.30s cubic-bezier(0.22, 1, 0.36, 1) both;
  }}
  .brand-row {{
    display: flex; align-items: center; gap: 14px;
  }}
  .brand h1 {{
    margin: 0; font-size: 34px; letter-spacing: -0.7px; font-weight: 750;
    background: linear-gradient(135deg, #FFFFFF 0%, #F8E6AC 52%, #D4AF37 100%);
    -webkit-background-clip: text; -webkit-text-fill-color: transparent;
  }}
  .brand-badge {{
    padding: 4px 12px; border-radius: 999px;
    font-size: 11px; letter-spacing: 0.6px; text-transform: uppercase; font-weight: 600;
    color: rgba(255,244,210,0.88);
    background: rgba(255,255,255,0.08);
    border: 1px solid rgba(255,255,255,0.18);
  }}
  .search-box {{
    width: min(640px, 100%);
    display: {search_display}; align-items: center; gap: 12px;
    background: rgba(28,32,44,0.92);
    border: 1px solid rgba(255,255,255,0.22);
    border-radius: 22px; padding: 13px 18px;
    box-shadow: 0 12px 32px rgba(0,0,0,0.30);
    transition: border-color 0.16s ease, box-shadow 0.16s ease;
    animation: heroIn 0.34s cubic-bezier(0.22, 1, 0.36, 1) 0.04s both;
  }}
  .search-box:focus-within {{
    border-color: var(--accent);
    box-shadow: 0 0 0 2px rgba(212,175,55,0.24), 0 14px 36px rgba(0,0,0,0.34);
  }}
  .search-box input {{
    flex: 1; border: none; outline: none; background: transparent;
    color: var(--text); font-size: 16px;
  }}
  .pins {{
    margin-top: 28px; width: min(660px, 100%);
    display: {pins_display}; grid-template-columns: repeat(auto-fill, minmax(112px, 1fr)); gap: 13px;
    animation: heroIn 0.38s cubic-bezier(0.22, 1, 0.36, 1) 0.08s both;
  }}
  .pin {{
    position: relative;
    background: rgba(30,34,46,0.88);
    border: 1px solid rgba(255,255,255,0.18);
    border-radius: 18px; padding: 15px 10px; text-align: center; cursor: pointer;
    box-shadow: 0 6px 18px rgba(0,0,0,0.22);
    transition: transform 0.16s cubic-bezier(0.2, 0.8, 0.2, 1), border-color 0.16s ease;
  }}
  .pin:hover {{ transform: translateY(-2px); border-color: var(--accent); }}
  .pin-icon {{ font-size: 22px; margin-bottom: 6px; }}
  .pin-title {{ font-size: 12.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
  .pin-del {{
    position: absolute; top: 5px; right: 7px;
    font-size: 13px; color: var(--muted); opacity: 0.48; padding: 2px 5px; border-radius: 6px;
  }}
  .pin:hover .pin-del {{ opacity: 0.9; }}
  .pin-del:hover {{ background: rgba(255,80,80,0.28); color: #ff6b6b; opacity: 1; }}
  .pin-add {{ border-style: dashed; color: var(--muted); }}
  .modal-bg {{
    display: none; position: fixed; inset: 0; background: rgba(0,0,0,0.58);
    align-items: center; justify-content: center; z-index: 20;
  }}
  .modal-bg.open {{ display: flex; }}
  .modal {{
    width: min(410px, 92%);
    background: rgba(26,30,42,0.97);
    border: 1px solid rgba(255,255,255,0.20); border-radius: 20px; padding: 22px;
    box-shadow: 0 24px 56px rgba(0,0,0,0.56);
  }}
  .modal h3 {{ margin: 0 0 14px 0; font-size: 16px; }}
  .modal label.fld {{ display: block; font-size: 12px; color: var(--muted); margin-bottom: 4px; }}
  .modal input[type="text"], .modal input:not([type]) {{
    width: 100%; padding: 9px 11px; margin-bottom: 12px;
    border-radius: 10px; border: 1px solid rgba(255,255,255,0.2);
    background: rgba(12,14,20,0.55); color: var(--text); font-size: 13.5px;
  }}
  .toggle-row {{
    display: flex; align-items: center; justify-content: space-between;
    padding: 8px 0; font-size: 13.5px;
  }}
  .modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; margin-top: 12px; flex-wrap: wrap; }}
  .btn {{
    padding: 8px 14px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.22);
    background: rgba(255,255,255,0.08); color: var(--text); font-size: 13px; cursor: pointer;
  }}
  .btn:hover {{ border-color: var(--accent); }}
  .btn-primary {{ background: var(--accent); color: #111; border-color: var(--accent); font-weight: 600; }}
  .hint {{ margin-top: 22px; font-size: 11.5px; color: var(--muted); opacity: 0.85; }}
  .clock-wrap {{
    text-align: center; margin-bottom: 10px;
  }}
  .clock-time {{
    font-size: 46px; font-weight: 700; letter-spacing: -1.6px; line-height: 1.04;
    font-variant-numeric: tabular-nums; color: var(--text);
  }}
  .clock-date {{
    margin-top: 4px; font-size: 13px; color: var(--muted); font-weight: 500;
  }}
  .widgets {{
    margin-top: 26px; width: min(640px, 100%);
    display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 13px;
  }}
  @media (max-width: 720px) {{
    .widgets {{ grid-template-columns: 1fr; }}
  }}
  .widget {{
    background: rgba(28,32,44,0.86);
    border: 1px solid rgba(255,255,255,0.14);
    border-radius: 16px; padding: 14px 15px;
    display: flex; flex-direction: column; gap: 9px;
    box-shadow: 0 6px 18px rgba(0,0,0,0.20);
  }}
  .widget-head {{
    display: flex; align-items: center; justify-content: space-between;
    font-size: 11.5px; font-weight: 650; letter-spacing: 0.03em; text-transform: uppercase;
    color: var(--muted);
  }}
  .widget-note {{
    width: 100%; min-height: 76px; resize: none;
    border-radius: 10px; border: 1px solid rgba(255,255,255,0.10);
    background: rgba(12,14,20,0.55); color: var(--text);
    padding: 8px 10px; font-family: inherit; font-size: 12.5px; line-height: 1.45; outline: none;
  }}
  .widget-note:focus {{ border-color: var(--accent); }}
  .timer-display {{
    font-size: 28px; font-weight: 700; letter-spacing: -0.5px;
    font-variant-numeric: tabular-nums; color: var(--text); text-align: center; padding: 4px 0;
  }}
  .widget-actions {{
    display: flex; gap: 7px; justify-content: center;
  }}
  .w-btn {{
    flex: 1; padding: 6px 10px; border-radius: 9px;
    border: 1px solid rgba(255,255,255,0.16);
    background: rgba(255,255,255,0.06); color: var(--text);
    font-size: 12px; font-weight: 600; cursor: pointer;
  }}
  .w-btn:hover {{ border-color: var(--accent); }}
  .w-btn-accent {{
    background: var(--accent); color: #111; border-color: var(--accent);
  }}
  .status-line {{
    display: flex; align-items: center; justify-content: space-between;
    font-size: 12.5px; color: var(--text); padding: 4px 0;
    border-bottom: 1px solid rgba(255,255,255,0.08);
  }}
  .status-line:last-of-type {{ border-bottom: none; }}
  .status-pill {{
    font-size: 10.5px; font-weight: 650; padding: 2px 7px; border-radius: 999px;
    background: rgba(16,185,129,0.18); color: #34d399;
  }}
  body[data-preset="light"] .brand h1 {{
    background: none; -webkit-text-fill-color: #111827; color: #111827;
  }}
  body[data-preset="light"] .brand-badge {{
    background: rgba(0,0,0,0.05); border-color: rgba(0,0,0,0.12); color: #374151;
  }}
  body[data-preset="light"] .search-box,
  body[data-preset="light"] .pin,
  body[data-preset="light"] .widget,
  body[data-preset="light"] .gear-btn {{
    background: #ffffff !important; border-color: rgba(0,0,0,0.10); color: #111827;
    box-shadow: 0 2px 10px rgba(0,0,0,0.06);
  }}
  body[data-preset="light"] .widget-note {{
    background: #f3f4f6; border-color: rgba(0,0,0,0.10); color: #111827;
  }}
  body[data-preset="light"] .w-btn {{
    background: #f3f4f6; border-color: rgba(0,0,0,0.12); color: #111827;
  }}
  body[data-preset="light"] .w-btn-accent {{
    background: var(--accent); color: #ffffff; border-color: var(--accent);
  }}
  body[data-preset="light"] .status-line {{ border-bottom-color: rgba(0,0,0,0.08); }}
  body[data-preset="light"] .status-pill {{ background: rgba(16,185,129,0.14); color: #047857; }}
  body[data-preset="oled"] {{ background: #000000 !important; }}
  body[data-preset="oled"] .search-box,
  body[data-preset="oled"] .pin,
  body[data-preset="oled"] .widget,
  body[data-preset="oled"] .gear-btn {{ background: #09090b !important; border-color: rgba(255,255,255,0.16); box-shadow: none; }}
</style>
</head>
<body data-preset="{preset}">
  <button class="gear-btn" title="Customize Home Page" onclick="openCustomize()">⚙️</button>

  <div class="clock-wrap">
    <div class="clock-time" id="clockTime">--:--</div>
    <div class="clock-date" id="clockDate"></div>
  </div>

  <div class="brand" style="margin-bottom:18px;">
    <div class="brand-row">
      <h1 id="homeHeading" style="font-size:26px;">{home_title_html}</h1>
    </div>
    <div class="brand-badge">Pure Rust · Ad &amp; Tracker Shield · Split Screen · Smart Efficiency</div>
  </div>
  <div class="search-box" id="searchBox">
    <span>🛡️</span>
    <input id="q" placeholder="Search privately or enter a web address..." autofocus />
  </div>

  <div class="pins" id="pinsGrid"></div>

  <div class="widgets">
    <div class="widget">
      <div class="widget-head"><span>Quick Note</span><span>Auto-saved</span></div>
      <textarea id="homeQuickNote" class="widget-note" placeholder="Jot down a quick thought, link, or reminder…"></textarea>
    </div>
    <div class="widget">
      <div class="widget-head"><span>Kiro Status</span><span class="status-pill">Shield On</span></div>
      <div class="status-line"><span>Pinned Sites</span><strong id="statPins">0</strong></div>
      <div class="status-line"><span>Privacy</span><strong>Tracker Blocking</strong></div>
      <div class="widget-actions" style="margin-top:auto;">
        <button class="w-btn" onclick="nav('kiro://history')">History</button>
      </div>
    </div>
  </div>

  <div class="hint">Cmd+T New Tab · Cmd+L Address Bar · Drag Tabs to Reorder or Detach</div>

  <div class="modal-bg" id="pinModal">
    <div class="modal">
      <h3>Pin a Website</h3>
      <input id="pinName" placeholder="Name (e.g. Reddit, Twitch)" />
      <input id="pinUrl" placeholder="URL (e.g. reddit.com)" />
      <input id="pinIcon" placeholder="Icon emoji (optional, e.g. 🌐)" value="🌐" />
      <div class="modal-actions">
        <button class="btn" onclick="closeModal()">Cancel</button>
        <button class="btn btn-primary" onclick="savePin()">Pin Site</button>
      </div>
    </div>
  </div>

  <div class="modal-bg" id="customModal">
    <div class="modal">
      <h3>Customize Home Page</h3>
      <label class="fld">Home Page Heading</label>
      <input id="custTitle" type="text" placeholder="Kiro Web Browser" />
      <label class="fld">Home Screen URL (kiro://newtab or custom link)</label>
      <input id="custUrl" type="text" placeholder="kiro://newtab" />
      <div class="toggle-row">
        <span>Show Search Bar</span>
        <input id="custSearch" type="checkbox" />
      </div>
      <div class="toggle-row">
        <span>Show Pinned Sites</span>
        <input id="custPins" type="checkbox" />
      </div>
      <div class="modal-actions">
        <button class="btn" style="margin-right:auto;" onclick="nav('kiro://settings')">All Settings</button>
        <button class="btn" onclick="closeCustomize()">Cancel</button>
        <button class="btn btn-primary" onclick="saveCustomize()">Save</button>
      </div>
    </div>
  </div>

<script>
  let pinned = {pinned_json};
  const initPrefs = {{
    home_title: {home_title_json},
    home_url: {home_url_json},
    show_newtab_search: {show_search},
    show_newtab_pins: {show_pins}
  }};

  function nav(url) {{
    window.ipc.postMessage(JSON.stringify({{ cmd: 'navigate', url }}));
  }}

  document.getElementById('q').addEventListener('keydown', (e) => {{
    if (e.key === 'Enter') {{
      const v = e.target.value.trim();
      if (v) nav(v);
    }}
  }});

  function renderPins() {{
    const grid = document.getElementById('pinsGrid');
    grid.textContent = '';
    pinned.forEach((p, idx) => {{
      const card = document.createElement('div');
      card.className = 'pin';
      card.onclick = () => nav(p.url);

      const del = document.createElement('span');
      del.className = 'pin-del';
      del.textContent = '×';
      del.title = 'Unpin';
      del.onclick = (e) => {{
        e.stopPropagation();
        pinned.splice(idx, 1);
        window.ipc.postMessage(JSON.stringify({{ cmd: 'save_pinned_sites', title: JSON.stringify(pinned) }}));
        renderPins();
      }};
      card.appendChild(del);

      const ic = document.createElement('div');
      ic.className = 'pin-icon';
      ic.textContent = p.icon || '🌐';
      card.appendChild(ic);

      const tt = document.createElement('div');
      tt.className = 'pin-title';
      tt.textContent = p.title;
      card.appendChild(tt);

      grid.appendChild(card);
    }});

    const add = document.createElement('div');
    add.className = 'pin pin-add';
    add.onclick = openModal;
    const addIc = document.createElement('div');
    addIc.className = 'pin-icon';
    addIc.textContent = '+';
    const addTt = document.createElement('div');
    addTt.className = 'pin-title';
    addTt.textContent = 'Pin Site';
    add.appendChild(addIc);
    add.appendChild(addTt);
    grid.appendChild(add);
  }}

  function openModal() {{
    document.getElementById('pinName').value = '';
    document.getElementById('pinUrl').value = '';
    document.getElementById('pinIcon').value = '🌐';
    document.getElementById('pinModal').classList.add('open');
    document.getElementById('pinName').focus();
  }}

  function closeModal() {{
    document.getElementById('pinModal').classList.remove('open');
  }}

  function savePin() {{
    const title = document.getElementById('pinName').value.trim();
    let url = document.getElementById('pinUrl').value.trim();
    const icon = document.getElementById('pinIcon').value.trim() || '🌐';
    if (!title || !url) return;
    if (!url.startsWith('http://') && !url.startsWith('https://')) url = 'https://' + url;
    pinned.push({{ title, url, icon }});
    window.ipc.postMessage(JSON.stringify({{ cmd: 'save_pinned_sites', title: JSON.stringify(pinned) }}));
    closeModal();
    renderPins();
  }}

  function openCustomize() {{
    document.getElementById('custTitle').value = initPrefs.home_title || 'Kiro Web Browser';
    document.getElementById('custUrl').value = initPrefs.home_url || 'kiro://newtab';
    document.getElementById('custSearch').checked = initPrefs.show_newtab_search !== false;
    document.getElementById('custPins').checked = initPrefs.show_newtab_pins !== false;
    document.getElementById('customModal').classList.add('open');
  }}

  function closeCustomize() {{
    document.getElementById('customModal').classList.remove('open');
  }}

  function saveCustomize() {{
    const home_title = document.getElementById('custTitle').value.trim() || 'Kiro Web Browser';
    const home_url = document.getElementById('custUrl').value.trim() || 'kiro://newtab';
    const show_newtab_search = document.getElementById('custSearch').checked;
    const show_newtab_pins = document.getElementById('custPins').checked;
    initPrefs.home_title = home_title;
    initPrefs.home_url = home_url;
    initPrefs.show_newtab_search = show_newtab_search;
    initPrefs.show_newtab_pins = show_newtab_pins;
    document.getElementById('homeHeading').textContent = home_title;
    document.getElementById('searchBox').style.display = show_newtab_search ? 'flex' : 'none';
    document.getElementById('pinsGrid').style.display = show_newtab_pins ? 'grid' : 'none';
    window.ipc.postMessage(JSON.stringify({{
      cmd: 'save_newtab_prefs',
      title: JSON.stringify({{ home_title, home_url, show_newtab_search, show_newtab_pins }})
    }}));
    closeCustomize();
  }}

  window.updateKiroTheme = function(t) {{
    if (!t) return;
    document.body.dataset.preset = t.preset || '';
    document.documentElement.style.setProperty('--accent', t.accent_color);
    document.documentElement.style.setProperty('--bg', t.bg_color);
    document.documentElement.style.setProperty('--surface', t.surface_color);
    document.documentElement.style.setProperty('--text', t.text_color);
    document.documentElement.style.setProperty('--muted', t.muted_color);
  }};

  function updateClock() {{
    const now = new Date();
    const ct = document.getElementById('clockTime');
    const cd = document.getElementById('clockDate');
    if (ct) ct.textContent = now.toLocaleTimeString([], {{ hour: '2-digit', minute: '2-digit' }});
    if (cd) cd.textContent = now.toLocaleDateString([], {{ weekday: 'long', month: 'long', day: 'numeric' }});
  }}
  updateClock();
  setInterval(updateClock, 15000);

  const qn = document.getElementById('homeQuickNote');
  if (qn) {{
    try {{ qn.value = localStorage.getItem('kiro_home_quick_note') || ''; }} catch (_) {{}}
    qn.addEventListener('input', () => {{
      try {{ localStorage.setItem('kiro_home_quick_note', qn.value); }} catch (_) {{}}
    }});
  }}

  let focusSecs = 25 * 60;
  let focusRunning = false;
  let focusIv = null;
  function renderFocusTimer() {{
    const d = document.getElementById('timerDisplay');
    const l = document.getElementById('timerLabel');
    const b = document.getElementById('timerToggleBtn');
    const m = Math.floor(focusSecs / 60);
    const s = focusSecs % 60;
    if (d) d.textContent = String(m).padStart(2, '0') + ':' + String(s).padStart(2, '0');
    if (l) l.textContent = focusSecs === 0 ? 'Done' : (focusRunning ? 'Running' : 'Ready');
    if (b) b.textContent = focusRunning ? 'Pause' : 'Start';
  }}
  window.toggleFocusTimer = function() {{
    if (focusRunning) {{
      clearInterval(focusIv);
      focusIv = null;
      focusRunning = false;
    }} else {{
      if (focusSecs <= 0) focusSecs = 25 * 60;
      focusRunning = true;
      focusIv = setInterval(() => {{
        if (focusSecs > 0) focusSecs -= 1;
        else {{
          clearInterval(focusIv);
          focusIv = null;
          focusRunning = false;
        }}
        renderFocusTimer();
      }}, 1000);
    }}
    renderFocusTimer();
  }};
  window.resetFocusTimer = function() {{
    clearInterval(focusIv);
    focusIv = null;
    focusRunning = false;
    focusSecs = 25 * 60;
    renderFocusTimer();
  }};
  renderFocusTimer();

  function syncPinStat() {{
    const sp = document.getElementById('statPins');
    if (sp) sp.textContent = String(Array.isArray(pinned) ? pinned.length : 0);
  }}
  const _origRenderPins = renderPins;
  renderPins = function() {{
    _origRenderPins();
    syncPinStat();
  }};

  renderPins();
</script>
</body>
</html>"#,
        accent = cfg.theme.accent_color,
        bg = cfg.theme.bg_color,
        surface = cfg.theme.surface_color,
        text = cfg.theme.text_color,
        muted = cfg.theme.muted_color,
        preset = cfg.theme.preset,
        search_display = search_display,
        pins_display = pins_display,
        home_title_html = home_title_html,
        pinned_json = pinned_json,
        home_title_json = home_title_json,
        home_url_json = home_url_json,
        show_search = cfg.show_newtab_search,
        show_pins = cfg.show_newtab_pins
    )
}
