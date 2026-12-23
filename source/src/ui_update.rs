use crate::config::KiroConfig;

pub fn render_update_html(cfg: &KiroConfig) -> String {
    let ver = env!("CARGO_PKG_VERSION");
    format!(
        r##"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>Kiro Updates</title>
<style>
  :root {{
    --accent: {accent};
    --bg: {bg};
    --surface: {surface};
    --text: {text};
    --muted: {muted};
    --blue: #2563eb;
    --blue-light: #3b82f6;
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0; padding: 36px 24px;
    background: var(--bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif;
    display: flex; justify-content: center;
    min-height: 100vh;
  }}
  .wrap {{
    width: 100%; max-width: 680px;
  }}
  .header {{
    display: flex; align-items: center; justify-content: space-between;
    margin-bottom: 22px; gap: 12px; flex-wrap: wrap;
  }}
  h1 {{ margin: 0; font-size: 26px; letter-spacing: -0.3px; }}
  .badge {{
    display: inline-flex; align-items: center; gap: 6px;
    padding: 5px 12px; border-radius: 999px;
    font-size: 12.5px; font-weight: 600;
    background: rgba(255,255,255,0.08);
    border: 1px solid rgba(255,255,255,0.16);
    color: var(--text);
  }}
  .badge.available {{
    background: var(--blue);
    border-color: var(--blue-light);
    color: #fff;
    box-shadow: 0 4px 16px rgba(37, 99, 235, 0.45);
  }}
  .badge.uptodate {{
    background: rgba(34, 197, 94, 0.16);
    border-color: rgba(34, 197, 94, 0.45);
    color: #86efac;
  }}
  .card {{
    background: var(--surface);
    border: 1px solid rgba(255,255,255,0.12);
    border-radius: 16px;
    padding: 20px 22px;
    margin-bottom: 16px;
    box-shadow: 0 10px 28px rgba(0,0,0,0.28);
  }}
  .ver-row {{
    display: flex; gap: 16px; flex-wrap: wrap; margin-bottom: 16px;
  }}
  .ver-box {{
    flex: 1; min-width: 160px;
    padding: 12px 14px; border-radius: 12px;
    background: rgba(0,0,0,0.22);
    border: 1px solid rgba(255,255,255,0.10);
  }}
  .ver-lbl {{ font-size: 11.5px; color: var(--muted); margin-bottom: 4px; }}
  .ver-num {{ font-size: 20px; font-weight: 700; }}
  .actions {{
    display: flex; gap: 10px; flex-wrap: wrap; align-items: center;
  }}
  .btn {{
    padding: 10px 16px; border-radius: 10px;
    border: 1px solid rgba(255,255,255,0.20);
    background: rgba(255,255,255,0.08);
    color: var(--text); font-size: 13.5px; font-weight: 600;
    cursor: pointer; transition: transform 0.12s, background 0.14s, border-color 0.14s;
  }}
  .btn:hover {{ background: rgba(255,255,255,0.14); transform: translateY(-1px); }}
  .btn:disabled {{ opacity: 0.55; cursor: not-allowed; transform: none; }}
  .btn.blue {{
    background: var(--blue); border-color: var(--blue-light); color: #fff;
    box-shadow: 0 6px 18px rgba(37, 99, 235, 0.35);
  }}
  .btn.blue:hover {{ background: var(--blue-light); }}
  .status-line {{
    margin-top: 12px; font-size: 13px; color: var(--muted); min-height: 20px;
  }}
  .status-line.ok {{ color: #86efac; }}
  .status-line.err {{ color: #fca5a5; }}
  .notes {{
    white-space: pre-wrap; font-size: 13px; line-height: 1.55;
    color: rgba(255,255,255,0.88);
    background: rgba(0,0,0,0.22);
    border: 1px solid rgba(255,255,255,0.10);
    border-radius: 12px; padding: 14px;
    max-height: 300px; overflow-y: auto;
  }}
  h2 {{ margin: 0 0 10px; font-size: 15px; color: var(--accent); }}
  .sub {{ color: var(--muted); font-size: 13px; margin-bottom: 14px; }}
</style>
</head>
<body>
  <div class="wrap">
    <div class="header">
      <h1>Software Update</h1>
      <span class="badge" id="statusBadge">Checking…</span>
    </div>

    <div class="card">
      <div class="ver-row">
        <div class="ver-box">
          <div class="ver-lbl">Installed Version</div>
          <div class="ver-num" id="curVer">v{ver}</div>
        </div>
        <div class="ver-box">
          <div class="ver-lbl">Latest Release</div>
          <div class="ver-num" id="latVer">—</div>
        </div>
      </div>
      <div class="sub" id="summaryText">Checking GitHub Releases for Kiro Web Browser…</div>
      <div class="actions">
        <button class="btn blue" id="installBtn" style="display:none;" onclick="installUpdate()">Download &amp; Install Update</button>
        <button class="btn" id="checkBtn" onclick="checkNow()">Check Again</button>
        <button class="btn" id="ghBtn" style="display:none;" onclick="openGh()">View on GitHub</button>
      </div>
      <div class="status-line" id="statusLine"></div>
    </div>

    <div class="card" id="notesCard" style="display:none;">
      <h2>What's New</h2>
      <div class="notes" id="notesBody"></div>
    </div>
  </div>

<script>
  let currentInfo = null;
  function send(cmd, extra = {{}}) {{
    window.ipc.postMessage(JSON.stringify(Object.assign({{ cmd }}, extra)));
  }}
  function checkNow() {{
    const s = document.getElementById('statusLine');
    s.className = 'status-line';
    s.textContent = 'Checking GitHub Releases…';
    document.getElementById('checkBtn').disabled = true;
    send('check_updates');
  }}
  function installUpdate() {{
    const btn = document.getElementById('installBtn');
    const s = document.getElementById('statusLine');
    btn.disabled = true;
    btn.textContent = 'Downloading & Installing…';
    s.className = 'status-line';
    s.textContent = 'Downloading the latest release from GitHub. Kiro will restart automatically once installed.';
    send('install_update');
  }}
  function openGh() {{
    if (currentInfo && currentInfo.html_url) {{
      send('open_url_new_tab', {{ url: currentInfo.html_url }});
    }}
  }}
  window.updateStatus = function(info) {{
    currentInfo = info;
    document.getElementById('checkBtn').disabled = false;
    const badge = document.getElementById('statusBadge');
    const curEl = document.getElementById('curVer');
    const latEl = document.getElementById('latVer');
    const sum = document.getElementById('summaryText');
    const inst = document.getElementById('installBtn');
    const gh = document.getElementById('ghBtn');
    const nc = document.getElementById('notesCard');
    const nb = document.getElementById('notesBody');
    const sl = document.getElementById('statusLine');

    curEl.textContent = 'v' + (info.current_version || '{ver}');
    latEl.textContent = info.latest_version ? ('v' + info.latest_version) : '—';

    if (info.error) {{
      badge.className = 'badge';
      badge.textContent = 'Offline / Unchecked';
      sum.textContent = 'Could not reach GitHub Releases right now.';
      sl.className = 'status-line err';
      sl.textContent = info.error;
      inst.style.display = 'none';
      gh.style.display = (info.html_url ? 'inline-flex' : 'none');
      return;
    }}

    if (info.available) {{
      badge.className = 'badge available';
      badge.textContent = 'Update Available · v' + info.latest_version;
      sum.textContent = "You're on v" + info.current_version + ". A new release (v" + info.latest_version + ") is ready to download and install.";
      inst.style.display = 'inline-flex';
      inst.disabled = false;
      inst.textContent = 'Download & Install v' + info.latest_version;
      gh.style.display = (info.html_url ? 'inline-flex' : 'none');
      sl.className = 'status-line';
      sl.textContent = info.asset_name ? ('Package: ' + info.asset_name) : 'Opens the release download page.';
    }} else {{
      badge.className = 'badge uptodate';
      badge.textContent = 'Up to Date';
      sum.textContent = "You're running the latest version of Kiro Web Browser (v" + info.current_version + ").";
      inst.style.display = 'none';
      gh.style.display = (info.html_url ? 'inline-flex' : 'none');
      sl.className = 'status-line ok';
      sl.textContent = 'No updates needed.';
    }}

    if (info.release_notes && info.release_notes.trim()) {{
      nc.style.display = 'block';
      nb.textContent = info.release_notes;
    }} else {{
      nc.style.display = 'none';
    }}
  }};
  window.onUpdateProgress = function(msg, isErr) {{
    const sl = document.getElementById('statusLine');
    const inst = document.getElementById('installBtn');
    sl.className = 'status-line' + (isErr ? ' err' : ' ok');
    sl.textContent = msg;
    if (isErr && inst) {{
      inst.disabled = false;
      inst.textContent = 'Retry Update';
    }}
  }};
  send('request_update_info');
</script>
</body>
</html>"##,
        accent = cfg.theme.accent_color,
        bg = cfg.theme.bg_color,
        surface = cfg.theme.surface_color,
        text = cfg.theme.text_color,
        muted = cfg.theme.muted_color,
        ver = ver,
    )
}
