use crate::config::KiroConfig;
use crate::ui::KIRO_LOGO_SVG;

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
  body {{
    margin: 0; min-height: 100vh;
    background:
      radial-gradient(620px circle at 22% 18%, rgba(212,175,55,0.16), transparent 62%),
      radial-gradient(680px circle at 80% 78%, rgba(86,136,255,0.14), transparent 64%),
      radial-gradient(460px circle at 52% 45%, rgba(255,255,255,0.04), transparent 60%),
      var(--bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", sans-serif;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    padding: 28px;
  }}
  .gear-btn {{
    position: fixed; top: 18px; right: 22px;
    width: 40px; height: 40px; border-radius: 50%;
    display: flex; align-items: center; justify-content: center;
    background: linear-gradient(145deg, rgba(255,255,255,0.22) 0%, rgba(255,255,255,0.05) 100%);
    color: var(--text);
    border: 1px solid rgba(255,255,255,0.28);
    backdrop-filter: blur(28px) saturate(210%); -webkit-backdrop-filter: blur(28px) saturate(210%);
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.42), inset 0 -1px 0 rgba(0,0,0,0.25), 0 8px 22px rgba(0,0,0,0.32);
    font-size: 17px; cursor: pointer;
    transition: transform 0.18s ease, border-color 0.18s ease;
  }}
  .gear-btn:hover {{ border-color: var(--accent); transform: rotate(30deg) scale(1.05); }}
  .brand {{
    display: flex; flex-direction: column; align-items: center; gap: 10px;
    margin-bottom: 26px; text-align: center;
  }}
  .brand-row {{
    display: flex; align-items: center; gap: 14px;
  }}
  .brand h1 {{
    margin: 0; font-size: 34px; letter-spacing: -0.7px; font-weight: 750;
    background: linear-gradient(135deg, #FFFFFF 0%, #F8E6AC 52%, #D4AF37 100%);
    -webkit-background-clip: text; -webkit-text-fill-color: transparent;
    filter: drop-shadow(0 4px 18px rgba(212,175,55,0.24));
  }}
  .brand-badge {{
    padding: 4px 12px; border-radius: 999px;
    font-size: 11px; letter-spacing: 0.6px; text-transform: uppercase; font-weight: 600;
    color: rgba(255,244,210,0.88);
    background: linear-gradient(135deg, rgba(255,255,255,0.14), rgba(255,255,255,0.04));
    border: 1px solid rgba(255,255,255,0.22);
    backdrop-filter: blur(16px); -webkit-backdrop-filter: blur(16px);
    box-shadow: inset 0 1px 0 rgba(255,255,255,0.28);
  }}
  .search-box {{
    width: min(640px, 100%);
    display: {search_display}; align-items: center; gap: 12px;
    background: linear-gradient(150deg, rgba(255,255,255,0.16) 0%, rgba(255,255,255,0.04) 55%, rgba(255,255,255,0.09) 100%);
    border: 1px solid rgba(255,255,255,0.28);
    border-radius: 22px; padding: 13px 18px;
    backdrop-filter: blur(34px) saturate(210%); -webkit-backdrop-filter: blur(34px) saturate(210%);
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.40), inset 0 -1px 0 rgba(0,0,0,0.24), 0 16px 40px rgba(0,0,0,0.34);
    transition: border-color 0.16s ease, box-shadow 0.16s ease;
  }}
  .search-box:focus-within {{
    border-color: var(--accent);
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.46), 0 0 0 2px rgba(212,175,55,0.26), 0 18px 44px rgba(0,0,0,0.38);
  }}
  .search-box input {{
    flex: 1; border: none; outline: none; background: transparent;
    color: var(--text); font-size: 16px;
  }}
  .pins {{
    margin-top: 28px; width: min(660px, 100%);
    display: {pins_display}; grid-template-columns: repeat(auto-fill, minmax(112px, 1fr)); gap: 13px;
  }}
  .pin {{
    position: relative;
    background: linear-gradient(155deg, rgba(255,255,255,0.15) 0%, rgba(255,255,255,0.04) 60%, rgba(255,255,255,0.08) 100%);
    border: 1px solid rgba(255,255,255,0.24);
    border-radius: 18px; padding: 15px 10px; text-align: center; cursor: pointer;
    backdrop-filter: blur(28px) saturate(200%); -webkit-backdrop-filter: blur(28px) saturate(200%);
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.36), inset 0 -1px 0 rgba(0,0,0,0.24), 0 10px 24px rgba(0,0,0,0.26);
    transition: transform 0.16s cubic-bezier(0.2, 0.8, 0.2, 1), border-color 0.16s ease;
  }}
  .pin:hover {{ transform: translateY(-3px) scale(1.02); border-color: var(--accent); }}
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
    display: none; position: fixed; inset: 0; background: rgba(0,0,0,0.52);
    backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px);
    align-items: center; justify-content: center; z-index: 20;
  }}
  .modal-bg.open {{ display: flex; }}
  .modal {{
    width: min(410px, 92%);
    background: linear-gradient(155deg, rgba(38,44,60,0.84) 0%, rgba(20,24,34,0.88) 100%);
    backdrop-filter: blur(36px) saturate(200%); -webkit-backdrop-filter: blur(36px) saturate(200%);
    border: 1px solid rgba(255,255,255,0.26); border-radius: 20px; padding: 22px;
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.34), 0 24px 56px rgba(0,0,0,0.56);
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
  .hint {{ margin-top: 26px; font-size: 12px; color: var(--muted); opacity: 0.85; }}
  body[data-preset="oled"] {{ background: #000000 !important; }}
  body[data-preset="oled"] .search-box,
  body[data-preset="oled"] .pin,
  body[data-preset="oled"] .gear-btn {{ background: #000000 !important; border-color: rgba(255,255,255,0.18); box-shadow: none; backdrop-filter: none; -webkit-backdrop-filter: none; }}
</style>
</head>
<body data-preset="{preset}">
  <button class="gear-btn" title="Customize Home Page" onclick="openCustomize()">⚙️</button>

  <div class="brand">
    <div class="brand-row">
      {logo}
      <h1 id="homeHeading">{home_title_html}</h1>
    </div>
    <div class="brand-badge">Pure Rust · Private · Zero Tracking</div>
  </div>
  <div class="search-box" id="searchBox">
    <span>🛡️</span>
    <input id="q" placeholder="Search privately or enter a web address..." autofocus />
  </div>

  <div class="pins" id="pinsGrid"></div>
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
        logo = KIRO_LOGO_SVG,
        home_title_html = home_title_html,
        pinned_json = pinned_json,
        home_title_json = home_title_json,
        home_url_json = home_url_json,
        show_search = cfg.show_newtab_search,
        show_pins = cfg.show_newtab_pins
    )
}
