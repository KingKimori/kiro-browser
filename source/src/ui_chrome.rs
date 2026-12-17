use crate::config::KiroConfig;

pub fn render_chrome_html(cfg: &KiroConfig) -> String {
    let tab_radius = match cfg.tab_style.as_str() {
        "pill" => "18px",
        "sharp" => "3px",
        _ => "9px",
    };
    let is_side = cfg.tab_position == "left" || cfg.tab_position == "right";
    let show_bm = if cfg.show_bookmarks_bar { "flex" } else { "none" };
    let show_priv = if cfg.show_private_btn { "inline-flex" } else { "none" };
    let show_hist = if cfg.show_history_btn { "inline-flex" } else { "none" };

    let body_justify = if cfg.tab_position == "bottom" {
        "flex-end"
    } else {
        "flex-start"
    };
    let body_align = if cfg.tab_position == "right" {
        "flex-end"
    } else {
        "flex-start"
    };
    let shell_w = if is_side { "250px" } else { "100%" };
    let shell_h = if is_side { "100vh" } else { "auto" };
    let anim_scale = if cfg.animation_speed <= 0.0 { 0.0 } else { cfg.animation_speed };
    let anim_body_class = if cfg.animation_speed <= 0.0 { "no-anim" } else { "" };

    format!(
        r##"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<style>
  :root {{
    --accent: {accent};
    --bg: {bg};
    --surface: {surface};
    --text: {text};
    --muted: {muted};
    --border: rgba(255,255,255,0.20);
    --tab-radius: {tab_radius};
    --ui-scale: {ui_scale};
    --anim-scale: {anim_scale};
  }}
  body.no-anim *, body.no-anim *::before, body.no-anim *::after {{ transition-duration: 0s !important; animation-duration: 0s !important; }}
  @keyframes tabPopIn {{
    from {{ opacity: 0; transform: translateY(-6px) scale(0.93); }}
    to {{ opacity: 1; transform: translateY(0) scale(1); }}
  }}
  @keyframes menuReveal {{
    from {{ opacity: 0; transform: translateY(-6px) scale(0.96); }}
    to {{ opacity: 1; transform: translateY(0) scale(1); }}
  }}
  @keyframes modalReveal {{
    from {{ opacity: 0; transform: translate(-50%, -10px) scale(0.96); }}
    to {{ opacity: 1; transform: translate(-50%, 0) scale(1); }}
  }}
  @keyframes badgePop {{
    from {{ opacity: 0; transform: scale(0.75); }}
    to {{ opacity: 1; transform: scale(1); }}
  }}
  * {{ box-sizing: border-box; user-select: none; -webkit-user-select: none; }}
  input, select, textarea {{ user-select: text !important; -webkit-user-select: text !important; pointer-events: auto !important; }}
  html, body {{
    margin: 0; padding: 0;
    background: transparent;
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif;
    overflow: hidden;
    width: 100vw;
    height: 100vh;
    display: flex;
    flex-direction: column;
    justify-content: {body_justify};
    align-items: {body_align};
  }}
  .chrome-shell {{
    width: {shell_w};
    height: {shell_h};
    background:
      linear-gradient(180deg, rgba(255,255,255,0.16) 0%, rgba(255,255,255,0.03) 55%, rgba(255,255,255,0.07) 100%),
      rgba(20, 24, 34, 0.72);
    backdrop-filter: blur(34px) saturate(210%);
    -webkit-backdrop-filter: blur(34px) saturate(210%);
    border-bottom: 1px solid rgba(255,255,255,0.22);
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.34), inset 0 -1px 0 rgba(0,0,0,0.26);
    display: flex;
    flex-direction: column;
    position: relative;
    overflow: hidden;
    z-index: 2;
  }}
  .chrome-bg-layer {{
    position: absolute;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    background-size: cover;
    background-position: center;
    background-repeat: no-repeat;
    opacity: 0.86;
  }}
  .chrome-bg-layer::after {{
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, rgba(10, 14, 22, 0.34) 0%, rgba(10, 14, 22, 0.48) 100%);
  }}
  .chrome-shell > .tabbar, .chrome-shell > .navbar, .chrome-shell > .bookmarks {{
    position: relative;
    z-index: 1;
  }}
  .tabbar {{
    display: flex;
    align-items: center;
    flex-direction: {tab_dir};
    gap: calc(6px * var(--ui-scale));
    padding: calc(4px * var(--ui-scale)) 10px;
    height: {tabbar_h};
    overflow-x: auto;
    overflow-y: {tab_ov_y};
  }}
  .tab {{
    display: flex; align-items: center; gap: 8px;
    height: calc(36px * var(--ui-scale));
    min-width: {tab_min_w}; max-width: {tab_max_w};
    width: {tab_w};
    padding: 0 calc(12px * var(--ui-scale));
    border-radius: var(--tab-radius);
    background: rgba(14, 18, 28, 0.52); color: rgba(255, 255, 255, 0.90);
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.78);
    backdrop-filter: blur(16px); -webkit-backdrop-filter: blur(16px);
    font-size: calc(13.5px * var(--ui-scale)); cursor: grab;
    border: 1px solid rgba(255,255,255,0.16);
    flex-shrink: 0;
    position: relative;
    transition: transform calc(0.22s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), background calc(0.18s * var(--anim-scale)) ease, border-color calc(0.18s * var(--anim-scale)) ease, box-shadow calc(0.20s * var(--anim-scale)) ease;
  }}
  .tab.tab-enter {{
    animation: tabPopIn calc(0.22s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .tab:hover {{ background: rgba(20, 26, 40, 0.72); color: #ffffff; border-color: rgba(255,255,255,0.28); }}
  .tab.active {{
    background: linear-gradient(155deg, color-mix(in srgb, var(--accent) 32%, #1c2234) 0%, color-mix(in srgb, var(--accent) 16%, #101420) 100%);
    color: #ffffff;
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.85);
    border: 1.5px solid var(--accent);
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.35), 0 6px 16px rgba(0,0,0,0.38), 0 0 0 1px var(--accent);
    font-weight: 600;
  }}
  .tab.split-partner {{
    background: rgba(96, 165, 250, 0.12);
    color: rgba(255, 255, 255, 0.78);
    border: 1.5px dashed rgba(96, 165, 250, 0.75);
    box-shadow: inset 0 1px 0 rgba(147,197,253,0.18);
  }}
  .split-badge {{
    font-size: calc(10px * var(--ui-scale));
    font-weight: 700;
    padding: 1px 5px;
    border-radius: 5px;
    letter-spacing: 0.3px;
    flex-shrink: 0;
    animation: badgePop calc(0.20s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1);
    transition: all calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .split-badge.focused {{
    background: var(--accent);
    color: #111111;
  }}
  .split-badge.unfocused {{
    background: rgba(96, 165, 250, 0.25);
    color: #93C5FD;
    border: 1px solid rgba(96, 165, 250, 0.5);
  }}
  .tab.dragging {{
    z-index: 10;
    cursor: grabbing;
    transition: none;
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.45), 0 10px 26px rgba(0,0,0,0.48), 0 0 0 1.5px var(--accent);
  }}
  .tab-title {{ flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; pointer-events: none; }}
  .tab.sleeping {{ opacity: 0.72; border-style: dotted; }}
  .kiro-toast {{
    position: fixed; bottom: 18px; left: 50%; transform: translateX(-50%) translateY(14px);
    z-index: 60; padding: 8px 16px; border-radius: 18px;
    background: rgba(18, 22, 32, 0.94); border: 1px solid var(--accent);
    color: #fff; font-size: 12.5px; font-weight: 500;
    box-shadow: 0 10px 26px rgba(0,0,0,0.45);
    opacity: 0; pointer-events: none;
    transition: opacity calc(0.18s * var(--anim-scale)) ease, transform calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
    max-width: 82vw; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }}
  .kiro-toast.show {{ opacity: 1; transform: translateX(-50%) translateY(0); }}
  .kiro-toast.err {{ border-color: #ff6b6b; color: #ffd4d4; }}
  .tab-audio {{
    display: inline-flex; align-items: center; justify-content: center;
    font-size: calc(13px * var(--ui-scale)); line-height: 1;
    padding: 2px 4px; border-radius: 5px; flex-shrink: 0;
    cursor: pointer; opacity: 0.9;
    transition: background calc(0.14s * var(--anim-scale)) ease, transform calc(0.14s * var(--anim-scale)) ease;
  }}
  .tab-audio:hover {{ opacity: 1; background: rgba(255,255,255,0.22); transform: scale(1.1); }}
  .tab-audio.muted {{ color: #ff6b6b; }}
  .tab-close {{ opacity: 0.78; font-size: calc(15px * var(--ui-scale)); line-height: 1; padding: 2px 4px; border-radius: 5px; color: #ffffff; }}
  .tab-close:hover {{ opacity: 1; background: rgba(255,255,255,0.24); }}
  .new-tab-btn {{
    width: calc(32px * var(--ui-scale)); height: calc(32px * var(--ui-scale)); border-radius: 10px; border: 1px solid rgba(255,255,255,0.20);
    background: rgba(14, 18, 28, 0.56); color: rgba(255, 255, 255, 0.94);
    text-shadow: 0 1px 2px rgba(0,0,0,0.7); font-size: calc(20px * var(--ui-scale)); cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    transition: background calc(0.16s * var(--anim-scale)) ease, border-color calc(0.16s * var(--anim-scale)) ease, transform calc(0.14s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .new-tab-btn:hover {{ background: rgba(22, 28, 42, 0.78); border-color: rgba(255,255,255,0.32); color: #ffffff; transform: translateY(-1px); }}
  .new-tab-btn:active {{ transform: scale(0.94); }}
  .navbar {{
    display: flex; align-items: center; gap: 6px;
    padding: calc(4px * var(--ui-scale)) 10px; height: calc(40px * var(--ui-scale));
    flex-wrap: {nav_wrap}; overflow: hidden; width: 100%;
  }}
  .nav-btn {{
    width: calc(30px * var(--ui-scale)); height: calc(30px * var(--ui-scale)); border-radius: 10px; border: 1px solid rgba(255,255,255,0.18);
    background: rgba(14, 18, 28, 0.56); color: rgba(255, 255, 255, 0.94); font-size: calc(15px * var(--ui-scale)); cursor: pointer;
    text-shadow: 0 1px 2px rgba(0,0,0,0.65);
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    box-shadow: inset 0 1px 0 rgba(255,255,255,0.22);
    transition: background calc(0.16s * var(--anim-scale)) ease, border-color calc(0.16s * var(--anim-scale)) ease, transform calc(0.14s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), box-shadow calc(0.16s * var(--anim-scale)) ease;
  }}
  .nav-btn:hover {{ background: rgba(24, 30, 44, 0.78); border-color: rgba(255,255,255,0.32); transform: translateY(-1px); color: #ffffff; }}
  .nav-btn:active {{ transform: scale(0.94); }}
  .nav-btn.on {{ background: rgba(212,175,55,0.28); border-color: var(--accent); color: var(--accent); }}
  .zoom-pill {{
    width: auto; min-width: calc(30px * var(--ui-scale)); padding: 0 calc(8px * var(--ui-scale));
    font-size: calc(12.5px * var(--ui-scale)); gap: 4px;
  }}
  .url-wrap {{
    flex: 1 1 140px; min-width: 100px; display: flex; align-items: center; gap: 6px;
    height: calc(30px * var(--ui-scale)); padding: 0 10px;
    overflow: hidden;
    border-radius: calc(15px * var(--ui-scale));
    background: linear-gradient(155deg, rgba(22, 27, 40, 0.74) 0%, rgba(14, 18, 28, 0.64) 100%);
    border: 1px solid rgba(255,255,255,0.28);
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.34), inset 0 -1px 0 rgba(0,0,0,0.22), 0 4px 14px rgba(0,0,0,0.26);
    backdrop-filter: blur(24px) saturate(200%);
    -webkit-backdrop-filter: blur(24px) saturate(200%);
  }}
  .url-wrap:focus-within {{ border-color: var(--accent); box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.40), 0 0 0 2px rgba(212,175,55,0.26); }}
  .url-input {{
    flex: 1 1 0; min-width: 0; width: 0; border: none; outline: none; background: transparent;
    color: #ffffff; text-shadow: 0 1px 2px rgba(0,0,0,0.55); font-size: calc(13px * var(--ui-scale));
    overflow: hidden; text-overflow: ellipsis;
  }}
  .url-input::placeholder {{ color: rgba(255, 255, 255, 0.68); }}
  .pin-btn {{
    border: none; background: transparent; color: rgba(255,255,255,0.82);
    font-size: calc(14px * var(--ui-scale)); cursor: pointer; padding: 2px 4px; border-radius: 6px;
    flex-shrink: 0;
  }}
  .pin-btn:hover {{ color: var(--accent); background: rgba(255,255,255,0.16); }}
  .pin-btn.pinned {{ color: var(--accent); }}
  .ws-btn {{
    height: calc(29px * var(--ui-scale)); min-width: calc(34px * var(--ui-scale)); padding: 0 10px; border-radius: 14px;
    border: 1px solid rgba(255,255,255,0.24);
    background: linear-gradient(155deg, rgba(22, 27, 40, 0.74) 0%, rgba(14, 18, 28, 0.64) 100%);
    color: #ffffff; text-shadow: 0 1px 2px rgba(0,0,0,0.65);
    box-shadow: inset 0 1px 0 rgba(255,255,255,0.28);
    font-size: calc(12.5px * var(--ui-scale)); cursor: pointer; max-width: 150px;
    display: inline-flex; align-items: center; justify-content: center; gap: 5px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis; flex-shrink: 0;
  }}
  .ws-btn:hover {{ border-color: var(--accent); }}
  .bookmarks {{
    display: {show_bm}; align-items: center; gap: 6px;
    padding: calc(2px * var(--ui-scale)) 10px calc(4px * var(--ui-scale)); height: calc(24px * var(--ui-scale)); overflow-x: auto;
  }}
  .bm {{
    display: inline-flex; align-items: center; gap: 5px;
    font-size: calc(12px * var(--ui-scale)); color: rgba(255, 255, 255, 0.94);
    background: rgba(14, 18, 28, 0.48);
    border: 1px solid rgba(255, 255, 255, 0.14);
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.85);
    padding: calc(2px * var(--ui-scale)) 8px; border-radius: 7px;
    cursor: pointer; white-space: nowrap; flex-shrink: 0;
  }}
  .bm:hover, .bm.open {{ background: rgba(22, 28, 42, 0.78); color: #ffffff; border-color: rgba(255,255,255,0.28); }}
  .bm.bm-dragging {{ opacity: 0.45; cursor: grabbing; }}
  .bm.drop-target {{
    border-color: var(--accent) !important;
    background: color-mix(in srgb, var(--accent) 28%, rgba(22,28,42,0.88)) !important;
    box-shadow: 0 0 0 2px var(--accent);
    transform: scale(1.04);
  }}
  .bookmarks.drop-target-bar {{
    outline: 1.5px dashed var(--accent);
    outline-offset: -2px;
    border-radius: 6px;
  }}
  .bm-folder {{ color: #ffffff; font-weight: 500; }}
  .emoji-preview-row {{
    display: flex; align-items: center; gap: 8px; margin-bottom: 6px;
  }}
  .emoji-preview-badge {{
    width: 34px; height: 34px; border-radius: 9px;
    border: 1.5px solid var(--accent);
    background: rgba(10,12,18,0.7);
    display: inline-flex; align-items: center; justify-content: center;
    font-size: 19px; flex-shrink: 0;
  }}
  .emoji-grid {{
    display: grid; grid-template-columns: repeat(9, 1fr); gap: 4px;
    max-height: 150px; overflow-y: auto;
    padding: 6px; border-radius: 10px;
    border: 1px solid rgba(255,255,255,0.16);
    background: rgba(10,12,18,0.58);
  }}
  .emoji-opt {{
    height: 30px; border-radius: 6px; border: 1px solid transparent;
    background: transparent; font-size: 16px; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
    transition: background calc(0.12s * var(--anim-scale)) ease, transform calc(0.12s * var(--anim-scale)) ease;
  }}
  .emoji-opt:hover {{ background: rgba(255,255,255,0.16); transform: scale(1.12); }}
  .emoji-opt.selected {{ background: color-mix(in srgb, var(--accent) 32%, transparent); border-color: var(--accent); }}
  .bm-del {{ opacity: 0; font-size: 12px; line-height: 1; padding: 1px 4px; border-radius: 4px; color: var(--muted); margin-left: 2px; }}
  .bm:hover .bm-del {{ opacity: 0.85; }}
  .bm-del:hover {{ opacity: 1 !important; background: rgba(255,80,80,0.25); color: #ff6b6b; }}
  .bm-hint {{ font-size: 11px; color: var(--muted); opacity: 0.65; pointer-events: none; }}

  .drag-detach-pill {{
    display: none;
    position: fixed;
    z-index: 40;
    left: 50%;
    top: 70px;
    transform: translateX(-50%);
    padding: 7px 14px;
    border-radius: 18px;
    background: rgba(26, 30, 42, 0.85);
    backdrop-filter: blur(22px);
    -webkit-backdrop-filter: blur(22px);
    border: 1px solid var(--accent);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 500;
    box-shadow: 0 10px 26px rgba(0,0,0,0.45);
    pointer-events: none;
  }}
  .drag-detach-pill.show {{ display: block; }}

  .overlay-backdrop {{
    display: none;
    position: fixed;
    inset: 0;
    z-index: 10;
    background: transparent;
  }}
  .overlay-backdrop.show {{ display: block; }}

  .floating-menu {{
    display: none;
    position: fixed;
    z-index: 20;
    min-width: 245px;
    max-width: 320px;
    max-height: 460px;
    overflow-y: auto;
    background: linear-gradient(155deg, rgba(42, 48, 66, 0.86) 0%, rgba(20, 24, 34, 0.90) 100%);
    backdrop-filter: blur(34px) saturate(210%);
    -webkit-backdrop-filter: blur(34px) saturate(210%);
    border: 1px solid rgba(255,255,255,0.26);
    border-radius: 14px;
    padding: 8px;
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.32), 0 18px 44px rgba(0,0,0,0.58);
  }}
  .floating-menu.show {{ display: block; animation: menuReveal calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1); transform-origin: top center; }}
  .menu-item {{
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 7px 10px; border-radius: 8px; font-size: 12.5px; color: var(--text);
    cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    transition: background calc(0.14s * var(--anim-scale)) ease, transform calc(0.14s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .menu-item:hover {{ background: rgba(255,255,255,0.14); transform: translateX(2px); }}
  .menu-item.danger {{ color: #ff6b6b; }}
  .menu-sep {{ height: 1px; background: rgba(255,255,255,0.14); margin: 6px 4px; }}
  .menu-empty {{ padding: 6px 10px; font-size: 12px; color: var(--muted); }}
  .pop-form {{ padding: 6px 4px 2px; display: flex; flex-direction: column; gap: 6px; }}
  .pop-row {{ display: flex; gap: 6px; align-items: center; }}
  .pop-inp {{
    flex: 1; padding: 6px 9px; border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.22);
    background: rgba(10,12,18,0.65); color: var(--text); font-size: 12.5px; outline: none;
  }}
  .pop-inp:focus {{ border-color: var(--accent); }}
  .pop-btn {{
    padding: 6px 11px; border-radius: 8px; border: 1px solid var(--accent);
    background: var(--accent); color: #111; font-size: 12px; font-weight: 600; cursor: pointer;
  }}
  .pop-sel {{
    width: 100%; padding: 6px 8px; border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.22);
    background: rgba(10,12,18,0.65); color: var(--text); font-size: 12px;
  }}

  .modal-card {{
    display: none;
    position: fixed;
    z-index: 30;
    top: 114px;
    left: 50%;
    transform: translateX(-50%);
    width: 360px;
    background: linear-gradient(155deg, rgba(42, 48, 66, 0.90) 0%, rgba(20, 24, 34, 0.94) 100%);
    backdrop-filter: blur(34px) saturate(210%);
    -webkit-backdrop-filter: blur(34px) saturate(210%);
    border: 1px solid var(--accent);
    border-radius: 16px;
    padding: 16px;
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.32), 0 18px 46px rgba(0,0,0,0.62);
  }}
  .modal-card.show {{ display: block; animation: modalReveal calc(0.20s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1); }}
  .modal-title {{ font-size: 14px; font-weight: 600; margin-bottom: 10px; color: var(--text); }}
  .modal-field {{ margin-bottom: 10px; }}
  .modal-field label {{ display: block; font-size: 11.5px; color: var(--muted); margin-bottom: 4px; }}
  .modal-field input, .modal-field select {{
    width: 100%; padding: 7px 10px; border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.22); background: rgba(10,12,18,0.65); color: var(--text);
    font-size: 13px; outline: none;
  }}
  .modal-field input:focus, .modal-field select:focus {{ border-color: var(--accent); }}
  .modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; margin-top: 12px; flex-wrap: wrap; }}
  .mbtn {{
    padding: 6px 12px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.22);
    background: rgba(255,255,255,0.08); color: var(--text); font-size: 12.5px; cursor: pointer;
  }}
  .mbtn.primary {{ background: var(--accent); color: #111; border-color: var(--accent); font-weight: 600; }}
  .mbtn.danger {{ color: #ff6b6b; border-color: rgba(255,107,107,0.4); }}

  body[data-preset="oled"] .chrome-shell {{
    background: #000000;
    border-bottom-color: rgba(255,255,255,0.14);
    box-shadow: none;
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }}
  body[data-preset="oled"] .tab {{ background: #080808; border-color: rgba(255,255,255,0.14); }}
  body[data-preset="oled"] .tab.active {{ background: color-mix(in srgb, var(--accent) 26%, #000000); border: 1.5px solid var(--accent); box-shadow: 0 0 0 1px var(--accent); color: #ffffff; }}
  body[data-preset="oled"] .tab.split-partner {{ background: rgba(96, 165, 250, 0.10); border: 1.5px dashed rgba(96, 165, 250, 0.72); color: rgba(255, 255, 255, 0.78); box-shadow: none; }}
  body[data-preset="oled"] .new-tab-btn, body[data-preset="oled"] .nav-btn, body[data-preset="oled"] .url-wrap, body[data-preset="oled"] .ws-btn, body[data-preset="oled"] .bm {{
    background: #080808; border-color: rgba(255,255,255,0.16); box-shadow: none;
  }}
  {custom_css}
</style>
</head>
<body data-preset="{preset}" class="{anim_body_class}">
  <div class="chrome-shell" id="chromeShell">
    <div class="chrome-bg-layer" id="chromeBgLayer"></div>
    <div class="tabbar" id="tabbar"></div>
    <div class="navbar">
      <button class="nav-btn" title="Back" onclick="send('go_back')">←</button>
      <button class="nav-btn" title="Forward" onclick="send('go_forward')">→</button>
      <button class="nav-btn" title="Reload" onclick="send('reload')">↻</button>
      <div class="url-wrap">
        <span title="Kiro Shield Active">🛡️</span>
        <input class="url-input" id="urlInput" placeholder="Search with Startpage or enter URL..." />
        <button class="pin-btn" title="Autofill Password" onclick="send('autofill_password')">🔑</button>
        <button class="pin-btn" id="pinBookmarkBtn" title="Pin / Manage Bookmark" onclick="openPinModal()">☆</button>
      </div>
      <button class="ws-btn" id="workspaceBtn" title="Workspaces" onclick="openWorkspaceMenu(this)">🗂️</button>
      <button class="nav-btn" id="splitBtn" title="Split Screen (View two tabs side-by-side)" onclick="openSplitMenu(this)">🪟</button>
      <button class="nav-btn zoom-pill" id="zoomBtn" title="Page Zoom (Cmd +/-/0)" onclick="openZoomMenu(this)">🔍</button>
      <button class="nav-btn" style="display:{show_priv};" title="New Private Window" onclick="send('new_private_window')">👻</button>
      <button class="nav-btn" style="display:{show_hist};" title="History" onclick="send('open_history')">🕒</button>
      <button class="nav-btn" id="dlBtn" title="Downloads" onclick="openDownloadsMenu(this)">⬇️</button>
      <button class="nav-btn" title="Settings" onclick="send('open_settings')">⚙️</button>
    </div>
    <div class="bookmarks" id="bookmarks"></div>
  </div>

  <div class="drag-detach-pill" id="dragDetachPill">↗ Drop outside tab bar to open in new window</div>
  <div class="kiro-toast" id="kiroToast"></div>
  <div class="overlay-backdrop" id="overlayBackdrop" onclick="closeOverlays()"></div>
  <div class="floating-menu" id="floatingMenu"></div>
  <div class="modal-card" id="modalCard">
    <div class="modal-title" id="modalTitle">Bookmark</div>
    <div class="modal-field" id="modalNameWrap">
      <label id="modalNameLabel">Name</label>
      <input id="modalNameInput" type="text" />
    </div>
    <div class="modal-field" id="modalUrlWrap" style="display:none;">
      <label id="modalUrlLabel">URL</label>
      <input id="modalUrlInput" type="text" placeholder="https://example.com" />
    </div>
    <div class="modal-field" id="modalEmojiWrap" style="display:none;">
      <label>Bookmark Emoji</label>
      <div class="emoji-preview-row">
        <span class="emoji-preview-badge" id="modalEmojiPreview">🔖</span>
        <span style="font-size:11.5px;color:var(--muted);flex:1;">Pick an icon so this bookmark is easy to spot</span>
        <button class="mbtn" type="button" style="padding:4px 8px;font-size:11px;" onclick="selectBookmarkEmoji('🔖')">Default</button>
      </div>
      <div class="emoji-grid" id="modalEmojiGrid"></div>
    </div>
    <div class="modal-field" id="modalFolderWrap" style="display:none;">
      <label>Folder</label>
      <select id="modalFolderSelect"></select>
    </div>
    <div class="modal-actions">
      <button class="mbtn danger" id="modalDeleteBtn" style="display:none;margin-right:auto;" onclick="submitModalDelete()">Unpin</button>
      <button class="mbtn" onclick="closeOverlays()">Cancel</button>
      <button class="mbtn primary" id="modalSaveBtn" onclick="submitModal()">Save</button>
    </div>
  </div>

<script>
  let state = {{
    tabs: [], activeId: 1, splitTabId: null, bookmarks: [],
    downloads: [], downloadMode: 'ask', downloadProgram: '',
    accounts: {{ active_id: 'personal', accounts: [] }}
  }};
  let modalMode = null;
  let modalTargetId = null;
  let modalTargetIsFolder = false;
  let pendingDownload = null;
  let selectedEmoji = '🔖';
  let draggedBmId = null;

  // Curated emojis intentionally excluding Kiro UI emojis
  // (no pin, window, ghost, theme circles, speaker, folder, workspace, key, stars, magnifier, clock, download, shield, gear, briefcase, house, doc)
  const BOOKMARK_EMOJIS = [
    '🔖','🌐','🎬','🎮','🎧','🎵','📺','🎨','📸',
    '🍿','🎸','🏀','⚽','🎯','🎲','🧩','🏆','🎁',
    '💻','⌨️','🖥️','🧰','📊','📈','📝','📚','🧪',
    '🚀','⚡','💡','🧠','🔬','🛠️','🔗','📎','🧭',
    '💬','📧','🛒','📰','🗺️','✈️','🍔','☕','🍕',
    '❤️','🔥','💎','🌈','🌿','🐾','🐶','🐱','🦊',
    '🐼','🌸','🌊','🏔️','🔮','💜','💙','💚','🧡',
    '🩷','🖤','🤍','✨','🎉','🔔','🏷️','🔒','🎓'
  ];

  function selectBookmarkEmoji(em) {{
    selectedEmoji = em || '🔖';
    const prev = document.getElementById('modalEmojiPreview');
    if (prev) prev.textContent = selectedEmoji;
    document.querySelectorAll('#modalEmojiGrid .emoji-opt').forEach(btn => {{
      btn.classList.toggle('selected', btn.dataset.emoji === selectedEmoji);
    }});
  }}

  function renderEmojiGrid(currentEmoji) {{
    const grid = document.getElementById('modalEmojiGrid');
    if (!grid) return;
    grid.textContent = '';
    const pick = currentEmoji || '🔖';
    BOOKMARK_EMOJIS.forEach(em => {{
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'emoji-opt' + (em === pick ? ' selected' : '');
      btn.dataset.emoji = em;
      btn.textContent = em;
      btn.title = 'Use ' + em;
      btn.onclick = (e) => {{
        e.preventDefault();
        selectBookmarkEmoji(em);
      }};
      grid.appendChild(btn);
    }});
    selectBookmarkEmoji(pick);
  }}

  let dragTabId = null;
  let dragStartX = 0;
  let dragStartY = 0;
  let dragMoved = false;
  let dragDetachReady = false;
  let dragTargetIndex = null;
  let dragEl = null;

  function send(cmd, extra = {{}}) {{
    window.ipc.postMessage(JSON.stringify(Object.assign({{ cmd }}, extra)));
  }}

  let toastTimer = null;
  window.showToast = function(msg, isError = false) {{
    const el = document.getElementById('kiroToast');
    if (!el || !msg) return;
    el.textContent = msg;
    el.classList.toggle('err', !!isError);
    el.classList.add('show');
    if (toastTimer) clearTimeout(toastTimer);
    send('set_chrome_overlay', {{ id: 1 }});
    toastTimer = setTimeout(() => {{
      el.classList.remove('show');
      const menuOpen = document.getElementById('floatingMenu').classList.contains('show');
      const modalOpen = document.getElementById('modalCard').classList.contains('show');
      if (!menuOpen && !modalOpen) send('set_chrome_overlay', {{ id: 0 }});
    }}, 2600);
  }};

  function setOverlay(open) {{
    document.getElementById('overlayBackdrop').classList.toggle('show', open);
    send('set_chrome_overlay', {{ id: open ? 1 : 0 }});
  }}

  function closeOverlays() {{
    document.getElementById('floatingMenu').classList.remove('show');
    document.getElementById('modalCard').classList.remove('show');
    modalMode = null;
    modalTargetId = null;
    pendingDownload = null;
    setOverlay(false);
  }}

  document.addEventListener('keydown', (e) => {{
    if (e.key === 'Escape') closeOverlays();
    if (e.metaKey || e.ctrlKey) {{
      if (e.key === '=' || e.key === '+') {{ e.preventDefault(); send('zoom_in'); }}
      else if (e.key === '-') {{ e.preventDefault(); send('zoom_out'); }}
      else if (e.key === '0') {{ e.preventDefault(); send('zoom_reset'); }}
    }}
  }});

  const urlInput = document.getElementById('urlInput');
  urlInput.addEventListener('keydown', (e) => {{
    if (e.key === 'Enter') {{
      const val = urlInput.value.trim();
      if (val) send('navigate', {{ url: val }});
      urlInput.blur();
    }}
  }});
  urlInput.addEventListener('focus', () => urlInput.select());

  window.focusUrlBar = function() {{
    urlInput.focus();
    urlInput.select();
  }};

  window.promptDownload = function(info) {{
    pendingDownload = info;
    closeMenuOnly();
    modalMode = 'download_ask';
    document.getElementById('modalTitle').textContent = 'Download: ' + (info.filename || 'file');
    document.getElementById('modalNameLabel').textContent = 'Custom Download Program (optional, e.g. Folx, Downie 4, aria2c)';
    document.getElementById('modalNameWrap').style.display = 'block';
    document.getElementById('modalNameInput').value = state.downloadProgram || '';
    document.getElementById('modalNameInput').placeholder = 'Leave blank to use Kiro Default (~/Downloads)';
    document.getElementById('modalUrlWrap').style.display = 'none';
    document.getElementById('modalEmojiWrap').style.display = 'none';
    document.getElementById('modalFolderWrap').style.display = 'none';
    document.getElementById('modalDeleteBtn').style.display = 'inline-block';
    document.getElementById('modalDeleteBtn').textContent = 'Use Default';
    document.getElementById('modalSaveBtn').textContent = 'Use Program';
    document.getElementById('modalCard').classList.add('show');
    setOverlay(true);
  }};

  function getFolders() {{
    return (state.bookmarks || []).filter(b => b.is_folder);
  }}

  function populateFolderSelect(selectedId) {{
    const sel = document.getElementById('modalFolderSelect');
    sel.textContent = '';
    const rootOpt = document.createElement('option');
    rootOpt.value = '';
    rootOpt.textContent = 'Bookmarks Bar (Top)';
    if (!selectedId) rootOpt.selected = true;
    sel.appendChild(rootOpt);
    getFolders().forEach(f => {{
      const opt = document.createElement('option');
      opt.value = f.id;
      opt.textContent = '📁 ' + f.title;
      if (selectedId && f.id === selectedId) opt.selected = true;
      sel.appendChild(opt);
    }});
  }}

  function openNewFolderModal() {{
    closeMenuOnly();
    modalMode = 'new_folder';
    document.getElementById('modalEmojiWrap').style.display = 'none';
    document.getElementById('modalTitle').textContent = 'New Bookmark Folder';
    document.getElementById('modalNameLabel').textContent = 'Folder Name';
    document.getElementById('modalNameWrap').style.display = 'block';
    document.getElementById('modalNameInput').value = '';
    document.getElementById('modalNameInput').placeholder = 'e.g. Work, Dev, Media';
    document.getElementById('modalUrlWrap').style.display = 'none';
    document.getElementById('modalFolderWrap').style.display = 'none';
    document.getElementById('modalDeleteBtn').style.display = 'none';
    document.getElementById('modalSaveBtn').textContent = 'Create Folder';
    document.getElementById('modalCard').classList.add('show');
    setOverlay(true);
    setTimeout(() => document.getElementById('modalNameInput').focus(), 40);
  }}

  function openRenameModal(item) {{
    closeMenuOnly();
    modalMode = 'rename';
    modalTargetId = item.id;
    modalTargetIsFolder = !!item.is_folder;
    document.getElementById('modalTitle').textContent = item.is_folder ? 'Rename Folder' : 'Edit Bookmark (Name & Emoji)';
    document.getElementById('modalNameLabel').textContent = 'Name';
    document.getElementById('modalNameWrap').style.display = 'block';
    document.getElementById('modalNameInput').value = item.title || '';
    document.getElementById('modalUrlWrap').style.display = 'none';
    document.getElementById('modalFolderWrap').style.display = 'none';
    const showEmoji = !item.is_folder;
    document.getElementById('modalEmojiWrap').style.display = showEmoji ? 'block' : 'none';
    if (showEmoji) renderEmojiGrid(item.emoji || '🔖');
    document.getElementById('modalDeleteBtn').style.display = 'none';
    document.getElementById('modalSaveBtn').textContent = 'Save';
    document.getElementById('modalCard').classList.add('show');
    setOverlay(true);
    setTimeout(() => {{
      const inp = document.getElementById('modalNameInput');
      inp.focus();
      inp.select();
    }}, 40);
  }}

  function openMoveModal(item) {{
    closeMenuOnly();
    modalMode = 'move';
    modalTargetId = item.id;
    document.getElementById('modalEmojiWrap').style.display = 'none';
    document.getElementById('modalTitle').textContent = 'Move Bookmark to Folder';
    document.getElementById('modalNameWrap').style.display = 'none';
    document.getElementById('modalUrlWrap').style.display = 'none';
    document.getElementById('modalFolderWrap').style.display = 'block';
    populateFolderSelect(item.parent_id || '');
    document.getElementById('modalDeleteBtn').style.display = 'none';
    document.getElementById('modalSaveBtn').textContent = 'Move';
    document.getElementById('modalCard').classList.add('show');
    setOverlay(true);
  }}

  function normUrl(u) {{
    return (u || '').trim().replace(/\/+$/, '');
  }}

  function openPinModal(defaultFolderId = '') {{
    closeMenuOnly();
    const active = state.tabs.find(t => t.id === state.activeId);
    const activeUrl = active ? active.url : '';
    const isInternal = !activeUrl || activeUrl.startsWith('kiro://');
    const existing = !isInternal ? (state.bookmarks || []).find(b => !b.is_folder && normUrl(b.url) === normUrl(activeUrl)) : null;

    modalMode = 'pin';
    modalTargetId = existing ? existing.id : null;
    modalTargetIsFolder = false;
    document.getElementById('modalTitle').textContent = existing ? 'Edit Bookmark' : 'Add Bookmark';
    document.getElementById('modalNameLabel').textContent = 'Bookmark Name';
    document.getElementById('modalNameWrap').style.display = 'block';
    document.getElementById('modalNameInput').value = existing ? existing.title : (isInternal ? '' : (active.title || activeUrl));
    document.getElementById('modalNameInput').placeholder = 'Bookmark name';
    document.getElementById('modalUrlLabel').textContent = 'URL';
    document.getElementById('modalUrlWrap').style.display = isInternal ? 'block' : 'none';
    document.getElementById('modalUrlInput').value = isInternal ? '' : activeUrl;
    document.getElementById('modalEmojiWrap').style.display = 'block';
    renderEmojiGrid(existing ? (existing.emoji || '🔖') : '🔖');
    document.getElementById('modalFolderWrap').style.display = 'block';
    populateFolderSelect(existing ? (existing.parent_id || '') : defaultFolderId);
    document.getElementById('modalDeleteBtn').style.display = existing ? 'inline-block' : 'none';
    document.getElementById('modalDeleteBtn').textContent = 'Remove';
    document.getElementById('modalSaveBtn').textContent = existing ? 'Save' : 'Save Bookmark';
    document.getElementById('modalCard').classList.add('show');
    setOverlay(true);
    setTimeout(() => document.getElementById('modalNameInput').focus(), 40);
  }}

  function submitModal() {{
    const name = document.getElementById('modalNameInput').value.trim();
    const folderId = document.getElementById('modalFolderSelect').value;
    if (modalMode === 'download_ask' && pendingDownload) {{
      send('download_confirm', {{
        url: pendingDownload.url,
        title: pendingDownload.filename || 'download',
        core: name
      }});
    }} else if (modalMode === 'new_folder') {{
      if (!name) return;
      send('create_folder', {{ title: name }});
    }} else if (modalMode === 'rename') {{
      if (!name || !modalTargetId) return;
      const payload = {{ core: modalTargetId, title: name }};
      if (!modalTargetIsFolder) payload.emoji = selectedEmoji;
      send('rename_bookmark_item', payload);
    }} else if (modalMode === 'move') {{
      if (!modalTargetId) return;
      send('move_bookmark_item', {{ core: modalTargetId, url: folderId }});
    }} else if (modalMode === 'pin') {{
      let url = document.getElementById('modalUrlInput').value.trim();
      if (!url) return;
      if (!url.startsWith('http://') && !url.startsWith('https://') && !url.startsWith('kiro://')) {{
        url = 'https://' + url;
      }}
      const title = name || url;
      if (modalTargetId) {{
        send('rename_bookmark_item', {{ core: modalTargetId, title, emoji: selectedEmoji }});
        send('move_bookmark_item', {{ core: modalTargetId, url: folderId }});
      }} else {{
        send('add_bookmark', {{ title, url, core: folderId, emoji: selectedEmoji }});
      }}
    }}
    closeOverlays();
  }}

  function submitModalDelete() {{
    if (modalMode === 'download_ask' && pendingDownload) {{
      send('download_confirm', {{
        url: pendingDownload.url,
        title: pendingDownload.filename || 'download',
        core: ''
      }});
      closeOverlays();
      return;
    }}
    const active = state.tabs.find(t => t.id === state.activeId);
    send('delete_bookmark_item', {{ core: modalTargetId || '', url: active ? active.url : '' }});
    closeOverlays();
  }}

  document.getElementById('modalNameInput').addEventListener('keydown', (e) => {{
    if (e.key === 'Enter') submitModal();
  }});
  document.getElementById('modalUrlInput').addEventListener('keydown', (e) => {{
    if (e.key === 'Enter') submitModal();
  }});

  function closeMenuOnly() {{
    document.getElementById('floatingMenu').classList.remove('show');
  }}

  function showMenuAt(x, y, builder) {{
    document.getElementById('modalCard').classList.remove('show');
    const menu = document.getElementById('floatingMenu');
    menu.textContent = '';
    builder(menu);
    const maxX = Math.max(8, window.innerWidth - 280);
    const maxY = Math.max(8, window.innerHeight - 360);
    menu.style.left = Math.min(x, maxX) + 'px';
    menu.style.top = Math.min(y, maxY) + 'px';
    menu.classList.add('show');
    setOverlay(true);
  }}

  function addMenuItem(menu, text, onClick, isDanger = false) {{
    const el = document.createElement('div');
    el.className = 'menu-item' + (isDanger ? ' danger' : '');
    el.textContent = text;
    el.onclick = (e) => {{
      e.stopPropagation();
      onClick();
    }};
    menu.appendChild(el);
  }}

  function addMenuSep(menu) {{
    const sep = document.createElement('div');
    sep.className = 'menu-sep';
    menu.appendChild(sep);
  }}

  function openWorkspaceMenu(anchorEl) {{
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.left - 120, rect.bottom + 6, (menu) => {{
      const accs = (state.accounts && state.accounts.accounts) || [];
      const activeId = (state.accounts && state.accounts.active_id) || 'personal';
      accs.forEach(a => {{
        const row = document.createElement('div');
        row.className = 'menu-item';
        const isDefault = a.id === 'personal';
        const label = isDefault ? '🗂️ Default Workspace' : (a.icon + ' ' + a.name);
        const span = document.createElement('span');
        span.textContent = (a.id === activeId ? '✓ ' : '   ') + label;
        row.appendChild(span);
        if (!isDefault) {{
          const del = document.createElement('span');
          del.textContent = '×';
          del.style.color = '#ff6b6b';
          del.style.padding = '0 4px';
          del.onclick = (e) => {{
            e.stopPropagation();
            closeOverlays();
            send('delete_account', {{ core: a.id }});
          }};
          row.appendChild(del);
        }}
        row.onclick = (e) => {{
          e.stopPropagation();
          closeOverlays();
          send('switch_account', {{ core: a.id }});
        }};
        menu.appendChild(row);
      }});
      addMenuSep(menu);

      // Inline New Workspace creator right inside the popover!
      const form = document.createElement('div');
      form.className = 'pop-form';
      form.onclick = (e) => e.stopPropagation();
      const row1 = document.createElement('div');
      row1.className = 'pop-row';
      const iconInp = document.createElement('input');
      iconInp.className = 'pop-inp';
      iconInp.style.maxWidth = '42px';
      iconInp.style.textAlign = 'center';
      iconInp.value = '💼';
      const nameInp = document.createElement('input');
      nameInp.className = 'pop-inp';
      nameInp.placeholder = 'New workspace name...';
      const createBtn = document.createElement('button');
      createBtn.className = 'pop-btn';
      createBtn.textContent = 'Create';
      const doCreate = () => {{
        const n = nameInp.value.trim();
        if (!n) return;
        const ic = iconInp.value.trim() || '💼';
        closeOverlays();
        send('create_account', {{ title: n, core: ic }});
      }};
      createBtn.onclick = doCreate;
      nameInp.addEventListener('keydown', (e) => {{ if (e.key === 'Enter') doCreate(); }});
      row1.appendChild(iconInp);
      row1.appendChild(nameInp);
      row1.appendChild(createBtn);
      form.appendChild(row1);
      menu.appendChild(form);
      setTimeout(() => nameInp.focus(), 40);
    }});
  }}

  function openDownloadsMenu(anchorEl) {{
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.right - 290, rect.bottom + 6, (menu) => {{
      const dls = state.downloads || [];
      if (dls.length === 0) {{
        const empty = document.createElement('div');
        empty.className = 'menu-empty';
        empty.textContent = 'No downloads yet';
        menu.appendChild(empty);
      }} else {{
        dls.slice(0, 8).forEach(d => {{
          const row = document.createElement('div');
          row.className = 'menu-item';
          row.textContent = '📄 ' + d.filename + ' · ' + d.status;
          row.onclick = () => {{ closeOverlays(); send('open_download_item', {{ url: d.path || '' }}); }};
          menu.appendChild(row);
        }});
      }}
      addMenuSep(menu);
      const form = document.createElement('div');
      form.className = 'pop-form';
      form.onclick = (e) => e.stopPropagation();

      const sel = document.createElement('select');
      sel.className = 'pop-sel';
      [
        ['ask', 'Ask Every Time (Recommended)'],
        ['default', 'Use Kiro Default (~/Downloads)'],
        ['custom', 'Always Use Custom Program']
      ].forEach(([val, lbl]) => {{
        const opt = document.createElement('option');
        opt.value = val;
        opt.textContent = lbl;
        if ((state.downloadMode || 'ask') === val) opt.selected = true;
        sel.appendChild(opt);
      }});

      const row = document.createElement('div');
      row.className = 'pop-row';
      const progInp = document.createElement('input');
      progInp.className = 'pop-inp';
      progInp.placeholder = 'Download app (e.g. Folx, Downie 4)';
      progInp.value = state.downloadProgram || '';
      const saveBtn = document.createElement('button');
      saveBtn.className = 'pop-btn';
      saveBtn.textContent = 'Save';
      saveBtn.onclick = () => {{
        send('save_download_prefs', {{ url: sel.value, core: progInp.value.trim() }});
        closeOverlays();
      }};
      row.appendChild(progInp);
      row.appendChild(saveBtn);

      form.appendChild(sel);
      form.appendChild(row);
      menu.appendChild(form);
    }});
  }}

  function openSplitMenu(anchorEl) {{
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.right - 260, rect.bottom + 6, (menu) => {{
      const tabs = state.tabs || [];
      const activeTab = tabs.find(t => t.id === state.activeId);
      const partnerTab = state.splitTabId ? tabs.find(t => t.id === state.splitTabId) : null;

      const hdr = document.createElement('div');
      hdr.className = 'menu-empty';
      hdr.style.fontWeight = '600';
      hdr.style.color = 'var(--accent)';
      hdr.textContent = partnerTab ? '🪟 Split Screen' : '🪟 Split Screen — Pick a Tab';
      menu.appendChild(hdr);

      if (partnerTab && activeTab) {{
        const isRightFocused = state.splitFocusedSide === 'right';
        const leftTab = isRightFocused ? partnerTab : activeTab;
        const rightTab = isRightFocused ? activeTab : partnerTab;
        [[leftTab, '◀ L'], [rightTab, 'R ▶']].forEach(([tb, lbl]) => {{
          const row = document.createElement('div');
          row.className = 'menu-item';
          const span = document.createElement('span');
          span.style.overflow = 'hidden';
          span.style.textOverflow = 'ellipsis';
          span.textContent = lbl + ': ' + (tb.title || 'New Tab');
          row.appendChild(span);
          const rem = document.createElement('span');
          rem.textContent = '×';
          rem.title = 'Remove from Split Screen';
          rem.style.color = '#ff6b6b';
          rem.style.fontWeight = '700';
          rem.style.padding = '0 5px';
          rem.onclick = (e) => {{
            e.stopPropagation();
            closeOverlays();
            send('remove_from_split', {{ id: tb.id }});
          }};
          row.appendChild(rem);
          row.onclick = () => {{ closeOverlays(); send('switch_tab', {{ id: tb.id }}); }};
          menu.appendChild(row);
        }});
        addMenuItem(menu, '⇄ Swap Left / Right', () => {{ closeOverlays(); send('swap_split_sides'); }});
        addMenuItem(menu, '✕ Exit Split Screen', () => {{ closeOverlays(); send('stop_split'); }}, true);
        addMenuSep(menu);
      }}

      const others = tabs.filter(t => t.id !== state.activeId && t.id !== state.splitTabId);
      if (others.length > 0) {{
        const sub = document.createElement('div');
        sub.className = 'menu-empty';
        sub.textContent = partnerTab ? 'Swap with an open tab:' : 'Already open tabs:';
        menu.appendChild(sub);
        others.forEach(t => {{
          const row = document.createElement('div');
          row.className = 'menu-item';
          row.title = 'Show this open tab side-by-side';
          const left = document.createElement('span');
          left.style.overflow = 'hidden';
          left.style.textOverflow = 'ellipsis';
          left.textContent = (t.private ? '👻 ' : '') + (t.title || 'New Tab');
          const right = document.createElement('span');
          right.style.fontSize = '11px';
          right.style.color = 'var(--muted)';
          right.style.flexShrink = '0';
          right.textContent = 'Split';
          row.appendChild(left);
          row.appendChild(right);
          row.onclick = (e) => {{
            e.stopPropagation();
            closeOverlays();
            send('split_with_tab', {{ id: t.id }});
          }};
          menu.appendChild(row);
        }});
        addMenuSep(menu);
      }}
      addMenuItem(menu, '+ Open New Tab in Split', () => {{ closeOverlays(); send('split_new_tab'); }});
    }});
  }}

  function openZoomMenu(anchorEl) {{
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.right - 220, rect.bottom + 6, (menu) => {{
      const cur = state.zoomPct || 100;
      const bar = document.createElement('div');
      bar.className = 'pop-row';
      bar.style.justifyContent = 'space-between';
      bar.style.padding = '4px 2px 6px';
      bar.onclick = (e) => e.stopPropagation();

      const outBtn = document.createElement('button');
      outBtn.className = 'mbtn';
      outBtn.textContent = '−';
      outBtn.onclick = () => send('zoom_out');

      const resetBtn = document.createElement('button');
      resetBtn.className = 'mbtn';
      resetBtn.style.minWidth = '66px';
      resetBtn.textContent = cur + '%';
      resetBtn.title = 'Click to reset to 100%';
      resetBtn.onclick = () => send('zoom_reset');

      const inBtn = document.createElement('button');
      inBtn.className = 'mbtn';
      inBtn.textContent = '+';
      inBtn.onclick = () => send('zoom_in');

      bar.appendChild(outBtn);
      bar.appendChild(resetBtn);
      bar.appendChild(inBtn);
      menu.appendChild(bar);
      addMenuSep(menu);
      [75, 100, 125, 150, 175].forEach(pct => {{
        addMenuItem(menu, (cur === pct ? '✓ ' : '   ') + pct + '%', () => {{
          send('set_zoom', {{ id: pct }});
          closeOverlays();
        }});
      }});
    }});
  }}

  function openTabContextMenu(tab, x, y) {{
    showMenuAt(x, y, (menu) => {{
      if (state.tabs.length > 1 && tab.id !== state.activeId) {{
        addMenuItem(menu, '🪟 Split with Active Tab', () => {{ closeOverlays(); send('split_with_tab', {{ id: tab.id }}); }});
      }}
      if (state.otherWindows && state.otherWindows.length > 0) {{
        state.otherWindows.forEach((w) => {{
          const label = '⇥ Move to Window #' + w.id + ' (' + (w.title || 'Kiro') + ')';
          addMenuItem(menu, label, () => {{
            closeOverlays();
            send('move_tab_to_window', {{ id: tab.id, url: String(w.id) }});
          }});
        }});
        addMenuSep(menu);
      }}
      if (state.tabs.length > 1) {{
        addMenuItem(menu, '↗ Move Tab to New Window', () => {{ closeOverlays(); send('detach_tab', {{ id: tab.id }}); }});
        addMenuSep(menu);
        addMenuItem(menu, 'Close Tab', () => {{ closeOverlays(); send('close_tab', {{ id: tab.id }}); }}, true);
      }} else {{
        addMenuItem(menu, '+ New Tab', () => {{ closeOverlays(); send('new_tab'); }});
      }}
    }});
  }}

  function openFolderDropdown(folder, anchorEl) {{
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.left, rect.bottom + 4, (menu) => {{
      const children = (state.bookmarks || []).filter(b => !b.is_folder && b.parent_id === folder.id);
      if (children.length === 0) {{
        const empty = document.createElement('div');
        empty.className = 'menu-empty';
        empty.textContent = 'Empty folder';
        menu.appendChild(empty);
      }} else {{
        children.forEach(c => {{
          const row = document.createElement('div');
          row.className = 'menu-item';
          row.textContent = (c.emoji || '🔖') + ' ' + c.title;
          row.onclick = () => {{ closeOverlays(); send('navigate', {{ url: c.url }}); }};
          row.oncontextmenu = (e) => {{
            e.preventDefault();
            e.stopPropagation();
            openBookmarkContextMenu(c, e.clientX, e.clientY);
          }};
          menu.appendChild(row);
        }});
      }}
      addMenuSep(menu);
      addMenuItem(menu, '+ Add Current Page Here', () => openPinModal(folder.id));
      addMenuItem(menu, 'Rename Folder...', () => openRenameModal(folder));
      addMenuItem(menu, 'Delete Folder', () => {{ closeOverlays(); send('delete_bookmark_item', {{ core: folder.id }}); }}, true);
    }});
  }}

  function openFolderContextMenu(folder, x, y, anchorEl) {{
    showMenuAt(x, y, (menu) => {{
      addMenuItem(menu, 'Open Folder', () => openFolderDropdown(folder, anchorEl));
      addMenuItem(menu, '+ Add Current Page Here', () => openPinModal(folder.id));
      addMenuItem(menu, 'Rename Folder...', () => openRenameModal(folder));
      addMenuSep(menu);
      addMenuItem(menu, 'Delete Folder', () => {{ closeOverlays(); send('delete_bookmark_item', {{ core: folder.id }}); }}, true);
    }});
  }}

  function openBookmarkContextMenu(bm, x, y) {{
    showMenuAt(x, y, (menu) => {{
      addMenuItem(menu, 'Open Bookmark', () => {{ closeOverlays(); send('navigate', {{ url: bm.url }}); }});
      addMenuItem(menu, 'Open in New Tab', () => {{ closeOverlays(); send('open_url_new_tab', {{ url: bm.url }}); }});
      addMenuItem(menu, 'Edit Name & Emoji...', () => openRenameModal(bm));
      addMenuItem(menu, 'Move to Folder...', () => openMoveModal(bm));
      addMenuSep(menu);
      addMenuItem(menu, 'Delete Bookmark', () => {{ closeOverlays(); send('delete_bookmark_item', {{ core: bm.id, url: bm.url }}); }}, true);
    }});
  }}

  const bmBar = document.getElementById('bookmarks');
  bmBar.oncontextmenu = (e) => {{
    if (e.target !== bmBar && !e.target.classList.contains('bm-hint')) return;
    e.preventDefault();
    showMenuAt(e.clientX, e.clientY, (menu) => {{
      addMenuItem(menu, '+ New Folder...', () => openNewFolderModal());
      addMenuItem(menu, '+ Add Bookmark...', () => openPinModal(''));
    }});
  }};
  bmBar.ondragover = (e) => {{
    if (!draggedBmId) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
    bmBar.classList.add('drop-target-bar');
  }};
  bmBar.ondragleave = (e) => {{
    if (e.target === bmBar) bmBar.classList.remove('drop-target-bar');
  }};
  bmBar.ondrop = (e) => {{
    bmBar.classList.remove('drop-target-bar');
    if (!draggedBmId) return;
    e.preventDefault();
    const id = draggedBmId;
    draggedBmId = null;
    send('move_bookmark_item', {{ core: id, url: '' }});
  }};

  // Smooth animated tab dragging (live sliding neighbors + tear-off to new window)
  document.addEventListener('mousemove', (e) => {{
    if (dragTabId === null) return;
    const rawDx = e.clientX - dragStartX;
    const rawDy = e.clientY - dragStartY;
    if (!dragMoved && (Math.abs(rawDx) > 5 || Math.abs(rawDy) > 5)) {{
      dragMoved = true;
      setOverlay(true);
    }}
    if (!dragMoved) return;

    const tbRect = document.getElementById('tabbar').getBoundingClientRect();
    const outOfBar = (e.clientY > tbRect.bottom + 26 || e.clientY < tbRect.top - 16) && (state.tabs.length > 1);
    dragDetachReady = outOfBar;
    document.getElementById('dragDetachPill').classList.toggle('show', outOfBar);

    if (dragEl) {{
      dragEl.style.transform = outOfBar
        ? `translate(${{rawDx}}px, ${{rawDy}}px) scale(0.95)`
        : `translateX(${{rawDx}}px) scale(1.03)`;
    }}

    const tabEls = Array.from(document.querySelectorAll('.tabbar .tab'));
    const fromIdx = tabEls.indexOf(dragEl);
    dragTargetIndex = null;

    if (!outOfBar && fromIdx !== -1) {{
      let hoverIdx = fromIdx;
      for (let i = 0; i < tabEls.length; i++) {{
        if (i === fromIdx) continue;
        const r = tabEls[i].getBoundingClientRect();
        const mid = r.left + r.width * 0.5;
        if (rawDx > 0 && e.clientX > mid && i > hoverIdx) hoverIdx = i;
        if (rawDx < 0 && e.clientX < mid && i < hoverIdx) hoverIdx = i;
      }}
      dragTargetIndex = hoverIdx;
      const shiftW = (dragEl ? dragEl.offsetWidth : 150) + 6;
      tabEls.forEach((el, i) => {{
        if (i === fromIdx) return;
        if (fromIdx < hoverIdx && i > fromIdx && i <= hoverIdx) {{
          el.style.transform = `translateX(${{-shiftW}}px)`;
        }} else if (fromIdx > hoverIdx && i < fromIdx && i >= hoverIdx) {{
          el.style.transform = `translateX(${{shiftW}}px)`;
        }} else {{
          el.style.transform = '';
        }}
      }});
    }} else {{
      tabEls.forEach((el) => {{
        if (el !== dragEl) el.style.transform = '';
      }});
    }}
  }});

  document.addEventListener('mouseup', () => {{
    if (dragTabId === null) return;
    const tid = dragTabId;
    const moved = dragMoved;
    const detach = dragDetachReady;
    const targetIdx = dragTargetIndex;

    dragTabId = null;
    dragMoved = false;
    dragDetachReady = false;
    dragTargetIndex = null;
    dragEl = null;
    document.getElementById('dragDetachPill').classList.remove('show');
    document.querySelectorAll('.tabbar .tab').forEach(el => {{
      el.classList.remove('dragging');
      el.style.transform = '';
    }});
    if (moved) {{
      setOverlay(false);
      if (detach) {{
        send('detach_tab', {{ id: tid }});
      }} else if (targetIdx !== null) {{
        send('reorder_tab', {{ id: tid, url: String(targetIdx) }});
      }}
    }}
  }});

  let knownTabIds = new Set();

  window.updateOtherWindows = function(list) {{
    state.otherWindows = Array.isArray(list) ? list : [];
  }};

  window.updateChromeState = function(next) {{
    const prevOthers = state.otherWindows || [];
    state = next;
    if (!Array.isArray(state.otherWindows)) state.otherWindows = prevOthers;
    const animSpd = next.animationSpeed !== undefined ? Number(next.animationSpeed) : 1;
    const animVal = isNaN(animSpd) ? 1 : (animSpd <= 0 ? 0 : animSpd);
    document.documentElement.style.setProperty('--anim-scale', String(animVal));
    document.body.classList.toggle('no-anim', animVal <= 0);
    const bgLayer = document.getElementById('chromeBgLayer');
    const shell = document.getElementById('chromeShell');
    if (bgLayer && shell) {{
      const bgCol = (next.chromeBgColor || '').trim();
      const bgImg = (next.chromeBgImage || '').trim();
      bgLayer.style.backgroundColor = bgCol || 'transparent';
      bgLayer.style.backgroundImage = bgImg ? `url("${{bgImg.replace(/"/g, '%22')}}")` : 'none';
      if (bgImg || bgCol) {{
        shell.style.background = 'linear-gradient(180deg, rgba(255,255,255,0.18) 0%, rgba(255,255,255,0.04) 55%, rgba(0,0,0,0.22) 100%)';
      }} else {{
        shell.style.background = '';
      }}
    }}
    if (next.theme) {{
      document.body.dataset.preset = next.theme.preset || '';
      document.documentElement.style.setProperty('--accent', next.theme.accent_color);
      document.documentElement.style.setProperty('--bg', next.theme.bg_color);
      document.documentElement.style.setProperty('--surface', next.theme.surface_color);
      document.documentElement.style.setProperty('--text', next.theme.text_color);
      document.documentElement.style.setProperty('--muted', next.theme.muted_color);
    }}

    const wsBtn = document.getElementById('workspaceBtn');
    if (next.accounts && next.accounts.accounts) {{
      const activeAcc = next.accounts.accounts.find(a => a.id === next.accounts.active_id);
      if (!activeAcc || activeAcc.id === 'personal') {{
        wsBtn.textContent = '🗂️';
        wsBtn.title = 'Workspaces (Click to create or switch)';
      }} else {{
        wsBtn.textContent = activeAcc.icon + ' ' + activeAcc.name;
        wsBtn.title = 'Workspace: ' + activeAcc.name;
      }}
    }}

    if (next.uiScale) {{
      document.documentElement.style.setProperty('--ui-scale', String(next.uiScale));
    }}
    const zoomBtn = document.getElementById('zoomBtn');
    if (zoomBtn) {{
      const zp = next.zoomPct || 100;
      zoomBtn.textContent = zp === 100 ? '🔍' : ('🔍 ' + zp + '%');
      zoomBtn.classList.toggle('on', zp !== 100);
    }}
    const splitBtn = document.getElementById('splitBtn');
    if (splitBtn) {{
      splitBtn.classList.toggle('on', !!state.splitTabId);
      splitBtn.title = state.splitTabId ? 'Manage Split Screen' : 'Split Screen (View two tabs side-by-side)';
    }}

    const tabbar = document.getElementById('tabbar');
    tabbar.textContent = '';
    const nextIds = new Set();
    (state.tabs || []).forEach(t => {{
      nextIds.add(t.id);
      const isNewTab = knownTabIds.size > 0 && !knownTabIds.has(t.id);
      const el = document.createElement('div');
      const isSplit = state.splitTabId && t.id === state.splitTabId;
      el.className = 'tab' + (t.id === state.activeId ? ' active' : '') + (isSplit ? ' split-partner' : '') + (t.sleeping ? ' sleeping' : '') + (isNewTab ? ' tab-enter' : '');
      if (t.sleeping) el.title = (t.title || 'Tab') + ' — Sleeping to save RAM & battery (click to wake)';
      el.onmousedown = (e) => {{
        if (e.button !== 0 || e.target.classList.contains('tab-close') || e.target.classList.contains('tab-audio')) return;
        dragTabId = t.id;
        dragEl = el;
        dragStartX = e.clientX;
        dragStartY = e.clientY;
        dragMoved = false;
        el.classList.add('dragging');
      }};
      el.onclick = () => {{
        if (!dragMoved) send('switch_tab', {{ id: t.id }});
      }};
      el.oncontextmenu = (e) => {{
        e.preventDefault();
        e.stopPropagation();
        openTabContextMenu(t, e.clientX, e.clientY);
      }};

      if (state.splitTabId && (t.id === state.activeId || isSplit)) {{
        const badge = document.createElement('span');
        const isRightFocused = state.splitFocusedSide === 'right';
        const isFocusedTab = t.id === state.activeId;
        badge.className = 'split-badge ' + (isFocusedTab ? 'focused' : 'unfocused');
        if (isFocusedTab) {{
          badge.textContent = isRightFocused ? 'R ▶' : '◀ L';
        }} else {{
          badge.textContent = isRightFocused ? 'L' : 'R';
        }}
        el.appendChild(badge);
      }}
      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = (t.sleeping ? '💤 ' : '') + (t.private ? '👻 ' : '') + (t.title || 'New Tab');
      el.appendChild(title);

      if (t.playing_audio || t.muted) {{
        const audioBtn = document.createElement('span');
        audioBtn.className = 'tab-audio' + (t.muted ? ' muted' : '');
        audioBtn.textContent = t.muted ? '🔇' : '🔊';
        audioBtn.title = t.muted ? 'Unmute Tab' : 'Mute Tab';
        audioBtn.onclick = (e) => {{
          e.stopPropagation();
          send('toggle_tab_mute', {{ id: t.id }});
        }};
        el.appendChild(audioBtn);
      }}

      if (state.tabs.length > 1) {{
        const close = document.createElement('span');
        close.className = 'tab-close';
        close.textContent = '×';
        close.onclick = (e) => {{ e.stopPropagation(); send('close_tab', {{ id: t.id }}); }};
        el.appendChild(close);
      }}
      tabbar.appendChild(el);
      if (t.id === state.activeId) {{
        requestAnimationFrame(() => el.scrollIntoView({{ block: 'nearest', inline: 'nearest' }}));
      }}
    }});
    knownTabIds = nextIds;

    const add = document.createElement('button');
    add.className = 'new-tab-btn';
    add.textContent = '+';
    add.title = 'New Tab';
    add.onclick = () => send('new_tab');
    tabbar.appendChild(add);

    const active = state.tabs.find(t => t.id === state.activeId);
    if (active && document.activeElement !== urlInput) {{
      urlInput.value = active.url === 'kiro://newtab' ? '' : active.url;
    }}

    const pinBtn = document.getElementById('pinBookmarkBtn');
    const isPinned = active && (state.bookmarks || []).some(b => !b.is_folder && normUrl(b.url) === normUrl(active.url));
    pinBtn.textContent = isPinned ? '★' : '☆';
    pinBtn.classList.toggle('pinned', !!isPinned);

    bmBar.textContent = '';
    const topItems = (state.bookmarks || []).filter(b => !b.parent_id);
    topItems.forEach(b => {{
      const item = document.createElement('div');
      item.className = 'bm' + (b.is_folder ? ' bm-folder' : '');
      if (b.is_folder) {{
        item.textContent = '📁 ' + b.title + ' ▾';
        item.title = b.title + ' (Click to open · Drop a bookmark here to move it inside)';
        item.onclick = (e) => {{
          e.stopPropagation();
          openFolderDropdown(b, item);
        }};
        item.oncontextmenu = (e) => {{
          e.preventDefault();
          e.stopPropagation();
          openFolderContextMenu(b, e.clientX, e.clientY, item);
        }};
        item.ondragover = (e) => {{
          if (!draggedBmId) return;
          e.preventDefault();
          e.stopPropagation();
          if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
          item.classList.add('drop-target');
          bmBar.classList.remove('drop-target-bar');
        }};
        item.ondragenter = (e) => {{
          if (!draggedBmId) return;
          e.preventDefault();
          item.classList.add('drop-target');
        }};
        item.ondragleave = () => {{
          item.classList.remove('drop-target');
        }};
        item.ondrop = (e) => {{
          e.preventDefault();
          e.stopPropagation();
          item.classList.remove('drop-target');
          bmBar.classList.remove('drop-target-bar');
          const id = draggedBmId || (e.dataTransfer ? e.dataTransfer.getData('text/kiro-bm-id') : '');
          draggedBmId = null;
          if (id) {{
            send('move_bookmark_item', {{ core: id, url: b.id }});
          }}
        }};
      }} else {{
        item.draggable = true;
        item.title = b.title + ' (Drag onto a folder to move · Right-click to edit emoji & name)';
        item.ondragstart = (e) => {{
          draggedBmId = b.id;
          item.classList.add('bm-dragging');
          if (e.dataTransfer) {{
            e.dataTransfer.effectAllowed = 'move';
            e.dataTransfer.setData('text/kiro-bm-id', b.id);
            e.dataTransfer.setData('text/plain', b.id);
          }}
        }};
        item.ondragend = () => {{
          draggedBmId = null;
          item.classList.remove('bm-dragging');
          bmBar.classList.remove('drop-target-bar');
          document.querySelectorAll('.bm.drop-target').forEach(el => el.classList.remove('drop-target'));
        }};
        const lbl = document.createElement('span');
        lbl.textContent = (b.emoji || '🔖') + ' ' + b.title;
        item.appendChild(lbl);
        const del = document.createElement('span');
        del.className = 'bm-del';
        del.textContent = '×';
        del.title = 'Remove bookmark';
        del.onclick = (e) => {{
          e.stopPropagation();
          send('delete_bookmark_item', {{ core: b.id, url: b.url }});
        }};
        item.appendChild(del);
        item.onclick = () => send('navigate', {{ url: b.url }});
        item.oncontextmenu = (e) => {{
          e.preventDefault();
          e.stopPropagation();
          openBookmarkContextMenu(b, e.clientX, e.clientY);
        }};
      }}
      bmBar.appendChild(item);
    }});

    if (topItems.length === 0) {{
      const hint = document.createElement('span');
      hint.className = 'bm-hint';
      hint.textContent = 'Right-click here to add a folder or bookmark · Drag bookmarks onto a folder to organize';
      bmBar.appendChild(hint);
    }}
  }};

  send('chrome_ready');
</script>
</body>
</html>"##,
        accent = cfg.theme.accent_color,
        bg = cfg.theme.bg_color,
        surface = cfg.theme.surface_color,
        text = cfg.theme.text_color,
        muted = cfg.theme.muted_color,
        preset = cfg.theme.preset,
        tab_radius = tab_radius,
        body_justify = body_justify,
        body_align = body_align,
        shell_w = shell_w,
        shell_h = shell_h,
        tab_dir = if is_side { "column" } else { "row" },
        ui_scale = cfg.ui_scale.clamp(0.75, 1.5),
        anim_scale = anim_scale,
        anim_body_class = anim_body_class,
        tabbar_h = if is_side { "calc(100vh - 110px)" } else { "calc(44px * var(--ui-scale))" },
        tab_ov_y = if is_side { "auto" } else { "hidden" },
        tab_min_w = if is_side { "100%" } else { "92px" },
        tab_max_w = if is_side { "100%" } else { "240px" },
        tab_w = if is_side { "100%" } else { "auto" },
        nav_wrap = if is_side { "wrap" } else { "nowrap" },
        show_bm = show_bm,
        show_priv = show_priv,
        show_hist = show_hist,
        custom_css = cfg.custom_css
    )
}
