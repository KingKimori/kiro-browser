use crate::config::{load_history, KiroConfig};

pub fn render_history_html(cfg: &KiroConfig) -> String {
    let items_json = serde_json::to_string(&load_history()).unwrap_or_else(|_| "[]".to_string());
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>History</title>
<style>
  :root {{
    --bg: {bg};
    --surface: {surface};
    --text: {text};
    --muted: {muted};
    --accent: {accent};
  }}
  body {{
    margin: 0; padding: 36px 28px;
    background: var(--bg); color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", sans-serif;
  }}
  .wrap {{ max-width: 760px; margin: 0 auto; }}
  .head {{ display: flex; align-items: center; justify-content: space-between; margin-bottom: 18px; }}
  .btn {{
    padding: 8px 14px; border-radius: 8px; border: 1px solid var(--accent);
    background: transparent; color: var(--accent); font-weight: 600; cursor: pointer;
  }}
  .item {{
    display: flex; justify-content: space-between; gap: 16px;
    padding: 12px 14px; border-radius: 10px; background: var(--surface);
    border: 1px solid rgba(255,255,255,0.10);
    margin-bottom: 8px; cursor: pointer;
  }}
  .item:hover {{ outline: 1px solid var(--accent); }}
  .url {{ color: var(--muted); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 340px; }}
</style>
</head>
<body data-preset="{preset}">
  <div class="wrap">
    <div class="head">
      <h1 style="margin:0;">Browsing History</h1>
      <button class="btn" onclick="clearHist()">Clear All History</button>
    </div>
    <div id="list"></div>
  </div>
<script>
  const items = {items_json};
  const list = document.getElementById('list');
  if (!items.length) {{
    list.innerHTML = '<p style="color:var(--muted)">No browsing history yet.</p>';
  }} else {{
    items.forEach(h => {{
      const el = document.createElement('div');
      el.className = 'item';
      el.onclick = () => window.ipc.postMessage(JSON.stringify({{ cmd: 'navigate', url: h.url }}));
      const t = document.createElement('span');
      t.textContent = h.title || h.url;
      const u = document.createElement('span');
      u.className = 'url';
      u.textContent = h.url;
      el.appendChild(t);
      el.appendChild(u);
      list.appendChild(el);
    }});
  }}
  function clearHist() {{
    window.ipc.postMessage(JSON.stringify({{ cmd: 'clear_history' }}));
    list.innerHTML = '<p style="color:var(--muted)">History cleared.</p>';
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
</script>
</body>
</html>"#,
        bg = cfg.theme.bg_color,
        surface = cfg.theme.surface_color,
        text = cfg.theme.text_color,
        muted = cfg.theme.muted_color,
        accent = cfg.theme.accent_color,
        preset = cfg.theme.preset,
        items_json = items_json
    )
}
