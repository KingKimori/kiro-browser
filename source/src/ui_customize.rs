use crate::config::KiroConfig;

pub fn render_customize_html(cfg: &KiroConfig) -> String {
    let order_json = serde_json::to_string(&cfg.toolbar_order).unwrap_or_else(|_| "[]".to_string());
    let hidden_json = serde_json::to_string(&cfg.hidden_tools).unwrap_or_else(|_| "[]".to_string());
    let anim_scale = if cfg.animation_speed <= 0.0 { 0.0 } else { cfg.animation_speed };

    format!(
        r##"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>Customize Toolbar</title>
<style>
  :root {{
    --accent: {accent};
    --bg: {bg};
    --surface: {surface};
    --text: {text};
    --muted: {muted};
    --anim-scale: {anim_scale};
  }}
  * {{ box-sizing: border-box; user-select: none; }}
  html {{
    min-height: 100%;
    background: radial-gradient(circle at 20% 0%, color-mix(in srgb, var(--accent) 16%, var(--bg)) 0%, var(--bg) 55%);
    background-repeat: no-repeat;
    background-attachment: fixed;
    background-size: cover;
  }}
  body {{
    margin: 0; padding: 36px 40px 60px;
    background: transparent;
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif;
    min-height: 100vh;
    animation: pageIn calc(0.26s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1);
  }}
  @keyframes pageIn {{
    from {{ opacity: 0; transform: translateY(10px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  .wrap {{ max-width: 980px; margin: 0 auto; }}
  .head {{
    display: flex; align-items: flex-end; justify-content: space-between; gap: 16px;
    margin-bottom: 28px;
  }}
  h1 {{ margin: 0 0 6px; font-size: 28px; letter-spacing: -0.02em; }}
  .sub {{ margin: 0; color: var(--muted); font-size: 14px; }}
  .actions {{ display: flex; gap: 10px; }}
  .btn {{
    padding: 9px 18px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.22);
    background: rgba(255,255,255,0.08); color: var(--text); font-size: 13.5px; font-weight: 600;
    cursor: pointer; transition: transform calc(0.14s * var(--anim-scale)) ease, background 0.16s ease, border-color 0.16s ease;
  }}
  .btn:hover {{ background: rgba(255,255,255,0.16); transform: translateY(-1px); }}
  .btn.primary {{ background: var(--accent); color: #111; border-color: var(--accent); }}
  .btn.primary:hover {{ filter: brightness(1.06); }}

  .zone-label {{
    font-size: 12px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em;
    color: var(--accent); margin: 22px 0 10px; display: flex; align-items: center; gap: 8px;
  }}
  .toolbar-preview {{
    display: flex; align-items: center; gap: 10px; flex-wrap: wrap;
    padding: 16px 18px; border-radius: 16px;
    background: rgba(20, 24, 34, 0.72);
    border: 1.5px dashed rgba(255,255,255,0.28);
    min-height: 82px;
    transition: border-color 0.16s ease, background 0.16s ease;
  }}
  .toolbar-preview.drag-over {{
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 12%, rgba(20, 24, 34, 0.85));
  }}
  .locked-menu {{
    margin-left: auto;
    display: flex; flex-direction: column; align-items: center; gap: 4px;
    padding: 10px 14px; border-radius: 12px;
    border: 1px solid rgba(255,255,255,0.22);
    background: rgba(255,255,255,0.06);
    opacity: 0.75; cursor: not-allowed;
  }}
  .locked-menu span {{ font-size: 11px; color: var(--muted); font-weight: 600; }}

  .tray {{
    display: grid; grid-template-columns: repeat(auto-fill, minmax(126px, 1fr)); gap: 12px;
    padding: 20px; border-radius: 16px;
    background: var(--surface);
    border: 1.5px dashed rgba(255,255,255,0.18);
    min-height: 140px;
    transition: border-color 0.16s ease, background 0.16s ease;
  }}
  .tray.drag-over {{
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 10%, var(--surface));
  }}
  .tool-card {{
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 7px;
    padding: 14px 12px; min-width: 96px; border-radius: 13px;
    background: rgba(255,255,255,0.07);
    border: 1px solid rgba(255,255,255,0.18);
    cursor: grab;
    transition: transform calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), border-color 0.16s ease, box-shadow 0.16s ease, background 0.16s ease;
  }}
  .tool-card:hover {{
    transform: translateY(-2px) scale(1.03);
    border-color: var(--accent);
    box-shadow: 0 8px 20px rgba(0,0,0,0.32), 0 0 12px color-mix(in srgb, var(--accent) 30%, transparent);
    background: rgba(255,255,255,0.12);
  }}
  .tool-card.dragging {{ opacity: 0.45; cursor: grabbing; }}
  .tool-card.drop-target {{
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent);
    transform: scale(1.05);
  }}
  .tool-icon {{ font-size: 24px; line-height: 1; }}
  .tool-label {{ font-size: 12.5px; font-weight: 600; color: var(--text); text-align: center; }}
  .empty-hint {{ color: var(--muted); font-size: 13px; align-self: center; grid-column: 1 / -1; text-align: center; }}
  .tip {{
    margin-top: 18px; color: var(--muted); font-size: 12.5px;
  }}
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <div>
        <h1>Customize Toolbar</h1>
        <p class="sub">Drag tools onto the toolbar to show or reorder them. Drop tools into <b>More Tools</b> to move them inside the ≡ Menu.</p>
      </div>
      <div class="actions">
        <button class="btn" onclick="resetDefaults()">Reset Defaults</button>
        <button class="btn primary" onclick="finish()">Done</button>
      </div>
    </div>

    <div class="zone-label">Active Toolbar</div>
    <div class="toolbar-preview" id="activeZone"></div>

    <div class="zone-label">More Tools (Lives inside ≡ Menu when placed here)</div>
    <div class="tray" id="hiddenZone"></div>

    <p class="tip">Tip: Settings &amp; Print are always available inside the locked <b>≡ Menu</b> on the far right.</p>
  </div>

<script>
  const DEFAULT_ORDER = ['profiles', 'split', 'zoom', 'notes', 'private', 'history', 'downloads'];
  const TOOLS = {{
    profiles:  {{ icon: '🗂️', label: 'Profiles' }},
    split:     {{ icon: '🪟', label: 'Split' }},
    zoom:      {{ icon: '🔍', label: 'Zoom' }},
    notes:     {{ icon: '🗒️', label: 'Notes' }},
    private:   {{ icon: '👻', label: 'Private' }},
    history:   {{ icon: '🕒', label: 'History' }},
    downloads: {{ icon: '⬇️', label: 'Downloads' }},
  }};

  function normalizeKey(k) {{
    if (k === 'workspaces') return 'profiles';
    return k;
  }}

  let order = ({order_json}).map(normalizeKey).filter(k => !!TOOLS[k]);
  DEFAULT_ORDER.forEach(k => {{ if (!order.includes(k)) order.push(k); }});
  let hidden = new Set(({hidden_json}).map(normalizeKey).filter(k => !!TOOLS[k]));
  let dragKey = null;

  function send(cmd, extra = {{}}) {{
    if (window.ipc) window.ipc.postMessage(JSON.stringify(Object.assign({{ cmd }}, extra)));
  }}

  function save() {{
    send('save_toolbar_prefs', {{
      title: JSON.stringify(order),
      url: JSON.stringify(Array.from(hidden)),
    }});
  }}

  function makeCard(key, inActive) {{
    const def = TOOLS[key];
    const el = document.createElement('div');
    el.className = 'tool-card';
    el.draggable = true;
    el.dataset.key = key;

    const ic = document.createElement('div');
    ic.className = 'tool-icon';
    ic.textContent = def.icon;

    const lb = document.createElement('div');
    lb.className = 'tool-label';
    lb.textContent = def.label;

    el.appendChild(ic);
    el.appendChild(lb);

    el.ondragstart = (e) => {{
      dragKey = key;
      el.classList.add('dragging');
      if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move';
    }};
    el.ondragend = () => {{
      dragKey = null;
      document.querySelectorAll('.tool-card').forEach(c => c.classList.remove('dragging', 'drop-target'));
      document.querySelectorAll('.drag-over').forEach(z => z.classList.remove('drag-over'));
    }};

    if (inActive) {{
      el.ondragover = (e) => {{
        if (!dragKey || dragKey === key) return;
        e.preventDefault();
        e.stopPropagation();
        el.classList.add('drop-target');
      }};
      el.ondragleave = () => el.classList.remove('drop-target');
      el.ondrop = (e) => {{
        e.preventDefault();
        e.stopPropagation();
        el.classList.remove('drop-target');
        if (!dragKey || dragKey === key) return;
        hidden.delete(dragKey);
        const fromIdx = order.indexOf(dragKey);
        if (fromIdx !== -1) order.splice(fromIdx, 1);
        const toIdx = order.indexOf(key);
        order.splice(toIdx, 0, dragKey);
        dragKey = null;
        save();
        render();
      }};
    }}
    return el;
  }}

  function render() {{
    const activeZone = document.getElementById('activeZone');
    const hiddenZone = document.getElementById('hiddenZone');
    activeZone.textContent = '';
    hiddenZone.textContent = '';

    const activeKeys = order.filter(k => !hidden.has(k));
    activeKeys.forEach(k => activeZone.appendChild(makeCard(k, true)));

    const locked = document.createElement('div');
    locked.className = 'locked-menu';
    locked.innerHTML = '<div style="font-size:20px;font-weight:700;">≡</div><span>Menu (Locked)</span>';
    activeZone.appendChild(locked);

    const hiddenKeys = order.filter(k => hidden.has(k));
    if (hiddenKeys.length === 0) {{
      const emp = document.createElement('div');
      emp.className = 'empty-hint';
      emp.textContent = 'All tools are currently on your toolbar. Drag any tool here to tuck it inside ≡ Menu.';
      hiddenZone.appendChild(emp);
    }} else {{
      hiddenKeys.forEach(k => hiddenZone.appendChild(makeCard(k, false)));
    }}
  }}

  const activeZone = document.getElementById('activeZone');
  activeZone.ondragover = (e) => {{ if (dragKey) {{ e.preventDefault(); activeZone.classList.add('drag-over'); }} }};
  activeZone.ondragleave = () => activeZone.classList.remove('drag-over');
  activeZone.ondrop = (e) => {{
    e.preventDefault();
    activeZone.classList.remove('drag-over');
    if (!dragKey) return;
    hidden.delete(dragKey);
    const idx = order.indexOf(dragKey);
    if (idx !== -1) order.splice(idx, 1);
    order.push(dragKey);
    dragKey = null;
    save();
    render();
  }};

  const hiddenZone = document.getElementById('hiddenZone');
  hiddenZone.ondragover = (e) => {{ if (dragKey) {{ e.preventDefault(); hiddenZone.classList.add('drag-over'); }} }};
  hiddenZone.ondragleave = () => hiddenZone.classList.remove('drag-over');
  hiddenZone.ondrop = (e) => {{
    e.preventDefault();
    hiddenZone.classList.remove('drag-over');
    if (!dragKey) return;
    hidden.add(dragKey);
    dragKey = null;
    save();
    render();
  }};

  function resetDefaults() {{
    order = DEFAULT_ORDER.slice();
    hidden.clear();
    save();
    render();
  }}

  function finish() {{
    send('close_active_tab');
  }}

  render();
</script>
</body>
</html>"##,
        accent = cfg.theme.accent_color,
        bg = cfg.theme.bg_color,
        surface = cfg.theme.surface_color,
        text = cfg.theme.text_color,
        muted = cfg.theme.muted_color,
        anim_scale = anim_scale,
        order_json = order_json,
        hidden_json = hidden_json,
    )
}
