use crate::config::KiroConfig;

pub fn render_chrome_html(cfg: &KiroConfig) -> String {
    let tab_radius = match cfg.tab_style.as_str() {
        "pill" => "18px",
        "sharp" => "3px",
        _ => "9px",
    };
    let is_side = cfg.tab_position == "left" || cfg.tab_position == "right";
    let show_bm = if cfg.show_bookmarks_bar { "flex" } else { "none" };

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
    let shell_w = if is_side { format!("{}px", (250.0 * cfg.ui_scale.clamp(0.75, 1.5)).round()) } else { "100%".to_string() };
    let shell_h = if is_side { "100vh".to_string() } else { "auto".to_string() };
    let shell_anchor_css = match cfg.tab_position.as_str() {
        "bottom" => "top: auto; bottom: 0; left: 0; right: 0; border-bottom: none; border-top: 1px solid rgba(255,255,255,0.22);",
        "left" => "top: 0; bottom: 0; left: 0; right: auto; border-bottom: none; border-right: 1px solid rgba(255,255,255,0.22);",
        "right" => "top: 0; bottom: 0; right: 0; left: auto; border-bottom: none; border-left: 1px solid rgba(255,255,255,0.22);",
        _ => "top: 0; bottom: auto; left: 0; right: 0; border-bottom: 1px solid rgba(255,255,255,0.22);",
    };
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
  body.no-anim *, body.no-anim *::before, body.no-anim *::after {{ transition: none !important; animation: none !important; scroll-behavior: auto !important; }}
  button, select, input, a, .pop-btn, .pop-sel, .pop-inp, .menu-item, .nt-pin-btn, .dl-bg-toggle, .tool-btn, .nav-btn, .bm-item {{
    transition: background calc(0.14s * var(--anim-scale)) ease, border-color calc(0.14s * var(--anim-scale)) ease, color calc(0.14s * var(--anim-scale)) ease, box-shadow calc(0.16s * var(--anim-scale)) ease, transform calc(0.12s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), opacity calc(0.14s * var(--anim-scale)) ease;
  }}
  button:active, .pop-btn:active, .menu-item:active, .nt-pin-btn:active, .tool-btn:active, .nav-btn:active {{
    transform: scale(0.96);
  }}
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
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    text-rendering: optimizeLegibility;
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
    box-shadow: inset 0 1.5px 0 rgba(255,255,255,0.34), inset 0 -1px 0 rgba(0,0,0,0.26);
    display: flex;
    flex-direction: column;
    position: fixed;
    {shell_anchor_css}
    flex: none;
    overflow: hidden;
    z-index: 2;
    transform: translateZ(0);
    backface-visibility: hidden;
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
    padding: calc(10px * var(--ui-scale)) 10px calc(7px * var(--ui-scale));
    height: {tabbar_h};
    overflow-x: auto;
    overflow-y: {tab_ov_y};
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.28) transparent;
  }}
  .tabbar::-webkit-scrollbar, .bookmarks::-webkit-scrollbar {{ display: none; height: 0; }}
  .tabbar, .bookmarks {{ scrollbar-width: none !important; }}
  .scroll-row-wrap {{
    position: relative;
    width: 100%;
    flex-shrink: 0;
  }}
  .edge-blur {{
    position: absolute;
    top: 0;
    bottom: 0;
    width: 44px;
    pointer-events: none;
    z-index: 6;
    opacity: 0;
    transition: opacity calc(0.16s * var(--anim-scale)) ease;
    backdrop-filter: blur(7px);
    -webkit-backdrop-filter: blur(7px);
  }}
  .edge-blur.show {{ opacity: 1; }}
  .edge-blur.left {{
    left: 0;
    background: linear-gradient(90deg, rgba(16, 20, 30, 0.88) 0%, rgba(16, 20, 30, 0.0) 100%);
    -webkit-mask-image: linear-gradient(90deg, #000 0%, transparent 100%);
    mask-image: linear-gradient(90deg, #000 0%, transparent 100%);
  }}
  .edge-blur.right {{
    right: 0;
    background: linear-gradient(270deg, rgba(16, 20, 30, 0.88) 0%, rgba(16, 20, 30, 0.0) 100%);
    -webkit-mask-image: linear-gradient(270deg, #000 0%, transparent 100%);
    mask-image: linear-gradient(270deg, #000 0%, transparent 100%);
  }}
  .kiro-hscroll {{
    display: none;
    position: relative;
    height: 6px;
    margin: 0 10px 3px;
    border-radius: 99px;
    background: rgba(255,255,255,0.10);
    cursor: pointer;
    flex-shrink: 0;
  }}
  .kiro-hscroll.visible {{ display: block; }}
  .kiro-hscroll-thumb {{
    position: absolute;
    top: 0;
    left: 0;
    height: 100%;
    min-width: 36px;
    border-radius: 99px;
    background: rgba(255,255,255,0.42);
    cursor: grab;
    transition: background 0.14s ease;
  }}
  .kiro-hscroll-thumb:hover, .kiro-hscroll-thumb.dragging {{
    background: var(--accent);
    cursor: grabbing;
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
  @keyframes sleepPopIn {{
    0% {{ opacity: 0; transform: scale(0.4) translateY(4px) rotate(-14deg); }}
    65% {{ opacity: 1; transform: scale(1.16) translateY(-1px) rotate(6deg); }}
    100% {{ opacity: 1; transform: scale(1) translateY(0) rotate(0deg); }}
  }}
  @keyframes sleepFloat {{
    0%, 100% {{ transform: translateY(0) rotate(-3deg); opacity: 0.92; }}
    50% {{ transform: translateY(-2.5px) rotate(5deg); opacity: 1; }}
  }}
  .tab.sleeping {{
    opacity: 0.78;
    border-style: dotted;
    transition: opacity calc(0.28s * var(--anim-scale)) ease, border-color calc(0.22s * var(--anim-scale)) ease;
  }}
  .tab-sleep-badge {{
    display: inline-block;
    font-size: calc(12px * var(--ui-scale));
    line-height: 1;
    flex-shrink: 0;
    animation: sleepPopIn calc(0.38s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), sleepFloat 2.8s ease-in-out calc(0.38s * var(--anim-scale)) infinite;
    transform-origin: center bottom;
  }}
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
    position: relative; z-index: 4;
    width: calc(32px * var(--ui-scale)); height: calc(32px * var(--ui-scale)); border-radius: 10px; border: 1px solid rgba(255,255,255,0.20);
    background: rgba(14, 18, 28, 0.56); color: rgba(255, 255, 255, 0.94);
    text-shadow: 0 1px 2px rgba(0,0,0,0.7); font-size: calc(20px * var(--ui-scale)); cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    will-change: transform;
    transition: background calc(0.16s * var(--anim-scale)) ease, border-color calc(0.16s * var(--anim-scale)) ease, transform calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1);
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
    padding: calc(2px * var(--ui-scale)) 10px calc(8px * var(--ui-scale)); height: calc(32px * var(--ui-scale)); overflow-x: auto;
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.28) transparent;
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
  .bm-drop-gap {{
    flex: 0 0 auto;
    width: 0px;
    height: var(--bm-gap-h, 24px);
    border-radius: 7px;
    border: 1.5px dashed transparent;
    background: rgba(212,175,55,0.16);
    box-shadow: 0 0 12px rgba(212,175,55,0.28);
    transition: width 0.15s cubic-bezier(0.22,1,0.36,1), opacity 0.12s ease, border-color 0.12s ease;
    pointer-events: none;
    opacity: 0;
    box-sizing: border-box;
  }}
  .bm-drop-gap.open {{
    width: var(--bm-gap-w, 88px);
    border-color: rgba(212,175,55,0.9);
    opacity: 1;
  }}
  .bm-folder-drop-gap {{
    height: 0px;
    margin: 0 4px;
    border-radius: 6px;
    border: 1.5px dashed transparent;
    background: rgba(212,175,55,0.16);
    box-shadow: 0 0 10px rgba(212,175,55,0.24);
    transition: height 0.13s cubic-bezier(0.22,1,0.36,1), opacity 0.12s ease, border-color 0.12s ease, margin 0.13s ease;
    pointer-events: none;
    opacity: 0;
    box-sizing: border-box;
  }}
  .bm-folder-drop-gap.open {{
    height: var(--bm-row-h, 28px);
    margin: 2px 4px;
    border-color: rgba(212,175,55,0.9);
    opacity: 1;
  }}
  .bm.bm-dragging {{
    opacity: 0.42;
    transform: scale(0.95);
  }}
  .menu-item.bm-child-drag {{
    cursor: grab;
  }}
  .menu-item.bm-child-drag:active {{
    cursor: grabbing;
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
  .tab.drag-out-ghost {{
    opacity: 0.24 !important;
    transform: scale(0.96) !important;
    filter: saturate(0.4);
    border-style: dashed !important;
  }}
  .ext-drop-slot {{
    display: inline-flex;
    align-items: center;
    justify-content: center;
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    height: calc(36px * var(--ui-scale));
    box-sizing: border-box;
    border-radius: var(--tab-radius);
    border: 1.5px dashed var(--accent);
    background: rgba(212, 175, 55, 0.10);
    color: var(--accent);
    font-size: calc(12px * var(--ui-scale));
    font-weight: 600;
    padding: 0 calc(10px * var(--ui-scale));
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    pointer-events: none;
    z-index: 1;
    transition: left calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), width calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1), opacity calc(0.14s * var(--anim-scale)) ease;
  }}

  .overlay-backdrop {{
    display: none;
    position: fixed;
    top: var(--chrome-h, 88px);
    left: 0;
    right: 0;
    bottom: 0;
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
    background: rgba(26, 30, 42, 0.88);
    backdrop-filter: blur(26px) saturate(160%);
    -webkit-backdrop-filter: blur(26px) saturate(160%);
    border: 1px solid rgba(255,255,255,0.22);
    border-radius: 14px;
    padding: 8px;
    box-shadow: inset 0 1px 0 rgba(255,255,255,0.22), 0 16px 40px rgba(0,0,0,0.54);
  }}
  .floating-menu {{ overflow: visible !important; padding: 0; }}
  .floating-menu-scroll {{
    max-height: calc(100vh - 104px);
    overflow-y: auto;
    overflow-x: hidden;
    padding: 8px;
    border-radius: 14px;
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.28) transparent;
  }}
  .floating-menu-scroll::-webkit-scrollbar {{ width: 5px; }}
  .floating-menu-scroll::-webkit-scrollbar-thumb {{ background: rgba(255,255,255,0.28); border-radius: 99px; }}
  .floating-menu::before {{
    display: none !important;
    content: none;
  }}
  .floating-menu.show {{ display: block; animation: menuReveal calc(0.18s * var(--anim-scale)) cubic-bezier(0.22, 1, 0.36, 1); transform-origin: top center; }}
  .nav-btn.tool-open, .ws-btn.tool-open, .nav-btn.notes-pinned-glow {{
    border-color: var(--accent) !important;
    background: color-mix(in srgb, var(--accent) 26%, rgba(20, 24, 34, 0.85)) !important;
    color: #ffffff !important;
    box-shadow: 0 0 0 1px var(--accent), 0 0 14px color-mix(in srgb, var(--accent) 62%, transparent), inset 0 1px 0 rgba(255,255,255,0.35) !important;
  }}
  .nt-tab[draggable="true"] {{ cursor: grab; }}
  .nt-tab.nt-dragging {{ opacity: 0.45; }}
  .nt-tab.nt-drop-target {{ border-color: var(--accent); box-shadow: 0 0 8px color-mix(in srgb, var(--accent) 55%, transparent); }}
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

  body[data-preset="light"] .chrome-shell {{
    background: linear-gradient(180deg, rgba(255,255,255,0.92) 0%, rgba(244,246,251,0.90) 100%);
    border-color: rgba(0,0,0,0.12);
    box-shadow: inset 0 1px 0 rgba(255,255,255,0.95), 0 1px 4px rgba(0,0,0,0.06);
  }}
  body[data-preset="light"] .chrome-bg-layer::after {{
    background: linear-gradient(180deg, rgba(255,255,255,0.62) 0%, rgba(244,246,251,0.72) 100%);
  }}
  body[data-preset="light"] .tab {{
    background: rgba(255,255,255,0.76);
    border-color: rgba(0,0,0,0.12);
    color: #1f2937;
    text-shadow: none;
    box-shadow: 0 1px 2px rgba(0,0,0,0.04);
  }}
  body[data-preset="light"] .tab:hover {{
    background: #ffffff;
    color: #111827;
    border-color: rgba(0,0,0,0.20);
  }}
  body[data-preset="light"] .tab.active {{
    background: color-mix(in srgb, var(--accent) 18%, #ffffff);
    border: 1.5px solid var(--accent);
    color: #111827;
    text-shadow: none;
    box-shadow: 0 2px 10px rgba(0,0,0,0.08), 0 0 0 1px var(--accent);
  }}
  body[data-preset="light"] .tab-close,
  body[data-preset="light"] .tab-audio {{ color: #374151; }}
  body[data-preset="light"] .tab-close:hover,
  body[data-preset="light"] .tab-audio:hover {{ background: rgba(0,0,0,0.08); color: #111827; }}
  body[data-preset="light"] .new-tab-btn,
  body[data-preset="light"] .nav-btn,
  body[data-preset="light"] .url-wrap,
  body[data-preset="light"] .ws-btn,
  body[data-preset="light"] .bm {{
    background: rgba(255,255,255,0.86);
    border-color: rgba(0,0,0,0.14);
    color: #111827;
    text-shadow: none;
    box-shadow: 0 1px 2px rgba(0,0,0,0.05);
  }}
  body[data-preset="light"] .new-tab-btn:hover,
  body[data-preset="light"] .nav-btn:hover,
  body[data-preset="light"] .bm:hover {{
    background: #ffffff;
    border-color: rgba(0,0,0,0.24);
    color: #111827;
  }}
  body[data-preset="light"] .url-input {{ color: #111827; text-shadow: none; }}
  body[data-preset="light"] .url-input::placeholder {{ color: #6b7280; }}
  body[data-preset="light"] .pin-btn {{ color: #374151; }}
  body[data-preset="light"] .bm-hint {{ color: #6b7280; text-shadow: none; }}
  body[data-preset="light"] .floating-menu,
  body[data-preset="light"] .tab-preview-card,
  body[data-preset="light"] .kiro-tooltip,
  body[data-preset="light"] .modal-card {{
    background: rgba(255,255,255,0.96);
    border-color: rgba(0,0,0,0.14);
    color: #111827;
    box-shadow: 0 16px 38px rgba(0,0,0,0.18), 0 1px 3px rgba(0,0,0,0.06);
  }}
  body[data-preset="light"] .menu-item,
  body[data-preset="light"] .dl-hdr-title,
  body[data-preset="light"] .dl-item-name,
  body[data-preset="light"] .tp-title {{ color: #111827; }}
  body[data-preset="light"] .menu-item:hover {{ background: rgba(0,0,0,0.06); color: #111827; }}
  body[data-preset="light"] .menu-empty,
  body[data-preset="light"] .tp-url {{ color: #4b5563; }}
  .toolbar-right {{
    display: flex; justify-content: center; align-items: center; gap: 6px; flex-shrink: 0;
  }}
  .menu-btn {{
    font-size: calc(18px * var(--ui-scale));
    font-weight: 700;
    letter-spacing: -1px;
    flex-shrink: 0;
  }}
  .notes-pop {{
    box-sizing: border-box !important;
    width: 376px !important;
    max-width: min(376px, calc(100vw - 24px)) !important;
    max-height: min(500px, calc(100vh - 104px)) !important;
    padding: 12px !important;
    overflow: hidden !important;
    transition: left calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1), top calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1), transform calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1), opacity calc(0.16s * var(--anim-scale)) ease;
  }}
  .notes-pop.docked {{
    left: auto !important;
    right: 8px !important;
    top: calc(var(--chrome-h, 92px) + 6px) !important;
    height: auto !important;
    max-height: calc(100vh - var(--chrome-h, 92px) - 14px) !important;
    --arrow-display: none !important;
  }}
  .notes-pop .floating-menu-scroll {{
    box-sizing: border-box;
    width: 100%;
    max-width: 100%;
    min-width: 0;
    overflow-x: hidden;
  }}
  .nt-tabs-section {{
    width: 100%; min-width: 0;
    padding-bottom: 7px; margin-bottom: 8px;
    border-bottom: 1px solid rgba(255,255,255,0.14);
  }}
  .nt-tabs-wrap {{
    display: flex; align-items: center; gap: 6px; width: 100%; min-width: 0;
  }}
  .nt-tabs {{
    flex: 1; min-width: 0;
    display: flex; align-items: center; gap: 4px;
    overflow-x: auto; overflow-y: hidden;
    scrollbar-width: none !important;
  }}
  .nt-tabs::-webkit-scrollbar {{ display: none !important; height: 0 !important; }}
  .nt-hscroll {{
    position: relative;
    height: 6px;
    width: 100%;
    margin-top: 6px;
    border-radius: 999px;
    background: rgba(255,255,255,0.08);
    display: none;
    cursor: pointer;
    overflow: hidden;
  }}
  .nt-hscroll.visible {{ display: block; }}
  .nt-hscroll-thumb {{
    position: absolute;
    top: 0; left: 0;
    height: 100%;
    min-width: 28px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 68%, rgba(255,255,255,0.22));
    transition: background 0.14s ease;
    cursor: grab;
  }}
  .nt-hscroll-thumb:hover, .nt-hscroll-thumb:active {{ background: var(--accent); }}
  .nt-hscroll-thumb:active {{ cursor: grabbing; }}
  .nt-pin-btn {{
    flex-shrink: 0; width: 24px; height: 24px; border-radius: 7px;
    border: 1px solid rgba(255,255,255,0.18);
    background: rgba(255,255,255,0.06); color: var(--muted);
    cursor: pointer; font-size: 12px; display: inline-flex; align-items: center; justify-content: center;
    transition: all calc(0.16s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .nt-pin-btn:hover {{ background: rgba(255,255,255,0.14); color: #fff; transform: scale(1.06); }}
  .nt-pin-btn.pinned {{
    background: color-mix(in srgb, var(--accent) 28%, rgba(20,24,34,0.9));
    border-color: var(--accent); color: #fff;
    box-shadow: 0 0 10px color-mix(in srgb, var(--accent) 45%, transparent);
  }}
  .nt-tab {{
    display: inline-flex; align-items: center; gap: 5px;
    padding: 4px 9px; border-radius: 8px; font-size: 11.5px;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.14);
    color: var(--muted); cursor: pointer; white-space: nowrap; flex-shrink: 0;
    transition: all calc(0.16s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .nt-tab:hover {{ background: rgba(255,255,255,0.12); color: var(--text); }}
  .nt-tab.active {{
    background: color-mix(in srgb, var(--accent) 24%, rgba(20,24,34,0.85));
    border-color: var(--accent); color: #fff; font-weight: 600;
  }}
  .nt-tab-x {{ opacity: 0.7; padding: 0 2px; border-radius: 4px; }}
  .nt-tab-x:hover {{ opacity: 1; background: rgba(255,107,107,0.28); color: #ff6b6b; }}
  .nt-add-tab {{
    width: 24px; height: 24px; border-radius: 7px; border: 1px solid rgba(255,255,255,0.2);
    background: rgba(255,255,255,0.08); color: var(--text); cursor: pointer; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center; font-size: 15px;
    transition: transform calc(0.14s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1), background 0.14s;
  }}
  .nt-add-tab:hover {{ background: rgba(255,255,255,0.18); transform: scale(1.06); }}
  .nt-modes {{
    display: flex; gap: 4px; margin-bottom: 10px;
    background: rgba(10,12,18,0.45); padding: 3px; border-radius: 9px;
    border: 1px solid rgba(255,255,255,0.12);
  }}
  .nt-mode-btn {{
    flex: 1; padding: 4px 6px; border-radius: 6px; border: none;
    background: transparent; color: var(--muted); font-size: 11px; font-weight: 600;
    cursor: pointer; transition: all calc(0.16s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .nt-mode-btn.active {{ background: var(--accent); color: #111; }}
  .nt-tasks {{
    display: flex; flex-direction: column; gap: 6px; max-height: 175px; overflow-y: auto; overflow-x: hidden;
    margin-bottom: 8px; width: 100%; box-sizing: border-box;
    scrollbar-width: thin;
    scrollbar-color: color-mix(in srgb, var(--accent) 55%, transparent) transparent;
  }}
  .nt-tasks::-webkit-scrollbar {{ width: 5px; }}
  .nt-tasks::-webkit-scrollbar-thumb {{ background: color-mix(in srgb, var(--accent) 55%, rgba(255,255,255,0.2)); border-radius: 999px; }}
  .nt-task-row {{
    display: flex; align-items: center; gap: 7px; padding: 6px 8px; border-radius: 9px;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.10);
    transition: transform calc(0.16s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1), opacity 0.16s;
  }}
  .nt-task-row.done {{ opacity: 0.62; }}
  .nt-check {{
    width: 18px; height: 18px; border-radius: 50%; flex-shrink: 0;
    border: 1.8px solid rgba(255,255,255,0.52); background: transparent;
    cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
    font-size: 10px; color: #111; font-weight: 900;
    transition: all calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .nt-check:hover {{ border-color: var(--accent); transform: scale(1.08); }}
  .nt-check.done {{ background: var(--accent); border-color: var(--accent); transform: scale(1.06); }}
  .nt-task-inp {{
    flex: 1; min-width: 0; background: transparent; border: none; outline: none;
    color: var(--text); font-size: 12.5px;
  }}
  .nt-task-inp.done {{ text-decoration: line-through; color: var(--muted); }}
  .nt-task-act {{
    border: none; background: transparent; color: var(--muted); font-size: 10px;
    padding: 2px 3px; border-radius: 4px; cursor: pointer;
  }}
  .nt-task-act:hover {{ background: rgba(255,255,255,0.16); color: #fff; }}
  .nt-task-act.del:hover {{ color: #ff6b6b; background: rgba(255,107,107,0.2); }}
  .nt-divider {{
    height: 1px; background: rgba(255,255,255,0.16); margin: 10px 0;
  }}
  .nt-textarea {{
    box-sizing: border-box; width: 100%; max-width: 100%; min-height: 104px; max-height: 200px; resize: vertical; overflow-y: auto;
    padding: 9px 10px; border-radius: 10px;
    border: 1px solid rgba(255,255,255,0.18);
    background: rgba(10,12,18,0.52); color: var(--text);
    font-family: inherit; font-size: 12.5px; line-height: 1.45; outline: none;
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.28) transparent;
  }}
  .nt-textarea:focus {{ border-color: var(--accent); }}
  .cust-row {{
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 7px 9px; border-radius: 9px; margin-bottom: 5px;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.12);
    transition: background 0.14s ease, transform calc(0.14s * var(--anim-scale)) ease;
  }}
  .cust-row:hover {{ background: rgba(255,255,255,0.11); }}
  .cust-left {{ display: flex; align-items: center; gap: 8px; font-size: 12.5px; cursor: pointer; }}
  .cust-btns {{ display: flex; gap: 4px; }}
  .cust-arrow {{
    padding: 2px 7px; border-radius: 6px; border: 1px solid rgba(255,255,255,0.2);
    background: rgba(255,255,255,0.08); color: #fff; font-size: 11px; cursor: pointer;
  }}
  .cust-arrow:hover {{ border-color: var(--accent); color: var(--accent); }}
  .menu-shortcut {{ font-size: 11px; color: var(--muted); flex-shrink: 0; margin-left: 12px; }}
  .menu-update-pill {{
    display: inline-flex; align-items: center; justify-content: center;
    gap: 6px; padding: 6px 12px; border-radius: 999px;
    background: #2563eb; border: 1px solid #60a5fa;
    color: #ffffff; font-size: 12.5px; font-weight: 700;
    cursor: pointer; margin: 2px 4px 6px; width: calc(100% - 8px);
    box-shadow: 0 4px 14px rgba(37, 99, 235, 0.50);
    transition: background 0.14s ease, transform 0.12s ease;
  }}
  .menu-update-pill:hover {{ background: #3b82f6; transform: translateY(-1px); }}
  .kiro-tooltip {{
    position: fixed;
    z-index: 90;
    padding: 4px 10px;
    border-radius: 8px;
    background: rgba(20, 24, 34, 0.94);
    border: 1px solid rgba(255,255,255,0.22);
    color: #ffffff;
    font-size: 11.5px;
    font-weight: 600;
    pointer-events: none;
    white-space: nowrap;
    box-shadow: 0 8px 20px rgba(0,0,0,0.45);
    opacity: 0;
    transform: translate(-50%, -4px) scale(0.95);
    transition: opacity calc(0.12s * var(--anim-scale)) ease, transform calc(0.14s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .kiro-tooltip.show {{ opacity: 1; transform: translate(-50%, 0) scale(1); }}
  @keyframes tpReveal {{
    from {{ opacity: 0; transform: translateY(-7px) scale(0.93); }}
    to {{ opacity: 1; transform: translateY(0) scale(1); }}
  }}
  @keyframes tpContentSwap {{
    from {{ opacity: 0.25; transform: scale(0.975) translateY(3px); }}
    to {{ opacity: 1; transform: scale(1) translateY(0); }}
  }}
  .tab-preview-card {{
    position: fixed;
    z-index: 80;
    width: 278px;
    padding: 11px 12px 12px;
    border-radius: 14px;
    background: linear-gradient(155deg, rgba(38, 44, 62, 0.96) 0%, rgba(18, 22, 32, 0.97) 100%);
    backdrop-filter: blur(28px) saturate(200%);
    -webkit-backdrop-filter: blur(28px) saturate(200%);
    border: 1px solid rgba(255,255,255,0.26);
    box-shadow: 0 16px 38px rgba(0,0,0,0.62), inset 0 1px 0 rgba(255,255,255,0.28);
    pointer-events: none;
    opacity: 0;
    transform: translateY(-6px) scale(0.94);
    transform-origin: var(--tp-arrow-x, 50%) -8px;
    overflow: visible;
    transition: opacity calc(0.15s * var(--anim-scale)) ease, transform calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .tab-preview-card.sliding {{
    transition: left calc(0.2s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1), top calc(0.2s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1), opacity calc(0.15s * var(--anim-scale)) ease, transform calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .tab-preview-card::before {{
    display: none !important;
    content: none;
  }}
  .tab-preview-card.show {{
    opacity: 1;
    transform: translateY(0) scale(1);
  }}
  .tab-preview-card.show.entering {{
    animation: tpReveal calc(0.22s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1) both;
  }}
  .tp-inner {{ will-change: opacity, transform; }}
  .tp-inner.tp-switching {{
    animation: tpContentSwap calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1) both;
  }}
  .tp-win {{
    margin-top: 8px;
    border-radius: 9px;
    overflow: hidden;
    border: 1px solid rgba(255,255,255,0.16);
    background: rgba(10, 12, 18, 0.78);
  }}
  .tp-win-bar {{
    display: flex; align-items: center; gap: 5px;
    padding: 4px 8px;
    background: rgba(255,255,255,0.06);
    border-bottom: 1px solid rgba(255,255,255,0.1);
    font-size: 9.5px; color: rgba(255,255,255,0.72);
  }}
  .tp-dot {{ width: 6px; height: 6px; border-radius: 99px; background: rgba(255,255,255,0.28); }}
  .tp-win-body {{
    position: relative;
    height: 138px;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px;
    background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--accent) 18%, transparent), rgba(10,12,18,0.92));
    padding: 8px;
    text-align: center;
  }}
  .tp-win-body img {{ position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }}
  .tp-win-host {{ font-size: 12.5px; font-weight: 700; color: #fff; }}
  .tp-win-sub {{ font-size: 10px; color: rgba(255,255,255,0.68); }}
  .tp-title {{ font-size: 12.5px; font-weight: 600; color: #fff; word-break: break-word; line-height: 1.3; margin-bottom: 3px; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }}
  .tp-url {{ font-size: 10.5px; color: var(--muted); word-break: break-all; line-height: 1.28; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }}
  .tp-badge {{ display: inline-block; margin-top: 6px; padding: 2px 7px; border-radius: 6px; font-size: 10px; font-weight: 700; background: color-mix(in srgb, var(--accent) 26%, transparent); color: var(--accent); border: 1px solid color-mix(in srgb, var(--accent) 45%, transparent); }}
  .prof-emoji-grid {{
    display: grid; grid-template-columns: repeat(7, 1fr); gap: 4px;
    padding: 6px; margin-top: 6px; border-radius: 10px;
    background: rgba(10,12,18,0.62); border: 1px solid rgba(255,255,255,0.16);
    max-height: 132px; overflow-y: auto;
  }}
  .prof-emoji-opt {{
    height: 28px; border-radius: 6px; border: 1px solid transparent;
    background: transparent; font-size: 15px; cursor: pointer;
    transition: background 0.12s, transform 0.12s;
  }}
  .prof-emoji-opt:hover {{ background: rgba(255,255,255,0.18); transform: scale(1.12); }}
  .prof-emoji-opt.sel {{ border-color: var(--accent); background: color-mix(in srgb, var(--accent) 28%, transparent); }}
  @keyframes kiroSpin {{
    from {{ transform: rotate(0deg); }}
    to {{ transform: rotate(360deg); }}
  }}
  .nav-btn.spinning {{
    animation: kiroSpin 0.72s linear infinite;
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 55%, transparent);
  }}
  .load-bar {{
    position: fixed;
    top: 0;
    left: 0;
    height: 2.5px;
    width: 0%;
    z-index: 120;
    pointer-events: none;
    background: linear-gradient(90deg, var(--accent), color-mix(in srgb, var(--accent) 60%, #fff));
    box-shadow: 0 0 8px color-mix(in srgb, var(--accent) 70%, transparent);
    opacity: 0;
    transition: width 0.28s cubic-bezier(0.22,1,0.36,1), opacity 0.22s ease;
  }}
  .load-bar.active {{
    opacity: 1;
  }}
  .media-prompt {{
    position: fixed;
    top: 12px;
    right: 16px;
    z-index: 110;
    width: 300px;
    padding: 13px 15px;
    border-radius: 14px;
    background: linear-gradient(155deg, rgba(36, 42, 58, 0.96) 0%, rgba(18, 22, 32, 0.97) 100%);
    backdrop-filter: blur(28px) saturate(200%);
    -webkit-backdrop-filter: blur(28px) saturate(200%);
    border: 1px solid rgba(255,255,255,0.22);
    box-shadow: 0 16px 38px rgba(0,0,0,0.6), inset 0 1px 0 rgba(255,255,255,0.2);
    opacity: 0;
    transform: translateY(-8px) scale(0.96);
    pointer-events: none;
    transition: opacity calc(0.16s * var(--anim-scale)) ease, transform calc(0.18s * var(--anim-scale)) cubic-bezier(0.22,1,0.36,1);
  }}
  .media-prompt.show {{
    opacity: 1;
    transform: translateY(0) scale(1);
    pointer-events: auto;
  }}
  .mp-title {{ font-size: 13px; font-weight: 600; color: #fff; margin-bottom: 4px; }}
  .mp-sub {{ font-size: 11.5px; color: var(--muted); margin-bottom: 10px; line-height: 1.35; }}
  .mp-actions {{ display: flex; gap: 8px; justify-content: flex-end; }}
  .mp-btn {{
    padding: 6px 12px; border-radius: 8px; font-size: 11.5px; font-weight: 600;
    border: 1px solid rgba(255,255,255,0.2); background: rgba(255,255,255,0.08);
    color: #fff; cursor: pointer; transition: background 0.14s, transform 0.1s;
  }}
  .mp-btn:hover {{ background: rgba(255,255,255,0.16); transform: translateY(-1px); }}
  .mp-btn.allow {{
    background: var(--accent); color: #111; border-color: var(--accent);
  }}
  .mp-btn.allow:hover {{ filter: brightness(1.08); }}
  @keyframes shieldShake {{
    0%, 100% {{ transform: translateX(0) rotate(0deg); }}
    18% {{ transform: translateX(-1.5px) rotate(-6deg); }}
    36% {{ transform: translateX(1.5px) rotate(6deg); }}
    54% {{ transform: translateX(-1.2px) rotate(-4deg); }}
    72% {{ transform: translateX(1.2px) rotate(4deg); }}
  }}
  .shield-btn {{
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    background: transparent;
    border: none;
    border-radius: 999px;
    padding: 0;
    font-size: 14px;
    line-height: 1;
    cursor: pointer;
    transition: background calc(0.22s * var(--anim-scale)) ease, filter calc(0.22s * var(--anim-scale)) ease, transform calc(0.14s * var(--anim-scale)) ease;
  }}
  .shield-btn:hover {{ transform: scale(1.12); }}
  .shield-btn.shield-good {{
    background: radial-gradient(circle, rgba(46, 213, 115, 0.42) 0%, rgba(46, 213, 115, 0.14) 58%, transparent 76%);
    filter: drop-shadow(0 0 6px rgba(46, 213, 115, 0.65));
  }}
  .shield-btn.shield-warn {{
    background: radial-gradient(circle, rgba(255, 193, 7, 0.48) 0%, rgba(255, 193, 7, 0.16) 58%, transparent 76%);
    filter: drop-shadow(0 0 7px rgba(255, 193, 7, 0.75));
  }}
  .shield-btn.shield-risk {{
    background: radial-gradient(circle, rgba(255, 71, 87, 0.56) 0%, rgba(255, 71, 87, 0.2) 58%, transparent 76%);
    filter: drop-shadow(0 0 8px rgba(255, 71, 87, 0.85));
    animation: shieldShake 1.35s ease-in-out infinite;
  }}
  .net-card {{
    padding: 8px 10px; border-radius: 10px; margin: 4px 0 6px;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.12);
    font-size: 11.5px; line-height: 1.45; color: var(--text);
  }}
  .net-card .net-row {{ display: flex; justify-content: space-between; align-items: center; gap: 8px; }}
  .net-badge-on {{ color: #2ed573; font-weight: 700; }}
  .net-badge-off {{ color: #ffa502; font-weight: 600; }}
  .tracker-row {{
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 5px 8px; border-radius: 8px; margin-bottom: 4px;
    background: rgba(255,255,255,0.05); font-size: 11.5px;
  }}
  .tracker-del {{
    background: rgba(255,71,87,0.18); border: 1px solid rgba(255,71,87,0.45);
    color: #ff8787; border-radius: 6px; padding: 2px 7px; font-size: 10.5px; cursor: pointer;
  }}
  .tracker-del:hover {{ background: rgba(255,71,87,0.34); color: #fff; }}
  .dl-hdr {{ display: flex; align-items: center; justify-content: space-between; padding: 4px 8px 6px; }}
  .dl-hdr-title {{ font-size: 12px; font-weight: 700; color: var(--accent); }}
  .dl-clear-btn {{
    padding: 2px 8px; border-radius: 6px; font-size: 10.5px; font-weight: 600;
    border: 1px solid rgba(255,107,107,0.4); background: rgba(255,71,87,0.14);
    color: #ff8787; cursor: pointer;
  }}
  .dl-clear-btn:hover {{ background: rgba(255,71,87,0.3); color: #fff; }}
  .dl-item-row {{
    display: flex; align-items: center; justify-content: space-between; gap: 6px;
    padding: 6px 8px; border-radius: 8px; font-size: 12px; color: var(--text);
  }}
  .dl-item-row:hover {{ background: rgba(255,255,255,0.10); }}
  .dl-item-info {{ flex: 1; min-width: 0; cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .dl-item-sub {{ font-size: 10.5px; color: var(--muted); }}
  .dl-item-acts {{ display: flex; align-items: center; gap: 3px; flex-shrink: 0; }}
  .dl-act-btn {{
    width: 22px; height: 22px; border-radius: 6px; border: 1px solid rgba(255,255,255,0.16);
    background: rgba(255,255,255,0.06); color: var(--text); font-size: 11px;
    display: inline-flex; align-items: center; justify-content: center; cursor: pointer; padding: 0;
  }}
  .dl-act-btn:hover {{ background: rgba(255,255,255,0.18); border-color: var(--accent); }}
  .dl-act-btn.del:hover {{ background: rgba(255,71,87,0.28); border-color: #ff6b6b; color: #ff8787; }}
  #dlBtn {{ position: relative; overflow: visible !important; }}
  @keyframes dlRingSpin {{ to {{ transform: rotate(360deg); }} }}
  @keyframes dlShake {{
    0%, 100% {{ transform: translateX(0) rotate(0deg); }}
    20% {{ transform: translateX(-2px) rotate(-10deg); }}
    40% {{ transform: translateX(2px) rotate(10deg); }}
    60% {{ transform: translateX(-2px) rotate(-6deg); }}
    80% {{ transform: translateX(2px) rotate(6deg); }}
  }}
  @keyframes dlDonePulse {{
    0% {{ box-shadow: 0 0 0 0 rgba(46,213,115,0.85); transform: scale(1); }}
    45% {{ box-shadow: 0 0 0 8px rgba(46,213,115,0); transform: scale(1.16); }}
    100% {{ box-shadow: 0 0 0 0 rgba(46,213,115,0); transform: scale(1); }}
  }}
  #dlBtn.dl-active::before {{
    content: '';
    position: absolute;
    inset: -3px;
    border-radius: 50%;
    padding: 2.5px;
    background: conic-gradient(from 0deg, var(--accent, #d4af37) 0deg 140deg, rgba(255,255,255,0.14) 140deg 360deg);
    -webkit-mask: linear-gradient(#000 0 0) content-box, linear-gradient(#000 0 0);
    -webkit-mask-composite: xor;
    mask-composite: exclude;
    animation: dlRingSpin 0.95s linear infinite;
    pointer-events: none;
  }}
  #dlBtn.dl-shake {{ animation: dlShake 0.45s cubic-bezier(0.36,0.07,0.19,0.97) both; }}
  #dlBtn.dl-done {{ animation: dlDonePulse 0.9s ease-out both; }}
  .dl-count-badge {{
    position: absolute;
    top: -4px;
    right: -4px;
    min-width: 15px;
    height: 15px;
    padding: 0 4px;
    border-radius: 999px;
    background: var(--accent, #d4af37);
    color: #111;
    font-size: 9.5px;
    font-weight: 800;
    line-height: 15px;
    text-align: center;
    box-shadow: 0 2px 6px rgba(0,0,0,0.45);
    pointer-events: none;
  }}
  .dl-bg-toggle {{
    display: flex; align-items: center; gap: 7px; padding: 4px 4px 2px;
    font-size: 11.5px; color: var(--text); cursor: pointer;
  }}
  body[data-pos="left"] .chrome-shell > .scroll-row-wrap:first-of-type,
  body[data-pos="right"] .chrome-shell > .scroll-row-wrap:first-of-type {{
    flex: 1 1 auto;
    min-height: 0;
    overflow: hidden;
  }}
  body[data-pos="left"] .tabbar,
  body[data-pos="right"] .tabbar {{
    height: 100%;
    width: 100%;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 8px;
  }}
  body[data-pos="left"] .navbar,
  body[data-pos="right"] .navbar {{
    height: auto;
    flex-wrap: wrap;
    gap: 6px;
    padding: 8px;
    flex-shrink: 0;
  }}
  body[data-pos="left"] .url-wrap,
  body[data-pos="right"] .url-wrap {{
    flex: 1 0 100%;
    min-width: 0;
    width: 100%;
  }}
  body[data-pos="left"] .toolbar-right,
  body[data-pos="right"] .toolbar-right {{
    flex: 1 1 auto;
    flex-wrap: wrap;
    justify-content: flex-start;
    gap: 4px;
  }}
  body[data-pos="left"] .bookmarks,
  body[data-pos="right"] .bookmarks {{
    height: auto;
    max-height: 110px;
    flex-wrap: wrap;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 4px 8px 8px;
  }}
  body[data-pos="left"] .kiro-hscroll,
  body[data-pos="right"] .kiro-hscroll,
  body[data-pos="left"] .edge-blur,
  body[data-pos="right"] .edge-blur {{
    display: none !important;
  }}
  {custom_css}
</style>
</head>
<body data-pos="{tab_pos}" data-preset="{preset}" class="{anim_body_class}">
  <div class="load-bar" id="loadBar"></div>
  <div class="chrome-shell" id="chromeShell">
    <div class="chrome-bg-layer" id="chromeBgLayer"></div>
    <div class="scroll-row-wrap"><div class="edge-blur left" id="tabBlurL"></div><div class="tabbar" id="tabbar"></div><div class="edge-blur right" id="tabBlurR"></div></div>
    <div class="kiro-hscroll" id="tabScrollTrack"><div class="kiro-hscroll-thumb" id="tabScrollThumb"></div></div>
    <div class="navbar">
      <button class="nav-btn" title="Back" onclick="send('go_back')">←</button>
      <button class="nav-btn" title="Forward" onclick="send('go_forward')">→</button>
      <button class="nav-btn" id="reloadBtn" title="Reload" onclick="if(window.kiroLoadStart) window.kiroLoadStart(); send('reload')">↻</button>
      <div class="url-wrap">
        <button class="shield-btn shield-good" id="shieldBtn" title="Privacy Shield" onclick="openShieldMenu(this)">🛡️</button>
        <input class="url-input" id="urlInput" placeholder="Search with Startpage or enter URL..." />
        <button class="pin-btn" title="Autofill Password" onclick="send('autofill_password')">🔑</button>
        <button class="pin-btn" id="pinBookmarkBtn" title="Pin / Manage Bookmark" onclick="openPinModal()">☆</button>
      </div>
      <div class="toolbar-right" id="toolbarRight"></div>
      <button class="nav-btn menu-btn" id="mainMenuBtn" title="Menu" onclick="openMainMenu(this)">≡</button>
    </div>
    <div class="scroll-row-wrap"><div class="edge-blur left" id="bmBlurL"></div><div class="bookmarks" id="bookmarks"></div><div class="edge-blur right" id="bmBlurR"></div></div>
    <div class="kiro-hscroll" id="bmScrollTrack"><div class="kiro-hscroll-thumb" id="bmScrollThumb"></div></div>
  </div>

  <div class="drag-detach-pill" id="dragDetachPill">↗ Drop on another Kiro window to merge, or release to pop out</div>
  <div class="kiro-toast" id="kiroToast"></div>
  <div class="kiro-tooltip" id="kiroTooltip"></div>
  <div class="tab-preview-card" id="tabPreviewCard"></div>
  <div class="media-prompt" id="mediaPrompt">
    <div class="mp-title" id="mpTitle">Permission Request</div>
    <div class="mp-sub" id="mpSub">This site wants access to your camera or microphone.</div>
    <div class="mp-actions">
      <button class="mp-btn" id="mpBlockBtn">Block</button>
      <button class="mp-btn allow" id="mpAllowBtn">Allow</button>
    </div>
  </div>
  <div class="media-prompt" id="popupPrompt" style="top: 12px; right: 16px;">
    <div class="mp-title" id="ppTitle">Pop-up Blocked</div>
    <div class="mp-sub" id="ppSub">This site wants to open a new tab.</div>
    <div class="mp-actions">
      <button class="mp-btn" id="ppDismissBtn">Dismiss</button>
      <button class="mp-btn allow" id="ppAllowBtn">Open Tab</button>
    </div>
  </div>
  <div class="media-prompt" id="autofillPrompt" style="top: 86px; right: 16px; max-width: min(360px, calc(100vw - 32px));">
    <div class="mp-title" id="afTitle">Autofill Password</div>
    <div class="mp-sub" id="afSub">Fill login details for this site?</div>
    <div class="mp-actions">
      <button class="mp-btn" id="afDismissBtn">Not Now</button>
      <button class="mp-btn allow" id="afFillBtn">Autofill</button>
    </div>
  </div>
  <div class="overlay-backdrop" id="overlayBackdrop" onclick="closeOverlays()"></div>
  <div id="notesMirrorLayer" style="display:none;position:fixed;z-index:15;pointer-events:none;box-sizing:border-box;padding:10px 18px 22px 18px;"></div>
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
  let draggedBmW = 88;
  let draggedBmH = 24;
  let draggedBmFromFolder = null;
  let openFolderId = null;
  let folderHoverOpenTimer = null;
  let folderDropIndex = null;
  let folderDropGapEl = null;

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
    send('set_chrome_overlay', {{ id: 2 }});
    toastTimer = setTimeout(() => {{
      el.classList.remove('show');
      const menuOpen = document.getElementById('floatingMenu').classList.contains('show');
      const modalOpen = document.getElementById('modalCard').classList.contains('show');
      if (!menuOpen && !modalOpen) send('set_chrome_overlay', {{ id: 0 }});
    }}, 2600);
  }};

  function syncNotesBackdrop() {{
    const fm = document.getElementById('floatingMenu');
    const backdrop = document.getElementById('overlayBackdrop');
    if (!backdrop) return;
    const isPinnedNotes = !!(notesPinned && fm && fm.classList.contains('show') && fm.classList.contains('notes-pop'));
    if (isPinnedNotes) {{
      backdrop.classList.remove('show');
    }}
  }}
  function setOverlay(open) {{
    if (open) syncChromeHeightVar();
    const fm = document.getElementById('floatingMenu');
    const isPinnedNotes = !!(open && notesPinned && fm && fm.classList.contains('show') && fm.classList.contains('notes-pop'));
    document.getElementById('overlayBackdrop').classList.toggle('show', open && !isPinnedNotes);
    send('set_chrome_overlay', {{ id: open ? 1 : 0 }});
  }}

  let activeAnchorKey = null;
  function clearActiveToolGlow() {{
    document.querySelectorAll('.tool-open').forEach(el => el.classList.remove('tool-open'));
    activeAnchorKey = null;
  }}
  function setActiveToolGlow(el) {{
    clearActiveToolGlow();
    if (el) {{
      el.classList.add('tool-open');
      activeAnchorKey = el.id || el.dataset.toolKey || null;
    }}
  }}
  let notesPinned = false;
  let notesKeepPinned = true;
  let activeMenuAnchorId = null;

  window.__kiroSetPinState = function(pinned) {{
    notesKeepPinned = !!pinned;
  }};

  function shouldToggleCloseMenu(anchorEl) {{
    const menu = document.getElementById('floatingMenu');
    const id = anchorEl && anchorEl.id ? anchorEl.id : null;
    if (menu && menu.classList.contains('show') && id && activeMenuAnchorId === id) {{
      closeOverlays(false);
      return true;
    }}
    return false;
  }}

  window.__kiroShowNotesLayer = function(show, nx, ny, nw, nh, arrowX, notesList) {{
    const layer = document.getElementById('notesMirrorLayer');
    if (!layer) return;
    if (!show) {{
      layer.style.display = 'none';
      layer.textContent = '';
      return;
    }}
    layer.style.left = Math.round(nx) + 'px';
    layer.style.top = Math.round(ny) + 'px';
    layer.style.width = Math.round(nw) + 'px';
    layer.style.height = Math.round(nh) + 'px';
    layer.style.display = 'block';
    const list = Array.isArray(notesList) && notesList.length ? notesList : (state.notes || []);
    const active = list.find(n => n.id === activeNoteTabId) || list[0] || {{ title: 'Quick List', mode: 'both', tasks: [], note: '' }};
    const mode = active.mode || 'both';
    const arrowLeft = (typeof arrowX === 'number' && arrowX > 0) ? Math.max(24, Math.min(340, Math.round(arrowX))) : 180;
    const esc = (s) => String(s || '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
    const tabsHtml = list.map(n => {{
      const isAct = n === active;
      return `<div style="display:inline-flex;align-items:center;gap:5px;padding:4px 9px;border-radius:8px;font-size:11.5px;white-space:nowrap;flex-shrink:0;border:1px solid ${{isAct ? 'var(--accent)' : 'rgba(255,255,255,0.14)'}};background:${{isAct ? 'color-mix(in srgb, var(--accent) 24%, rgba(20,24,34,0.85))' : 'rgba(255,255,255,0.06)'}};color:${{isAct ? '#fff' : 'rgba(255,255,255,0.65)'}};font-weight:${{isAct ? '600' : '400'}};"><span>${{esc(n.title || 'Notes')}}</span><span style="opacity:0.7;padding:0 2px;">×</span></div>`;
    }}).join('');
    const modesHtml = [['both', 'Both'], ['tasks', 'Tasks Only'], ['notes', 'Notes Only']].map(([val, lbl]) =>
      `<div style="flex:1;padding:4px 6px;border-radius:6px;text-align:center;font-size:11px;font-weight:600;background:${{mode === val ? 'var(--accent)' : 'transparent'}};color:${{mode === val ? '#111' : 'rgba(255,255,255,0.65)'}};">${{lbl}}</div>`
    ).join('');
    const tasksHtml = (mode === 'notes') ? '' :
      `<div style="display:flex;flex-direction:column;gap:6px;max-height:175px;overflow:hidden;margin-bottom:8px;width:100%;">` +
      (active.tasks || []).map(t =>
        `<div style="display:flex;align-items:center;gap:7px;padding:6px 8px;border-radius:9px;background:rgba(14,17,25,0.72);border:1px solid rgba(255,255,255,0.12);opacity:${{t.done ? '0.62' : '1'}};"><span style="width:18px;height:18px;border-radius:50%;flex-shrink:0;border:1.8px solid ${{t.done ? 'var(--accent)' : 'rgba(255,255,255,0.52)'}};background:${{t.done ? 'var(--accent)' : 'transparent'}};display:inline-flex;align-items:center;justify-content:center;font-size:10px;color:#111;font-weight:900;">${{t.done ? '✓' : ''}}</span><span style="flex:1;min-width:0;font-size:12.5px;color:${{t.done ? 'rgba(255,255,255,0.55)' : '#fff'}};text-decoration:${{t.done ? 'line-through' : 'none'}};overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${{esc(t.text || '')}}</span><span style="font-size:10px;color:rgba(255,255,255,0.55);letter-spacing:4px;">▲▼×</span></div>`
      ).join('') +
      `</div>` +
      `<div style="display:flex;gap:6px;align-items:center;"><div style="flex:1;min-width:0;padding:6px 9px;border-radius:8px;border:1px solid rgba(255,255,255,0.18);background:rgba(14,17,25,0.82);color:rgba(255,255,255,0.45);font-size:12.5px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">+ Add a task (press Enter)...</div><div style="padding:6px 12px;border-radius:8px;background:var(--accent);color:#111;font-size:12px;font-weight:700;flex-shrink:0;">Add</div></div>`;
    const dividerHtml = (mode === 'both') ? `<div style="height:1px;background:rgba(255,255,255,0.16);margin:10px 0;"></div>` : '';
    const noteHtml = (mode === 'tasks') ? '' :
      `<div style="width:100%;min-height:104px;max-height:200px;box-sizing:border-box;overflow:hidden;padding:9px 10px;border-radius:10px;border:1px solid rgba(255,255,255,0.18);background:rgba(14,17,25,0.82);color:#fff;font-size:12.5px;line-height:1.45;white-space:pre-wrap;word-break:break-word;">${{esc(active.note || '')}}</div>`;
    layer.innerHTML = `<div style="position:relative;box-sizing:border-box;width:100%;height:100%;background:rgba(26,30,42,0.92);backdrop-filter:blur(26px) saturate(165%);-webkit-backdrop-filter:blur(26px) saturate(165%);border:1px solid rgba(255,255,255,0.24);border-radius:14px;padding:12px;box-shadow:inset 0 1px 0 rgba(255,255,255,0.22),0 18px 42px rgba(0,0,0,0.58);overflow:hidden;">` +
      '' +
      `<div style="display:flex;align-items:center;gap:6px;padding-bottom:7px;margin-bottom:8px;border-bottom:1px solid rgba(255,255,255,0.14);"><div style="flex:1;min-width:0;display:flex;align-items:center;gap:4px;overflow:hidden;">${{tabsHtml}}</div><div style="width:24px;height:24px;border-radius:7px;border:1px solid rgba(255,255,255,0.18);background:rgba(255,255,255,0.08);color:#fff;display:inline-flex;align-items:center;justify-content:center;font-size:13px;flex-shrink:0;">+</div></div>` +
      `<div style="display:flex;gap:4px;margin-bottom:10px;background:rgba(14,17,25,0.78);padding:3px;border-radius:9px;border:1px solid rgba(255,255,255,0.12);">${{modesHtml}}</div>` +
      tasksHtml + dividerHtml + noteHtml +
      `</div>`;
  }};

  function repositionActiveMenu() {{
    if (typeof syncNotesAnchor === 'function') syncNotesAnchor();
    const menu = document.getElementById('floatingMenu');
    if (!menu || !menu.classList.contains('show') || !activeMenuAnchorId) return;
    const anchorEl = document.getElementById(activeMenuAnchorId);
    if (!anchorEl) return;
    const r = anchorEl.getBoundingClientRect();
    const menuW = Math.max(245, menu.offsetWidth || 260);
    const menuH = Math.max(80, menu.offsetHeight || 220);
    const tabPos = document.body.dataset.pos || (state && state.tabPosition) || 'top';
    let leftPos = 10;
    let topPos = 10;
    if (tabPos === 'bottom') {{
      topPos = Math.max(8, Math.round(r.top - menuH - 10));
      leftPos = Math.round(r.left + r.width / 2 - menuW / 2);
      const maxLeft = Math.max(10, window.innerWidth - menuW - 10);
      leftPos = Math.max(10, Math.min(leftPos, maxLeft));
      menu.style.setProperty('--arrow-display', 'none');
    }} else if (tabPos === 'left') {{
      leftPos = Math.min(Math.max(10, window.innerWidth - menuW - 10), Math.round(r.right + 10));
      topPos = Math.max(8, Math.min(Math.round(r.top), Math.max(8, window.innerHeight - menuH - 8)));
      menu.style.setProperty('--arrow-display', 'none');
    }} else if (tabPos === 'right') {{
      leftPos = Math.max(8, Math.round(r.left - menuW - 10));
      topPos = Math.max(8, Math.min(Math.round(r.top), Math.max(8, window.innerHeight - menuH - 8)));
      menu.style.setProperty('--arrow-display', 'none');
    }} else {{
      topPos = Math.round(r.bottom + 10);
      leftPos = Math.round(r.left + r.width / 2 - menuW / 2);
      const maxLeft = Math.max(10, window.innerWidth - menuW - 10);
      leftPos = Math.max(10, Math.min(leftPos, maxLeft));
      const arrowX = Math.max(18, Math.min(menuW - 18, Math.round(r.left + r.width / 2 - leftPos)));
      menu.style.setProperty('--arrow-display', 'block');
      menu.style.setProperty('--arrow-x', arrowX + 'px');
    }}
    menu.style.left = leftPos + 'px';
    menu.style.top = topPos + 'px';
  }}
  window.addEventListener('resize', repositionActiveMenu);

  function closeOverlays(forceClose = false) {{
    if (!forceClose && notesPinned) {{
      const fm = document.getElementById('floatingMenu');
      if (fm && fm.classList.contains('show') && fm.classList.contains('notes-pop')) {{
        return;
      }}
    }}
    if (forceClose && notesPinned) {{
      notesPinned = false;
      send('set_notes_pinned', {{ id: 0 }});
    }}
    hideTabPreview();
    const _tip = document.getElementById('kiroTooltip'); if (_tip) _tip.classList.remove('show');
    document.getElementById('floatingMenu').classList.remove('show');
    document.getElementById('modalCard').classList.remove('show');
    const _mi = document.getElementById('modalNameInput'); if (_mi) _mi.style.display = '';
    const _sb = document.getElementById('modalSaveBtn'); if (_sb) _sb.style.display = '';
    clearActiveToolGlow();
    modalMode = null;
    modalTargetId = null;
    pendingDownload = null;
    setOverlay(false);
  }}

  document.addEventListener('keydown', (e) => {{
    if (e.key === 'Escape') closeOverlays(true);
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
    if (modalMode === 'delete_profile' && modalTargetId) {{
      const id = modalTargetId;
      document.getElementById('modalNameInput').style.display = '';
      document.getElementById('modalSaveBtn').style.display = '';
      closeOverlays();
      send('delete_account', {{ core: id }});
      return;
    }}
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
    const m = document.getElementById('floatingMenu');
    m.classList.remove('show');
    m.style.opacity = '';
    m.style.pointerEvents = '';
    m.style.transition = '';
    delete m.dataset.folderId;
    delete m.dataset.owner;
    activeMenuAnchorId = null;
    openFolderId = null;
    clearFolderDropGap();
    if (typeof clearActiveToolGlow === 'function') clearActiveToolGlow();
  }}

  function showMenuAt(x, y, builder, anchorEl = null) {{
    document.getElementById('modalCard').classList.remove('show');
    const menu = document.getElementById('floatingMenu');
    menu.style.opacity = '';
    menu.style.pointerEvents = '';
    menu.style.transition = '';
    delete menu.dataset.folderId;
    openFolderId = null;
    clearFolderDropGap();
    menu.classList.remove('notes-pop');
    menu.classList.remove('docked');
    menu.style.minWidth = '';
    menu.style.maxHeight = '';
    menu.style.overflowY = 'visible';
    menu.textContent = '';
    const inner = document.createElement('div');
    inner.className = 'floating-menu-scroll';
    menu.appendChild(inner);
    activeMenuAnchorId = (anchorEl && anchorEl.id) ? anchorEl.id : null;
    if (anchorEl) setActiveToolGlow(anchorEl);
    else clearActiveToolGlow();
    builder(inner);
    // Always position directly below toolbar button (never clamped up over the toolbar!)
    menu.style.left = '0px';
    menu.style.top = '0px';
    menu.classList.add('show');
    const menuW = Math.max(245, menu.offsetWidth || 260);
    let leftPos = x;
    let topPos = y;
    if (anchorEl) {{
      const r = anchorEl.getBoundingClientRect();
      const menuH = Math.max(80, menu.offsetHeight || 220);
      const tabPos = document.body.dataset.pos || (state && state.tabPosition) || 'top';
      if (tabPos === 'bottom') {{
        topPos = Math.max(8, Math.round(r.top - menuH - 10));
        leftPos = Math.round(r.left + r.width / 2 - menuW / 2);
        const maxLeft = Math.max(10, window.innerWidth - menuW - 10);
        leftPos = Math.max(10, Math.min(leftPos, maxLeft));
        menu.style.setProperty('--arrow-display', 'none');
      }} else if (tabPos === 'left') {{
        leftPos = Math.min(Math.max(10, window.innerWidth - menuW - 10), Math.round(r.right + 10));
        topPos = Math.max(8, Math.min(Math.round(r.top), Math.max(8, window.innerHeight - menuH - 8)));
        menu.style.setProperty('--arrow-display', 'none');
      }} else if (tabPos === 'right') {{
        leftPos = Math.max(8, Math.round(r.left - menuW - 10));
        topPos = Math.max(8, Math.min(Math.round(r.top), Math.max(8, window.innerHeight - menuH - 8)));
        menu.style.setProperty('--arrow-display', 'none');
      }} else {{
        topPos = Math.round(r.bottom + 10);
        leftPos = Math.round(r.left + r.width / 2 - menuW / 2);
        const maxLeft = Math.max(10, window.innerWidth - menuW - 10);
        leftPos = Math.max(10, Math.min(leftPos, maxLeft));
        const arrowX = Math.max(18, Math.min(menuW - 18, Math.round(r.left + r.width / 2 - leftPos)));
        menu.style.setProperty('--arrow-display', 'block');
        menu.style.setProperty('--arrow-x', arrowX + 'px');
      }}
    }} else {{
      const maxLeft = Math.max(10, window.innerWidth - menuW - 10);
      leftPos = Math.max(10, Math.min(leftPos, maxLeft));
      topPos = Math.max(8, topPos);
      menu.style.setProperty('--arrow-display', 'none');
    }}
    menu.style.left = leftPos + 'px';
    menu.style.top = topPos + 'px';
    setOverlay(true);
    syncNotesBackdrop();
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
    if (shouldToggleCloseMenu(anchorEl)) return;
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.left, rect.bottom + 10, (menu) => {{
      const pHdr = document.createElement('div');
      pHdr.className = 'menu-empty';
      pHdr.style.fontWeight = '600';
      pHdr.style.color = 'var(--accent)';
      pHdr.textContent = 'Profiles';
      menu.appendChild(pHdr);
      const accs = (state.accounts && state.accounts.accounts) || [];
      const activeId = (state.accounts && state.accounts.active_id) || 'personal';
      accs.forEach(a => {{
        const row = document.createElement('div');
        row.className = 'menu-item';
        const isDefault = a.id === 'personal';
        const label = isDefault ? '🗂️ Default Profile' : (a.icon + ' ' + a.name);
        const span = document.createElement('span');
        span.textContent = (a.id === activeId ? '✓ ' : '   ') + label;
        row.appendChild(span);
        if (!isDefault) {{
          const del = document.createElement('span');
          del.textContent = '×';
          del.title = 'Delete profile';
          del.style.color = '#ff6b6b';
          del.style.padding = '0 4px';
          del.onclick = (e) => {{
            e.stopPropagation();
            openDeleteProfileConfirm(a);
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
      let pickedProfEmoji = '😀';
      const emojiBtn = document.createElement('button');
      emojiBtn.type = 'button';
      emojiBtn.className = 'pop-inp';
      emojiBtn.style.maxWidth = '44px';
      emojiBtn.style.textAlign = 'center';
      emojiBtn.style.cursor = 'pointer';
      emojiBtn.textContent = pickedProfEmoji;
      emojiBtn.title = 'Pick profile emoji';

      const emojiGrid = document.createElement('div');
      emojiGrid.className = 'prof-emoji-grid';
      emojiGrid.style.display = 'none';
      PROFILE_EMOJIS.forEach(em => {{
        const eb = document.createElement('button');
        eb.type = 'button';
        eb.className = 'prof-emoji-opt' + (em === pickedProfEmoji ? ' sel' : '');
        eb.textContent = em;
        eb.onclick = (e) => {{
          e.stopPropagation();
          pickedProfEmoji = em;
          emojiBtn.textContent = em;
          emojiGrid.querySelectorAll('.prof-emoji-opt').forEach(x => x.classList.toggle('sel', x.textContent === em));
          emojiGrid.style.display = 'none';
        }};
        emojiGrid.appendChild(eb);
      }});
      emojiBtn.onclick = (e) => {{
        e.stopPropagation();
        emojiGrid.style.display = emojiGrid.style.display === 'none' ? 'grid' : 'none';
      }};

      const nameInp = document.createElement('input');
      nameInp.className = 'pop-inp';
      nameInp.placeholder = 'New profile name...';
      const createBtn = document.createElement('button');
      createBtn.className = 'pop-btn';
      createBtn.textContent = 'Create';
      const doCreate = () => {{
        const n = nameInp.value.trim();
        if (!n) return;
        closeOverlays();
        send('create_account', {{ title: n, core: pickedProfEmoji }});
      }};
      createBtn.onclick = doCreate;
      nameInp.addEventListener('keydown', (e) => {{ if (e.key === 'Enter') doCreate(); }});
      row1.appendChild(emojiBtn);
      row1.appendChild(nameInp);
      row1.appendChild(createBtn);
      form.appendChild(row1);
      form.appendChild(emojiGrid);
      menu.appendChild(form);
      setTimeout(() => nameInp.focus(), 40);
    }}, anchorEl);
  }}

  function openDeleteProfileConfirm(profile) {{
    closeMenuOnly();
    modalMode = 'delete_profile';
    modalTargetId = profile.id;
    document.getElementById('modalTitle').textContent = 'Delete Profile "' + (profile.name || profile.id) + '"?';
    document.getElementById('modalNameWrap').style.display = 'block';
    document.getElementById('modalNameLabel').textContent = profile.has_data
      ? 'This profile has saved data (history, notes, tabs, bookmarks, or cookies) you may want to back up first. Deleting it will permanently erase all data in this profile.'
      : 'This will permanently delete this profile and its settings. This cannot be undone.';
    document.getElementById('modalNameInput').style.display = 'none';
    document.getElementById('modalUrlWrap').style.display = 'none';
    document.getElementById('modalEmojiWrap').style.display = 'none';
    document.getElementById('modalFolderWrap').style.display = 'none';
    document.getElementById('modalDeleteBtn').style.display = 'inline-block';
    document.getElementById('modalDeleteBtn').textContent = 'Delete Permanently';
    document.getElementById('modalSaveBtn').style.display = 'none';
    document.getElementById('modalCard').classList.add('show');
    setOverlay(true);
  }}

  function openDownloadsMenu(anchorEl, forceRefresh = false) {{
    const liveAnchor = document.getElementById('dlBtn') || anchorEl;
    if (!forceRefresh && shouldToggleCloseMenu(liveAnchor)) return;
    const rect = liveAnchor ? liveAnchor.getBoundingClientRect() : {{ right: window.innerWidth - 16, bottom: 82 }};
    showMenuAt(Math.max(12, rect.right - 310), rect.bottom + 10, (menu) => {{
      menu.style.minWidth = '310px';
      const dls = state.downloads || [];
      const hdr = document.createElement('div');
      hdr.className = 'dl-hdr';
      const hTitle = document.createElement('span');
      hTitle.className = 'dl-hdr-title';
      hTitle.textContent = 'Downloads';
      hdr.appendChild(hTitle);
      if (dls.length > 0) {{
        const clr = document.createElement('button');
        clr.type = 'button';
        clr.className = 'dl-clear-btn';
        clr.textContent = 'Clear All';
        clr.onclick = (e) => {{
          e.stopPropagation();
          send('clear_downloads');
          state.downloads = [];
          openDownloadsMenu(document.getElementById('dlBtn') || anchorEl, true);
        }};
        hdr.appendChild(clr);
      }}
      menu.appendChild(hdr);

      if (dls.length === 0) {{
        const empty = document.createElement('div');
        empty.className = 'menu-empty';
        empty.textContent = 'No downloads yet';
        menu.appendChild(empty);
      }} else {{
        dls.slice(0, 12).forEach(d => {{
          const row = document.createElement('div');
          row.className = 'dl-item-row';
          const info = document.createElement('div');
          info.className = 'dl-item-info';
          info.title = (d.filename || 'file') + ' — ' + (d.status || '');
          const fn = document.createElement('div');
          fn.textContent = '📄 ' + (d.filename || 'download');
          fn.style.overflow = 'hidden';
          fn.style.textOverflow = 'ellipsis';
          const sub = document.createElement('div');
          sub.className = 'dl-item-sub';
          sub.textContent = d.status || '';
          info.appendChild(fn);
          info.appendChild(sub);
          info.onclick = () => {{ closeOverlays(); send('open_download_item', {{ url: d.path || '' }}); }};
          row.appendChild(info);

          const acts = document.createElement('div');
          acts.className = 'dl-item-acts';
          const st = (d.status || '').toLowerCase();
          if (st === 'downloading') {{
            const pauseBtn = document.createElement('button');
            pauseBtn.type = 'button';
            pauseBtn.className = 'dl-act-btn';
            pauseBtn.textContent = '⏸';
            pauseBtn.title = 'Pause download';
            pauseBtn.onclick = (e) => {{
              e.stopPropagation();
              send('pause_download', {{ core: d.id || d.url || '' }});
            }};
            acts.appendChild(pauseBtn);
          }} else if (st === 'paused') {{
            const resBtn = document.createElement('button');
            resBtn.type = 'button';
            resBtn.className = 'dl-act-btn';
            resBtn.textContent = '▶';
            resBtn.title = 'Resume download';
            resBtn.onclick = (e) => {{
              e.stopPropagation();
              send('resume_download', {{ core: d.id || d.url || '' }});
            }};
            acts.appendChild(resBtn);
          }}
          if (d.url && /^https?:\/\//i.test(d.url)) {{
            const retryBtn = document.createElement('button');
            retryBtn.type = 'button';
            retryBtn.className = 'dl-act-btn';
            retryBtn.textContent = '↻';
            retryBtn.title = 'Re-download / Retry';
            retryBtn.onclick = (e) => {{
              e.stopPropagation();
              send('retry_download', {{ core: d.id || d.url || '', url: d.url, title: d.filename || 'download' }});
            }};
            acts.appendChild(retryBtn);
          }}
          const delBtn = document.createElement('button');
          delBtn.type = 'button';
          delBtn.className = 'dl-act-btn del';
          delBtn.textContent = '×';
          delBtn.title = 'Delete from list';
          delBtn.onclick = (e) => {{
            e.stopPropagation();
            send('delete_download', {{ core: d.id || d.url || '' }});
          }};
          acts.appendChild(delBtn);

          row.appendChild(acts);
          menu.appendChild(row);
        }});
      }}

      addMenuSep(menu);

      // Network & Generic VPN hookup card
      const ni = state.netInfo || {{ wifi: false, ethernet: false, vpn: false }};
      const installedVpns = Array.isArray(state.installedVpns) ? state.installedVpns : [];
      const savedVpn = (state.vpnApp || '').trim();
      const netCard = document.createElement('div');
      netCard.className = 'net-card';
      netCard.onclick = (e) => e.stopPropagation();

      const dualRow = document.createElement('div');
      dualRow.className = 'net-row';
      const dualLbl = document.createElement('span');
      dualLbl.textContent = 'Links: ' + (ni.wifi ? 'Wi-Fi' : '') + (ni.wifi && ni.ethernet ? ' + ' : '') + (ni.ethernet ? 'Ethernet' : '') + ((!ni.wifi && !ni.ethernet) ? 'Standard' : '');
      const dualBadge = document.createElement('span');
      dualBadge.className = (ni.wifi && ni.ethernet) ? 'net-badge-on' : 'net-badge-off';
      dualBadge.textContent = (ni.wifi && ni.ethernet) ? 'Dual Boost Ready' : 'Single Link';
      dualRow.appendChild(dualLbl);
      dualRow.appendChild(dualBadge);
      netCard.appendChild(dualRow);

      const vpnRow = document.createElement('div');
      vpnRow.className = 'net-row';
      vpnRow.style.marginTop = '5px';
      const vpnLbl = document.createElement('span');
      vpnLbl.id = 'dlVpnLbl';
      vpnLbl.textContent = ni.vpn ? '🛡️ VPN Tunnel Active' : '⚠️ No VPN Active';
      const vpnAct = document.createElement('span');
      vpnAct.id = 'dlVpnAct';
      vpnAct.className = ni.vpn ? 'net-badge-on' : 'net-badge-off';
      vpnAct.textContent = savedVpn ? ('Open ' + savedVpn + ' ↗') : (ni.vpn ? 'Protected' : 'Set VPN ▾');
      vpnAct.style.cursor = 'pointer';
      vpnAct.style.textDecoration = 'underline';
      const vpnSetup = document.createElement('div');
      vpnSetup.style.cssText = 'display:none;margin-top:6px;flex-direction:column;gap:5px;';
      vpnAct.onclick = (e) => {{
        e.stopPropagation();
        if (savedVpn && !ni.vpn) {{
          send('launch_vpn', {{ core: savedVpn }});
        }} else {{
          vpnSetup.style.display = vpnSetup.style.display === 'none' ? 'flex' : 'none';
        }}
      }};
      vpnRow.appendChild(vpnLbl);
      vpnRow.appendChild(vpnAct);
      netCard.appendChild(vpnRow);

      if (savedVpn) {{
        const chgRow = document.createElement('div');
        chgRow.style.cssText = 'display:flex;justify-content:space-between;align-items:center;margin-top:4px;font-size:10.5px;color:var(--muted);';
        const curLbl = document.createElement('span');
        curLbl.textContent = 'Hooked up: ' + savedVpn;
        const chgBtn = document.createElement('span');
        chgBtn.textContent = 'Change';
        chgBtn.style.cssText = 'cursor:pointer;text-decoration:underline;color:var(--accent);';
        chgBtn.onclick = (e) => {{
          e.stopPropagation();
          vpnSetup.style.display = vpnSetup.style.display === 'none' ? 'flex' : 'none';
        }};
        chgRow.appendChild(curLbl);
        chgRow.appendChild(chgBtn);
        netCard.appendChild(chgRow);
      }}

      const vpnSel = document.createElement('select');
      vpnSel.className = 'pop-sel';
      const noneOpt = document.createElement('option');
      noneOpt.value = '';
      noneOpt.textContent = 'Select installed VPN app...';
      vpnSel.appendChild(noneOpt);
      installedVpns.forEach(name => {{
        const opt = document.createElement('option');
        opt.value = name;
        opt.textContent = name;
        if (savedVpn === name) opt.selected = true;
        vpnSel.appendChild(opt);
      }});
      const customOpt = document.createElement('option');
      customOpt.value = '__custom__';
      customOpt.textContent = 'Custom VPN app or path...';
      if (savedVpn && !installedVpns.includes(savedVpn)) customOpt.selected = true;
      vpnSel.appendChild(customOpt);

      const vpnInp = document.createElement('input');
      vpnInp.className = 'pop-inp';
      vpnInp.placeholder = 'VPN app name or path';
      vpnInp.value = savedVpn;
      vpnSel.onchange = () => {{
        if (vpnSel.value && vpnSel.value !== '__custom__') vpnInp.value = vpnSel.value;
      }};
      const vpnSaveRow = document.createElement('div');
      vpnSaveRow.className = 'pop-row';
      const vpnSaveBtn = document.createElement('button');
      vpnSaveBtn.type = 'button';
      vpnSaveBtn.className = 'pop-btn';
      vpnSaveBtn.textContent = 'Save VPN';
      vpnSaveBtn.onclick = (e) => {{
        e.stopPropagation();
        const chosen = vpnInp.value.trim() || (vpnSel.value !== '__custom__' ? vpnSel.value : '');
        state.vpnApp = chosen;
        send('save_vpn_pref', {{ core: chosen }});
        vpnSetup.style.display = 'none';
        openDownloadsMenu(document.getElementById('dlBtn') || anchorEl, true);
      }};
      vpnSaveRow.appendChild(vpnInp);
      vpnSaveRow.appendChild(vpnSaveBtn);
      vpnSetup.appendChild(vpnSel);
      vpnSetup.appendChild(vpnSaveRow);
      netCard.appendChild(vpnSetup);
      menu.appendChild(netCard);

      // Download mode, background toggle & custom manager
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
      sel.onchange = () => {{
        state.downloadMode = sel.value;
        send('save_download_prefs', {{ url: sel.value, core: state.downloadProgram || '', id: bgCb.checked ? 1 : 0 }});
      }};

      const bgLbl = document.createElement('label');
      bgLbl.className = 'dl-bg-toggle';
      const bgCb = document.createElement('input');
      bgCb.type = 'checkbox';
      bgCb.checked = !!state.continueDownloadsBg;
      bgCb.onchange = () => {{
        state.continueDownloadsBg = bgCb.checked;
        send('save_download_prefs', {{ url: sel.value, core: state.downloadProgram || '', id: bgCb.checked ? 1 : 0 }});
      }};
      const bgTxt = document.createElement('span');
      bgTxt.textContent = 'Keep downloading when Kiro is closed';
      bgLbl.appendChild(bgCb);
      bgLbl.appendChild(bgTxt);

      const settingsRow = document.createElement('div');
      settingsRow.className = 'pop-row';
      settingsRow.style.justifyContent = 'space-between';
      settingsRow.style.alignItems = 'center';
      settingsRow.style.gap = '8px';
      const curApp = document.createElement('span');
      curApp.style.fontSize = '11.5px';
      curApp.style.opacity = '0.78';
      curApp.style.overflow = 'hidden';
      curApp.style.textOverflow = 'ellipsis';
      curApp.style.whiteSpace = 'nowrap';
      const activeProg = (state.downloadProgram || '').trim();
      curApp.textContent = activeProg ? ('Manager: ' + activeProg.split(/[\/\\]/).pop()) : 'Manager: Kiro Default';
      const settingsBtn = document.createElement('button');
      settingsBtn.type = 'button';
      settingsBtn.className = 'pop-btn';
      settingsBtn.textContent = 'Download Settings…';
      settingsBtn.onclick = () => {{
        send('open_settings_section', {{ url: 'downloads' }});
        closeOverlays();
      }};
      settingsRow.appendChild(curApp);
      settingsRow.appendChild(settingsBtn);

      form.appendChild(sel);
      form.appendChild(bgLbl);
      form.appendChild(settingsRow);
      menu.appendChild(form);
    }}, liveAnchor);
  }}

  function openSplitMenu(anchorEl) {{
    if (shouldToggleCloseMenu(anchorEl)) return;
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.right - 260, rect.bottom + 10, (menu) => {{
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
    }}, anchorEl);
  }}

  function openZoomMenu(anchorEl) {{
    if (shouldToggleCloseMenu(anchorEl)) return;
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.right - 220, rect.bottom + 10, (menu) => {{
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
    }}, anchorEl);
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

  function ensureFolderDropGap() {{
    if (!folderDropGapEl) {{
      folderDropGapEl = document.createElement('div');
      folderDropGapEl.className = 'bm-folder-drop-gap';
    }}
    return folderDropGapEl;
  }}

  function clearFolderDropGap() {{
    folderDropIndex = null;
    if (folderDropGapEl) {{
      folderDropGapEl.classList.remove('open');
      if (folderDropGapEl.parentNode) folderDropGapEl.parentNode.removeChild(folderDropGapEl);
    }}
  }}

  function cancelFolderHoverOpen() {{
    if (folderHoverOpenTimer) {{
      clearTimeout(folderHoverOpenTimer);
      folderHoverOpenTimer = null;
    }}
  }}

  function openFolderDropdown(folder, anchorEl, keepOpenDuringDrag = false) {{
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.left, rect.bottom + 4, (menu) => {{
      menu.dataset.folderId = folder.id;
      openFolderId = folder.id;
      const children = (state.bookmarks || []).filter(b => !b.is_folder && b.parent_id === folder.id);
      if (children.length === 0) {{
        const empty = document.createElement('div');
        empty.className = 'menu-empty';
        empty.textContent = keepOpenDuringDrag ? 'Drop here (1st bookmark)' : 'Empty folder';
        menu.appendChild(empty);
      }} else {{
        children.forEach(c => {{
          const row = document.createElement('div');
          row.className = 'menu-item bm-child-drag';
          row.dataset.bmId = c.id;
          row.draggable = true;
          row.title = c.title + ' (Drag to reorder, move to another folder, or drop on the bookmarks bar)';
          row.textContent = (c.emoji || '🔖') + ' ' + c.title;
          row.ondragstart = (e) => {{
            const rr = row.getBoundingClientRect();
            draggedBmId = c.id;
            draggedBmW = Math.max(54, Math.min(220, Math.round(rr.width * 0.78)));
            draggedBmH = Math.max(22, Math.min(34, Math.round(rr.height)));
            draggedBmFromFolder = folder.id;
            row.style.opacity = '0.42';
            if (e.dataTransfer) {{
              e.dataTransfer.effectAllowed = 'move';
              e.dataTransfer.setData('text/kiro-bm-id', c.id);
              e.dataTransfer.setData('text/plain', c.id);
            }}
          }};
          row.ondragend = () => {{
            row.style.opacity = '';
            clearBmDropGap();
            clearFolderDropGap();
            cancelFolderHoverOpen();
            draggedBmId = null;
            draggedBmFromFolder = null;
            bmBar.classList.remove('drop-target-bar');
            document.querySelectorAll('.bm.drop-target').forEach(el => el.classList.remove('drop-target'));
            closeOverlays();
          }};
          row.onclick = () => {{ closeOverlays(); send('navigate', {{ url: c.url }}); }};
          row.oncontextmenu = (e) => {{
            e.preventDefault();
            e.stopPropagation();
            openBookmarkContextMenu(c, e.clientX, e.clientY);
          }};
          menu.appendChild(row);
        }});
      }}
      const sepMarker = addMenuSep(menu);
      addMenuItem(menu, '+ Add Current Page Here', () => openPinModal(folder.id));
      addMenuItem(menu, 'Rename Folder...', () => openRenameModal(folder));
      addMenuItem(menu, 'Delete Folder', () => {{ closeOverlays(); send('delete_bookmark_item', {{ core: folder.id }}); }}, true);

      // Drag-and-drop inside folder: reorder rows or auto-fade menu when dragging out
      menu.ondragover = (e) => {{
        if (!draggedBmId) return;
        e.preventDefault();
        e.stopPropagation();
        clearBmDropGap();
        bmBar.classList.remove('drop-target-bar');
        menu.style.opacity = '1';
        menu.style.pointerEvents = 'auto';
        const rows = Array.from(menu.querySelectorAll(':scope > .bm-child-drag'));
        let insertIdx = rows.length;
        let refEl = menu.querySelector(':scope > .menu-sep') || null;
        let visIdx = 0;
        for (let i = 0; i < rows.length; i++) {{
          const rEl = rows[i];
          if (rEl.dataset.bmId === draggedBmId) continue;
          const r = rEl.getBoundingClientRect();
          if (e.clientY < r.top + r.height / 2) {{
            insertIdx = visIdx;
            refEl = rEl;
            break;
          }}
          visIdx++;
          insertIdx = visIdx;
        }}
        folderDropIndex = insertIdx;
        const fGap = ensureFolderDropGap();
        fGap.style.setProperty('--bm-row-h', Math.max(24, Math.min(34, draggedBmH)) + 'px');
        if (refEl) {{
          if (fGap.nextSibling !== refEl) menu.insertBefore(fGap, refEl);
        }} else {{
          if (fGap.parentNode !== menu) menu.appendChild(fGap);
        }}
        requestAnimationFrame(() => fGap.classList.add('open'));
      }};
      menu.ondragleave = (e) => {{
        if (!draggedBmId) return;
        const mr = menu.getBoundingClientRect();
        const outside = e.clientX < mr.left - 8 || e.clientX > mr.right + 8 || e.clientY < mr.top - 8 || e.clientY > mr.bottom + 8;
        if (outside) {{
          clearFolderDropGap();
          // If dragging a bookmark out of this folder, auto-hide the menu smoothly (keep DOM alive for WKWebView drag)
          if (draggedBmFromFolder === folder.id) {{
            menu.style.transition = 'opacity 0.12s ease';
            menu.style.opacity = '0';
            menu.style.pointerEvents = 'none';
          }}
        }}
      }};
      menu.ondrop = (e) => {{
        if (!draggedBmId) return;
        e.preventDefault();
        e.stopPropagation();
        const id = draggedBmId;
        const idx = (folderDropIndex !== null) ? folderDropIndex : undefined;
        clearFolderDropGap();
        clearBmDropGap();
        cancelFolderHoverOpen();
        draggedBmId = null;
        draggedBmFromFolder = null;
        closeOverlays();
        const payload = {{ core: id, url: folder.id }};
        if (idx !== undefined) payload.id = idx;
        send('move_bookmark_item', payload);
      }};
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
  let bmDropIndex = null;
  let bmDropGapEl = null;

  function ensureBmDropGap() {{
    if (!bmDropGapEl) {{
      bmDropGapEl = document.createElement('div');
      bmDropGapEl.className = 'bm-drop-gap';
    }}
    return bmDropGapEl;
  }}

  function clearBmDropGap() {{
    bmDropIndex = null;
    if (bmDropGapEl) {{
      bmDropGapEl.classList.remove('open');
      if (bmDropGapEl.parentNode) bmDropGapEl.parentNode.removeChild(bmDropGapEl);
    }}
  }}

  function updateBmDropGap(clientX) {{
    const barRect = bmBar.getBoundingClientRect();
    // Auto-scroll bar smoothly when dragging near left/right edges so overflowing bars make room
    const edgePad = 36;
    if (clientX < barRect.left + edgePad && bmBar.scrollLeft > 0) {{
      bmBar.scrollLeft -= 10;
    }} else if (clientX > barRect.right - edgePad && bmBar.scrollLeft + bmBar.clientWidth < bmBar.scrollWidth) {{
      bmBar.scrollLeft += 10;
    }}

    const items = Array.from(bmBar.querySelectorAll(':scope > .bm'));
    let insertIdx = 0;
    let refEl = null;
    const firstVisible = items.find(el => el.dataset.bmId !== draggedBmId);
    if (firstVisible && clientX <= barRect.left + 20) {{
      insertIdx = 0;
      refEl = firstVisible;
    }} else {{
      let visibleIdx = 0;
      insertIdx = items.filter(el => el.dataset.bmId !== draggedBmId).length;
      for (let i = 0; i < items.length; i++) {{
        const el = items[i];
        if (el.dataset.bmId === draggedBmId) continue;
        const r = el.getBoundingClientRect();
        if (clientX < r.left + r.width / 2) {{
          insertIdx = visibleIdx;
          refEl = el;
          break;
        }}
        visibleIdx++;
        insertIdx = visibleIdx;
      }}
    }}
    bmDropIndex = insertIdx;
    const gap = ensureBmDropGap();
    gap.style.setProperty('--bm-gap-w', Math.max(44, Math.min(240, draggedBmW)) + 'px');
    gap.style.setProperty('--bm-gap-h', Math.max(20, Math.min(34, draggedBmH)) + 'px');
    if (refEl) {{
      if (gap.nextSibling !== refEl) bmBar.insertBefore(gap, refEl);
    }} else {{
      if (gap.parentNode !== bmBar || gap.nextSibling !== null) bmBar.appendChild(gap);
    }}
    requestAnimationFrame(() => gap.classList.add('open'));
  }}

  bmBar.ondragover = (e) => {{
    if (!draggedBmId) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
    bmBar.classList.add('drop-target-bar');
    // If dragging out of an open folder onto the bar, fade the folder menu out cleanly
    if (draggedBmFromFolder) {{
      const fm = document.getElementById('floatingMenu');
      if (fm && fm.dataset.folderId === draggedBmFromFolder) {{
        fm.style.transition = 'opacity 0.12s ease';
        fm.style.opacity = '0';
        fm.style.pointerEvents = 'none';
      }}
    }}
    updateBmDropGap(e.clientX);
  }};
  bmBar.ondragleave = (e) => {{
    if (!e.relatedTarget || !bmBar.contains(e.relatedTarget)) {{
      bmBar.classList.remove('drop-target-bar');
      clearBmDropGap();
    }}
  }};
  bmBar.ondrop = (e) => {{
    bmBar.classList.remove('drop-target-bar');
    cancelFolderHoverOpen();
    if (!draggedBmId) {{
      clearBmDropGap();
      return;
    }}
    e.preventDefault();
    const id = draggedBmId;
    const idx = (bmDropIndex !== null) ? bmDropIndex : undefined;
    clearBmDropGap();
    clearFolderDropGap();
    draggedBmId = null;
    draggedBmFromFolder = null;
    closeOverlays();
    const payload = {{ core: id, url: '' }};
    if (idx !== undefined) payload.id = idx;
    send('move_bookmark_item', payload);
  }};

  // Smooth animated tab dragging (live sliding neighbors + tear-off to new window)
  let __kiroLastExtGapIdx = null;
  let __kiroWasOutOfBar = false;

  window.setExternalTabDropGap = function(localX, tabTitle, incomingW) {{
    const tabbar = document.getElementById('tabbar');
    if (!tabbar) return;
    const tbLeft = tabbar.getBoundingClientRect().left;
    const relX = localX - tbLeft;
    const tabEls = Array.from(tabbar.querySelectorAll('.tab'));
    const addBtn = tabbar.querySelector('.new-tab-btn');
    const gap = 6;

    // Determine target insertion index with slight hysteresis to prevent flicker/clinginess
    let insertIdx = tabEls.length;
    for (let i = 0; i < tabEls.length; i++) {{
      const el = tabEls[i];
      let mid = el.offsetLeft + el.offsetWidth * 0.5;
      if (__kiroLastExtGapIdx !== null) {{
        if (i < __kiroLastExtGapIdx) mid -= 8;
        else if (i >= __kiroLastExtGapIdx) mid += 8;
      }}
      if (relX < mid) {{
        insertIdx = i;
        break;
      }}
    }}

    const desiredSlotW = Math.max(88, Math.min(220, Math.round(incomingW || (tabEls[0] ? tabEls[0].offsetWidth : 150))));
    const desiredShiftW = desiredSlotW + gap;
    const barRightPad = 10;
    const tabbarRight = Math.max(0, tabbar.clientWidth - barRightPad);
    const addBtnBaseRight = addBtn ? (addBtn.offsetLeft + addBtn.offsetWidth) : tabbarRight;
    const roomRight = Math.max(0, tabbarRight - addBtnBaseRight);

    // Move shifted tabs AND the + button together by the exact same offset so nothing ever passes +
    const effShiftW = Math.min(desiredShiftW, roomRight);
    const effSlotW = Math.max(0, effShiftW - gap);

    if (__kiroLastExtGapIdx === insertIdx) {{
      const existingSlot = document.getElementById('kiroExtDropSlot');
      if (existingSlot && existingSlot.textContent === (tabTitle || '')) return;
    }}
    __kiroLastExtGapIdx = insertIdx;

    // Slide tabs at/after insertIdx right by effShiftW
    tabEls.forEach((el, i) => {{
      if (i >= insertIdx && effShiftW > 0) {{
        el.style.transform = `translateX(${{effShiftW}}px)`;
      }} else {{
        el.style.transform = '';
      }}
    }});

    // Slide the + new-tab button right by the exact same effShiftW (acts as a sliding bookend)
    if (addBtn) {{
      addBtn.style.transform = effShiftW > 0 ? `translateX(${{effShiftW}}px)` : '';
    }}

    let slot = document.getElementById('kiroExtDropSlot');
    if (!slot) {{
      slot = document.createElement('div');
      slot.id = 'kiroExtDropSlot';
      slot.className = 'ext-drop-slot';
      tabbar.style.position = 'relative';
      tabbar.appendChild(slot);
    }}

    let slotLeft = 0;
    if (insertIdx < tabEls.length) {{
      slotLeft = tabEls[insertIdx].offsetLeft;
    }} else if (tabEls.length > 0) {{
      const lastEl = tabEls[tabEls.length - 1];
      slotLeft = lastEl.offsetLeft + lastEl.offsetWidth + gap;
    }}

    // Keep the drop indicator strictly inside the opened gap and left of the shifted + button
    const shiftedAddLeft = addBtn ? (addBtn.offsetLeft + effShiftW) : tabbarRight;
    const maxSlotRight = Math.max(0, shiftedAddLeft - gap);
    if (effSlotW >= 32) {{
      slot.style.width = Math.round(Math.min(effSlotW, Math.max(32, maxSlotRight - slotLeft))) + 'px';
      if (slotLeft + parseFloat(slot.style.width) > maxSlotRight) {{
        slotLeft = Math.max(0, maxSlotRight - parseFloat(slot.style.width));
      }}
      slot.style.borderRadius = '';
      slot.style.background = '';
      slot.textContent = tabTitle || '';
    }} else {{
      // Bar is full: render a crisp slim vertical indicator strictly left of +
      slot.style.width = '4px';
      slotLeft = Math.max(0, Math.min(slotLeft - 2, maxSlotRight - 4));
      slot.style.borderRadius = '3px';
      slot.style.background = 'var(--accent)';
      slot.textContent = '';
    }}
    slot.style.left = Math.round(slotLeft) + 'px';
    slot.style.opacity = '1';
  }};

  window.clearExternalTabDropGap = function() {{
    __kiroLastExtGapIdx = null;
    const slot = document.getElementById('kiroExtDropSlot');
    if (slot) slot.remove();
    const tabbar = document.getElementById('tabbar');
    if (tabbar) {{
      const addBtn = tabbar.querySelector('.new-tab-btn');
      if (addBtn) addBtn.style.transform = '';
      tabbar.querySelectorAll('.tab').forEach(el => {{
        if (!el.classList.contains('dragging')) el.style.transform = '';
      }});
    }}
  }};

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
    const canMergeOrPop = state.tabs.length > 1 || (state.otherWindows && state.otherWindows.length > 0);
    const outOfBar = (e.clientY > tbRect.bottom + 24 || e.clientY < tbRect.top - 16) && canMergeOrPop;
    dragDetachReady = outOfBar;
    document.getElementById('dragDetachPill').classList.toggle('show', outOfBar);

    if (outOfBar) {{
      __kiroWasOutOfBar = true;
      const meta = (state.tabs || []).find(x => x.id === dragTabId);
      const tw = dragEl ? Math.round(dragEl.offsetWidth) : 156;
      const th = dragEl ? Math.round(dragEl.offsetHeight) : 36;
      send('drag_tab_move', {{
        id: dragTabId,
        url: `${{Math.round(e.screenX)}},${{Math.round(e.screenY)}},${{tw}},${{th}}`,
        title: (meta && meta.title) ? meta.title : 'Tab'
      }});
      if (dragEl) {{
        dragEl.classList.add('drag-out-ghost');
        dragEl.style.transform = '';
      }}
    }} else {{
      if (__kiroWasOutOfBar) {{
        __kiroWasOutOfBar = false;
        send('drag_tab_end', {{ id: dragTabId }});
      }}
      if (dragEl) {{
        dragEl.classList.remove('drag-out-ghost');
        const _tabs = Array.from(document.querySelectorAll('.tabbar .tab'));
        const _first = _tabs[0];
        const _last = _tabs[_tabs.length - 1];
        let clampedDx = rawDx;
        if (_first && _last) {{
          const minDx = _first.offsetLeft - dragEl.offsetLeft;
          const maxDx = (_last.offsetLeft + _last.offsetWidth) - (dragEl.offsetLeft + dragEl.offsetWidth);
          clampedDx = Math.max(minDx, Math.min(maxDx, rawDx));
        }}
        dragEl.style.transform = `translateX(${{clampedDx}}px) scale(1.03)`;
      }}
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

  document.addEventListener('mouseup', (e) => {{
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
      el.classList.remove('drag-out-ghost');
      el.style.transform = '';
    }});
    if (__kiroWasOutOfBar) {{
      __kiroWasOutOfBar = false;
      send('drag_tab_end', {{ id: tid }});
    }}
    if (moved) {{
      setOverlay(false);
      if (detach) {{
        send('detach_tab', {{ id: tid, url: `${{Math.round(e.screenX)}},${{Math.round(e.screenY)}}` }});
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
    updateShieldGlow();
    const mzv = document.getElementById('menuZoomVal');
    if (mzv) mzv.textContent = (next.zoomPct || 100) + '%';
    const kiroLum = (hex) => {{
      const h = (hex || '').replace('#', '').trim();
      if (h.length !== 3 && h.length !== 6) return -1;
      const full = h.length === 3 ? h[0]+h[0]+h[1]+h[1]+h[2]+h[2] : h;
      const r = parseInt(full.slice(0,2), 16) / 255;
      const g = parseInt(full.slice(2,4), 16) / 255;
      const b = parseInt(full.slice(4,6), 16) / 255;
      if ([r, g, b].some(isNaN)) return -1;
      const f = c => c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
      return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
    }};
    const bgLayer = document.getElementById('chromeBgLayer');
    const shell = document.getElementById('chromeShell');
    const bgCol = (next.chromeBgColor || '').trim();
    const bgImg = (next.chromeBgImage || '').trim();
    if (bgLayer && shell) {{
      bgLayer.style.backgroundColor = bgCol || 'transparent';
      bgLayer.style.backgroundImage = bgImg ? `url("${{bgImg.replace(/"/g, '%22')}}")` : 'none';
      if (bgImg || bgCol) {{
        const customLum = kiroLum(bgCol);
        shell.style.background = customLum > 0.55
          ? 'linear-gradient(180deg, rgba(255,255,255,0.22) 0%, rgba(255,255,255,0.06) 55%, rgba(0,0,0,0.06) 100%)'
          : 'linear-gradient(180deg, rgba(255,255,255,0.12) 0%, rgba(255,255,255,0.02) 55%, rgba(0,0,0,0.24) 100%)';
      }} else {{
        shell.style.background = '';
      }}
    }}
    if (next.theme) {{
      let preset = next.theme.preset || '';
      const customLum = bgCol ? kiroLum(bgCol) : -1;
      const useLightChrome = customLum >= 0 ? (customLum > 0.55) : (preset === 'light');
      document.body.dataset.preset = useLightChrome ? 'light' : (preset === 'oled' ? 'oled' : (preset === 'dark' ? 'dark' : preset));
      let safeAccent = next.theme.accent_color;
      const accLum = kiroLum(safeAccent);
      if (!useLightChrome && accLum >= 0 && accLum < 0.20) safeAccent = '#E5E7EB';
      if (useLightChrome && accLum >= 0 && accLum > 0.72) safeAccent = '#111827';
      document.documentElement.style.setProperty('--accent', safeAccent);
      document.documentElement.style.setProperty('--bg', next.theme.bg_color);
      document.documentElement.style.setProperty('--surface', next.theme.surface_color);
      document.documentElement.style.setProperty('--text', useLightChrome ? '#111827' : (customLum >= 0 ? '#F9FAFB' : next.theme.text_color));
      document.documentElement.style.setProperty('--muted', useLightChrome ? '#4B5563' : (customLum >= 0 ? 'rgba(249,250,251,0.74)' : next.theme.muted_color));
    }}

    if (next.uiScale) {{
      document.documentElement.style.setProperty('--ui-scale', String(next.uiScale));
    }}
    renderToolbarRight();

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
      el.addEventListener('mouseenter', () => showTabPreview(el, t));
      el.addEventListener('mouseleave', hideTabPreview);
      el.addEventListener('mousedown', hideTabPreview);
      el.oncontextmenu = (e) => {{
        e.preventDefault();
        e.stopPropagation();
        hideTabPreview();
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
      if (t.sleeping) {{
        const sleepEl = document.createElement('span');
        sleepEl.className = 'tab-sleep-badge';
        sleepEl.textContent = '💤';
        el.appendChild(sleepEl);
      }}
      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = (t.private ? '👻 ' : '') + (t.title || 'New Tab');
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
      item.dataset.bmId = b.id;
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
          clearBmDropGap();
          // Hovering a folder while holding a bookmark auto-opens it after 380ms so you can place it at any position inside!
          if (!folderHoverOpenTimer && openFolderId !== b.id) {{
            folderHoverOpenTimer = setTimeout(() => {{
              folderHoverOpenTimer = null;
              if (draggedBmId) {{
                openFolderDropdown(b, item, true);
              }}
            }}, 380);
          }}
        }};
        item.ondragenter = (e) => {{
          if (!draggedBmId) return;
          e.preventDefault();
          item.classList.add('drop-target');
        }};
        item.ondragleave = () => {{
          item.classList.remove('drop-target');
          cancelFolderHoverOpen();
        }};
        item.ondrop = (e) => {{
          e.preventDefault();
          e.stopPropagation();
          cancelFolderHoverOpen();
          item.classList.remove('drop-target');
          bmBar.classList.remove('drop-target-bar');
          const id = draggedBmId || (e.dataTransfer ? e.dataTransfer.getData('text/kiro-bm-id') : '');
          draggedBmId = null;
          draggedBmFromFolder = null;
          clearBmDropGap();
          clearFolderDropGap();
          closeOverlays();
          if (id) {{
            send('move_bookmark_item', {{ core: id, url: b.id }});
          }}
        }};
      }} else {{
        item.draggable = true;
        item.title = b.title + ' (Drag onto a folder to move · Right-click to edit emoji & name)';
        item.ondragstart = (e) => {{
          const r = item.getBoundingClientRect();
          draggedBmId = b.id;
          draggedBmW = Math.max(44, Math.min(240, Math.round(r.width)));
          draggedBmH = Math.max(20, Math.min(34, Math.round(r.height)));
          draggedBmFromFolder = null;
          item.classList.add('bm-dragging');
          if (e.dataTransfer) {{
            e.dataTransfer.effectAllowed = 'move';
            e.dataTransfer.setData('text/kiro-bm-id', b.id);
            e.dataTransfer.setData('text/plain', b.id);
          }}
        }};
        item.ondragend = () => {{
          clearBmDropGap();
          clearFolderDropGap();
          cancelFolderHoverOpen();
          draggedBmId = null;
          draggedBmFromFolder = null;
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
    if (window.kiroSyncScrollbars) {{
      window.kiroSyncScrollbars();
      requestAnimationFrame(() => {{ if (window.kiroSyncScrollbars) window.kiroSyncScrollbars(); }});
    }}
  }};


  const DEFAULT_TOOLBAR_ORDER = ['profiles', 'split', 'notes', 'private', 'history', 'downloads'];
  const PROFILE_EMOJIS = [
    '😀','😎','🚀','⚡','🔥','💎','🌟','🎯','🎮','🎧',
    '🎵','🎨','🎬','📚','💻','🧠','🔬','🏆','☕','🍕',
    '🐶','🐱','🦊','🐼','🦁','🐸','🐧','🦋','🌸','🌿',
    '🌈','🌊','🏔️','🌙','☀️','💜','💙','💚','🧡','🩷',
    '🖤','🤍','✈️','🌍','🏡','🎓','🎵','🧩','🎲','⚽'
  ];

  const TOOL_DEFS = {{
    profiles:  {{ icon: '🗂️', label: 'Profiles', title: 'Profiles', fn: (el) => openWorkspaceMenu(el), isWs: true }},
    split:     {{ icon: '🪟', label: 'Split',    title: 'Split',    fn: (el) => openSplitMenu(el), id: 'splitBtn' }},
    zoom:      {{ icon: '🔍', label: 'Zoom',     title: 'Zoom',     fn: (el) => openZoomMenu(el), id: 'zoomBtn', isZoom: true }},
    notes:     {{ icon: '🗒️', label: 'Notes',    title: 'Notes',    fn: (el) => openNotesMenu(el), id: 'notesBtn' }},
    private:   {{ icon: '👻', label: 'Private',  title: 'Private',  fn: () => send('new_private_window') }},
    history:   {{ icon: '🕒', label: 'History',  title: 'History',  fn: () => send('open_history') }},
    downloads: {{ icon: '📥', label: 'Downloads',title: 'Downloads',fn: (el) => openDownloadsMenu(el), id: 'dlBtn' }}
  }};

  let tipTimer = null;
  function attachQuickTip(el, text) {{
    el.removeAttribute('title');
    el.dataset.tip = text;
    el.addEventListener('mouseenter', () => {{
      clearTimeout(tipTimer);
      tipTimer = setTimeout(() => {{
        const tip = document.getElementById('kiroTooltip');
        if (!tip || document.getElementById('floatingMenu').classList.contains('show')) return;
        const r = el.getBoundingClientRect();
        const tabPos = document.body.dataset.pos || (state && state.tabPosition) || 'top';
        tip.textContent = text;
        if (tabPos === 'bottom') {{
          if (notesPinned) {{
            // Mirror top mode: when Notes is open above the bottom navbar, show tooltip below the icon.
            tip.style.left = Math.round(r.left + r.width / 2) + 'px';
            tip.style.top = Math.min(window.innerHeight - 28, Math.round(r.bottom + 8)) + 'px';
            tip.style.transform = 'translate(-50%, 0)';
          }} else {{
            tip.style.left = Math.round(r.left + r.width / 2) + 'px';
            tip.style.top = Math.max(8, Math.round(r.top - 32)) + 'px';
            tip.style.transform = 'translate(-50%, 0)';
          }}
        }} else if (notesPinned) {{
          // When Notes & Tasks is open below the navbar, place the tooltip above the icon so it's never covered.
          tip.style.left = Math.round(r.left + r.width / 2) + 'px';
          tip.style.top = Math.max(4, Math.round(r.top - 28)) + 'px';
          tip.style.transform = 'translate(-50%, 0)';
        }} else {{
          tip.style.left = Math.round(r.left + r.width / 2) + 'px';
          tip.style.top = Math.round(r.bottom + 8) + 'px';
          tip.style.transform = 'translate(-50%, 0)';
        }}
        tip.classList.add('show');
      }}, 110);
    }});
    el.addEventListener('mouseleave', () => {{
      clearTimeout(tipTimer);
      const tip = document.getElementById('kiroTooltip');
      if (tip) tip.classList.remove('show');
    }});
    el.addEventListener('mousedown', () => {{
      clearTimeout(tipTimer);
      const tip = document.getElementById('kiroTooltip');
      if (tip) tip.classList.remove('show');
    }});
  }}

  let tabPrevTimer = null;
  let tabPrevHideTimer = null;
  let tabPrevRevealTimer = null;
  let tabPrevPollTimer = null;
  window.__kiroHoverTabId = null;
  window.kiroTabThumbs = window.kiroTabThumbs || {{}};
  window.updateTabThumb = function(tabId, dataUrl) {{
    if (!dataUrl) return;
    window.kiroTabThumbs[tabId] = dataUrl;
    if (window.__kiroHoverTabId !== tabId) return;
    const card = document.getElementById('tabPreviewCard');
    if (!card || !card.classList.contains('show')) return;
    const wbody = card.querySelector('.tp-win-body');
    if (!wbody) return;
    let img = wbody.querySelector('img');
    if (!img) {{
      wbody.textContent = '';
      img = document.createElement('img');
      img.alt = 'Tab preview';
      wbody.appendChild(img);
    }}
    img.src = dataUrl;
  }};
  function stopTabPreviewPolling() {{
    if (tabPrevPollTimer) {{
      clearInterval(tabPrevPollTimer);
      tabPrevPollTimer = null;
    }}
  }}
  function startTabPreviewPolling(tab) {{
    stopTabPreviewPolling();
    if (!tab || tab.sleeping) return;
    send('request_tab_preview', {{ id: tab.id }});
    tabPrevPollTimer = setInterval(() => {{
      const card = document.getElementById('tabPreviewCard');
      if (!card || !card.classList.contains('show') || window.__kiroHoverTabId !== tab.id) {{
        stopTabPreviewPolling();
        return;
      }}
      send('request_tab_preview', {{ id: tab.id }});
    }}, 650);
  }}
  function maybeReleaseOverlay() {{
    const menuOpen = document.getElementById('floatingMenu').classList.contains('show');
    const modalOpen = document.getElementById('modalCard').classList.contains('show');
    const toastOpen = document.getElementById('kiroToast').classList.contains('show');
    const mpEl = document.getElementById('mediaPrompt');
    const mpOpen = mpEl && mpEl.classList.contains('show');
    const ppEl = document.getElementById('popupPrompt');
    const ppOpen = ppEl && ppEl.classList.contains('show');
    const afEl = document.getElementById('autofillPrompt');
    const afOpen = afEl && afEl.classList.contains('show');
    const tpEl = document.getElementById('tabPreviewCard');
    const tpOpen = tpEl && tpEl.classList.contains('show');
    if (!menuOpen && !modalOpen && !toastOpen && !mpOpen && !ppOpen && !afOpen && !tpOpen) {{
      const isBottom = (document.body.dataset.pos || (state && state.tabPosition) || 'top') === 'bottom';
      if (isBottom) {{
        clearTimeout(window.__kiroOverlayRelTimer);
        window.__kiroOverlayRelTimer = setTimeout(() => {{
          requestAnimationFrame(() => {{
            const stillClosed = !document.getElementById('floatingMenu').classList.contains('show')
              && !document.getElementById('modalCard').classList.contains('show');
            if (stillClosed) send('set_chrome_overlay', {{ id: 0 }});
          }});
        }}, 60);
      }} else {{
        send('set_chrome_overlay', {{ id: 0 }});
      }}
    }}
  }}
  function showTabPreview(el, tab) {{
    clearTimeout(tabPrevTimer);
    clearTimeout(tabPrevHideTimer);
    clearTimeout(tabPrevRevealTimer);
    const cardNow = document.getElementById('tabPreviewCard');
    const alreadyOpen = !!(cardNow && cardNow.classList.contains('show'));
    const delay = alreadyOpen ? 24 : 150;
    tabPrevTimer = setTimeout(() => {{
      const card = document.getElementById('tabPreviewCard');
      if (!card || dragTabId !== null || document.getElementById('floatingMenu').classList.contains('show')) return;
      const isSwitching = card.classList.contains('show');
      const r = el.getBoundingClientRect();
      window.__kiroHoverTabId = tab.id;

      const inner = document.createElement('div');
      inner.className = 'tp-inner' + (isSwitching ? ' tp-switching' : '');
      const tt = document.createElement('div');
      tt.className = 'tp-title';
      tt.textContent = tab.title || 'New Tab';
      const uu = document.createElement('div');
      uu.className = 'tp-url';
      uu.textContent = tab.url === 'kiro://newtab' ? 'Start Page' : tab.url;
      inner.appendChild(tt);
      inner.appendChild(uu);
      const tags = [];
      if (tab.id === state.activeId) tags.push('Active');
      if (state.splitTabId === tab.id) tags.push('Split');
      if (tab.private) tags.push('Private');
      if (tab.sleeping) tags.push('Sleeping');
      if (tab.playing_audio) tags.push(tab.muted ? 'Muted' : 'Audio');
      if (tags.length > 0) {{
        const b = document.createElement('div');
        b.className = 'tp-badge';
        b.textContent = tags.join(' · ');
        inner.appendChild(b);
      }}
      const win = document.createElement('div');
      win.className = 'tp-win';
      const wbar = document.createElement('div');
      wbar.className = 'tp-win-bar';
      for (let i = 0; i < 3; i++) {{
        const d = document.createElement('span');
        d.className = 'tp-dot';
        wbar.appendChild(d);
      }}
      const wurl = document.createElement('span');
      let hostLbl = 'Start Page';
      try {{ hostLbl = tab.url === 'kiro://newtab' ? 'Start Page' : (new URL(tab.url).hostname || tab.url); }} catch (_) {{ hostLbl = tab.url || 'New Tab'; }}
      wurl.textContent = hostLbl;
      wurl.style.overflow = 'hidden';
      wurl.style.textOverflow = 'ellipsis';
      wurl.style.whiteSpace = 'nowrap';
      wurl.style.marginLeft = '4px';
      wbar.appendChild(wurl);
      win.appendChild(wbar);
      const wbody = document.createElement('div');
      wbody.className = 'tp-win-body';
      const thumbMap = window.kiroTabThumbs || {{}};
      if (thumbMap[tab.id]) {{
        const img = document.createElement('img');
        img.src = thumbMap[tab.id];
        img.alt = 'Tab preview';
        wbody.appendChild(img);
      }} else {{
        const wh = document.createElement('div');
        wh.className = 'tp-win-host';
        wh.textContent = hostLbl;
        const ws = document.createElement('div');
        ws.className = 'tp-win-sub';
        ws.textContent = tab.sleeping ? 'Sleeping tab — click to wake' : (tab.playing_audio ? (tab.muted ? 'Audio muted — loading live view…' : 'Playing audio — loading live view…') : 'Loading live preview…');
        wbody.appendChild(wh);
        wbody.appendChild(ws);
      }}
      win.appendChild(wbody);
      inner.appendChild(win);

      card.textContent = '';
      card.appendChild(inner);

      const cardW = 278;
      const cardH = Math.max(180, card.offsetHeight || 256);
      const tabPos = document.body.dataset.pos || (state && state.tabPosition) || 'top';
      let left = 10;
      let top = 10;
      if (tabPos === 'bottom') {{
        const tabCenter = r.left + r.width / 2;
        left = Math.max(10, Math.min(window.innerWidth - cardW - 10, Math.round(tabCenter - cardW / 2)));
        top = Math.max(10, Math.round(r.top - cardH - 12));
        card.style.setProperty('--tp-arrow-x', '-999px');
      }} else if (tabPos === 'left') {{
        left = Math.min(Math.max(10, window.innerWidth - cardW - 10), Math.round(r.right + 12));
        top = Math.max(10, Math.min(window.innerHeight - cardH - 10, Math.round(r.top + r.height / 2 - cardH / 2)));
        card.style.setProperty('--tp-arrow-x', '-999px');
      }} else if (tabPos === 'right') {{
        left = Math.max(10, Math.round(r.left - cardW - 12));
        top = Math.max(10, Math.min(window.innerHeight - cardH - 10, Math.round(r.top + r.height / 2 - cardH / 2)));
        card.style.setProperty('--tp-arrow-x', '-999px');
      }} else {{
        const tabCenter = r.left + r.width / 2;
        left = Math.max(10, Math.min(window.innerWidth - cardW - 10, Math.round(tabCenter - cardW / 2)));
        top = Math.round(r.bottom + 10);
        const arrowX = Math.max(18, Math.min(cardW - 18, Math.round(tabCenter - left)));
        card.style.setProperty('--tp-arrow-x', arrowX + 'px');
      }}

      if (tabPos === 'bottom') {{
        // Render the bottom-bar tab preview card inside the active tab webview so
        // chrome_webview never changes origin.y or flashes at the top of the window.
        send('haptic_hover');
        const subText = tab.sleeping ? 'Sleeping tab — click to wake' : (tab.playing_audio ? (tab.muted ? 'Audio muted — loading live view…' : 'Playing audio — loading live view…') : 'Loading live preview…');
        const payload = {{
          left: left,
          title: tab.title || 'New Tab',
          url: tab.url === 'kiro://newtab' ? 'Start Page' : tab.url,
          host: hostLbl,
          badge: tags.join(' · '),
          sub: subText,
          thumb: thumbMap[tab.id] || ''
        }};
        window.__kiroLastBottomPreview = {{ tabId: tab.id, payload: payload }};
        send('show_bottom_preview', {{ title: JSON.stringify(payload) }});
        startTabPreviewPolling(tab);
        return;
      }}
      if (isSwitching) {{
        send('haptic_hover');
        card.classList.remove('entering');
        card.classList.add('sliding');
        card.style.left = left + 'px';
        card.style.top = top + 'px';
        startTabPreviewPolling(tab);
      }} else {{
        send('haptic_hover');
        card.classList.remove('sliding');
        card.style.left = left + 'px';
        card.style.top = top + 'px';
        send('set_chrome_overlay', {{ id: 2 }});
        tabPrevRevealTimer = setTimeout(() => {{
          if (dragTabId === null && !document.getElementById('floatingMenu').classList.contains('show')) {{
            card.classList.remove('entering');
            card.classList.add('show', 'entering');
            startTabPreviewPolling(tab);
          }}
        }}, 28);
      }}
    }}, delay);
  }}
  function hideTabPreview() {{
    clearTimeout(tabPrevTimer);
    clearTimeout(tabPrevRevealTimer);
    clearTimeout(tabPrevHideTimer);
    stopTabPreviewPolling();
    tabPrevHideTimer = setTimeout(() => {{
      window.__kiroHoverTabId = null;
      const card = document.getElementById('tabPreviewCard');
      if (card) card.classList.remove('show', 'sliding', 'entering');
      if (window.__kiroLastBottomPreview) {{
        window.__kiroLastBottomPreview = null;
        send('hide_bottom_preview');
      }}
      maybeReleaseOverlay();
    }}, 180);
  }}
  document.addEventListener('mouseleave', () => {{
    if (dragTabId === null) {{
      hideTabPreview();
      maybeReleaseOverlay();
    }}
  }});
  window.addEventListener('blur', () => {{
    if (dragTabId === null) {{
      const card = document.getElementById('tabPreviewCard');
      if (card) card.classList.remove('show');
      maybeReleaseOverlay();
    }}
  }});

  let loadBarTimer = null;
  let loadBarResetTimer = null;
  window.kiroLoadStart = function() {{
    const bar = document.getElementById('loadBar');
    if (bar) {{
      clearTimeout(loadBarTimer);
      clearTimeout(loadBarResetTimer);
      bar.style.transition = 'none';
      bar.style.width = '12%';
      bar.classList.add('active');
      requestAnimationFrame(() => {{
        bar.style.transition = 'width 0.35s cubic-bezier(0.22,1,0.36,1), opacity 0.22s ease';
        bar.style.width = '72%';
      }});
      loadBarTimer = setTimeout(() => {{
        if (window.kiroLoadFinish) window.kiroLoadFinish();
      }}, 9000);
    }}
  }};
  window.kiroLoadFinish = function() {{
    const bar = document.getElementById('loadBar');
    clearTimeout(loadBarTimer);
    if (bar && bar.classList.contains('active')) {{
      bar.style.width = '100%';
      loadBarResetTimer = setTimeout(() => {{
        bar.classList.remove('active');
        setTimeout(() => {{ bar.style.width = '0%'; }}, 220);
      }}, 180);
    }}
  }};

  window.kiroPromptMedia = function(origin, kindsLabel) {{
    const box = document.getElementById('mediaPrompt');
    const title = document.getElementById('mpTitle');
    const sub = document.getElementById('mpSub');
    const allowBtn = document.getElementById('mpAllowBtn');
    const blockBtn = document.getElementById('mpBlockBtn');
    if (!box || !title || !sub || !allowBtn || !blockBtn) return;
    title.textContent = 'Access ' + (kindsLabel || 'Camera / Mic') + '?';
    sub.textContent = (origin || 'This site') + ' wants to use your ' + (kindsLabel || 'camera or microphone').toLowerCase() + '.';
    send('set_chrome_overlay', {{ id: 1 }});
    requestAnimationFrame(() => box.classList.add('show'));
    const done = (decision) => {{
      box.classList.remove('show');
      send('media_perm_reply', {{ url: origin, title: decision }});
      setTimeout(maybeReleaseOverlay, 160);
    }};
    allowBtn.onclick = () => done('allow');
    blockBtn.onclick = () => done('block');
  }};

  let activeNoteTabId = null;

  window.updateNotesData = function(list) {{
    if (Array.isArray(list)) state.notes = list;
  }};

  function getToolbarOrder() {{
    const raw = Array.isArray(state.toolbarOrder) && state.toolbarOrder.length > 0 ? state.toolbarOrder : DEFAULT_TOOLBAR_ORDER;
    const valid = raw.map(k => k === 'workspaces' ? 'profiles' : k).filter(k => !!TOOL_DEFS[k]);
    DEFAULT_TOOLBAR_ORDER.forEach(k => {{ if (!valid.includes(k)) valid.push(k); }});
    return valid;
  }}

  let prevActiveDlCount = 0;
  let dlDoneUntil = 0;
  let dlShakeUntil = 0;

  function renderToolbarRight() {{
    const host = document.getElementById('toolbarRight');
    if (!host) return;
    host.textContent = '';
    const order = getToolbarOrder();
    const hidden = new Set(Array.isArray(state.hiddenTools) ? state.hiddenTools : []);
    order.forEach(key => {{
      if (hidden.has(key)) return;
      const def = TOOL_DEFS[key];
      if (!def) return;
      const btn = document.createElement('button');
      if (def.isWs) {{
        btn.className = 'ws-btn';
        btn.id = 'workspaceBtn';
        let label = '🗂️';
        let tip = def.title;
        if (state.accounts && state.accounts.accounts) {{
          const activeAcc = state.accounts.accounts.find(a => a.id === state.accounts.active_id);
          if (activeAcc && activeAcc.id !== 'personal') {{
            label = activeAcc.icon + ' ' + activeAcc.name;
            tip = 'Workspace: ' + activeAcc.name;
          }}
        }}
        btn.textContent = label;
        btn.title = tip;
      }} else if (def.isZoom) {{
        const zp = state.zoomPct || 100;
        btn.className = 'nav-btn zoom-pill' + (zp !== 100 ? ' on' : '');
        btn.id = 'zoomBtn';
        btn.textContent = zp === 100 ? '🔍' : ('🔍 ' + zp + '%');
        btn.title = def.title;
      }} else {{
        btn.className = 'nav-btn' + (key === 'split' && state.splitTabId ? ' on' : '');
        if (def.id) btn.id = def.id;
        btn.textContent = def.icon;
        btn.title = (key === 'split' && state.splitTabId) ? 'Manage Split Screen' : def.title;
        if (key === 'downloads') {{
          const activeDls = (state.downloads || []).filter(d => (d.status || '').toLowerCase() === 'downloading').length;
          const nowMs = Date.now();
          if (activeDls > prevActiveDlCount) {{
            dlShakeUntil = nowMs + 500;
          }} else if (prevActiveDlCount > 0 && activeDls === 0) {{
            dlDoneUntil = nowMs + 950;
          }}
          prevActiveDlCount = activeDls;
          if (activeDls > 0) {{
            btn.classList.add('dl-active');
            btn.title = 'Downloads — ' + activeDls + ' active';
            const badge = document.createElement('span');
            badge.className = 'dl-count-badge';
            badge.textContent = String(activeDls);
            btn.appendChild(badge);
          }}
          if (nowMs < dlShakeUntil) btn.classList.add('dl-shake');
          if (nowMs < dlDoneUntil) btn.classList.add('dl-done');
        }}
      }}
      btn.onclick = (e) => {{
        e.stopPropagation();
        def.fn(btn);
      }};
      btn.oncontextmenu = (e) => {{
        e.preventDefault();
        e.stopPropagation();
        openToolbarContextMenu(e.clientX, e.clientY);
      }};
      btn.dataset.toolKey = key;
      attachQuickTip(btn, def.label);
      if (activeAnchorKey && (btn.id === activeAnchorKey || key === activeAnchorKey)) btn.classList.add('tool-open');
      if (btn.id === 'notesBtn' && notesPinned) btn.classList.add('notes-pinned-glow');
      host.appendChild(btn);
    }});
  }}

  function openToolbarContextMenu(x, y) {{
    showMenuAt(x, y, (menu) => {{
      addMenuItem(menu, '🛠️ Customize Toolbar…', () => {{
        closeOverlays();
        send('open_customize');
      }});
    }});
  }}

  document.querySelectorAll('.navbar > .nav-btn, .menu-btn').forEach(b => {{
    if (b.title) attachQuickTip(b, b.title);
  }});
  const navbarEl = document.querySelector('.navbar');
  if (navbarEl) {{
    navbarEl.addEventListener('contextmenu', (e) => {{
      if (e.target.tagName === 'INPUT') return;
      e.preventDefault();
      openToolbarContextMenu(e.clientX, e.clientY);
    }});
  }}

  function openMainMenu(anchorEl) {{
    if (shouldToggleCloseMenu(anchorEl)) return;
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(rect.right - 255, rect.bottom + 10, (menu) => {{
      const addRow = (label, shortcut, fn) => {{
        const row = document.createElement('div');
        row.className = 'menu-item';
        const l = document.createElement('span');
        l.textContent = label;
        row.appendChild(l);
        if (shortcut) {{
          const s = document.createElement('span');
          s.className = 'menu-shortcut';
          s.textContent = shortcut;
          row.appendChild(s);
        }}
        row.onclick = (e) => {{ e.stopPropagation(); fn(); }};
        menu.appendChild(row);
      }};
      addRow('New Tab', '⌘T', () => {{ closeOverlays(); send('new_tab'); }});
      addRow('New Window', '⌘N', () => {{ closeOverlays(); send('new_window'); }});
      addRow('New Private Window', '⇧⌘P', () => {{ closeOverlays(); send('new_private_window'); }});
      addMenuSep(menu);
      addRow('↻ Reload Page', '⌘R', () => {{ closeOverlays(); send('reload'); }});
      addRow('🖨️ Print…', '⌘P', () => {{ closeOverlays(); send('print_page'); }});
      addMenuSep(menu);
      const hiddenTools = new Set((Array.isArray(state.hiddenTools) ? state.hiddenTools : []).filter(k => k !== 'zoom' && k !== 'private'));
      if (hiddenTools.size > 0) {{
        const hLbl = document.createElement('div');
        hLbl.className = 'menu-empty';
        hLbl.style.fontWeight = '600';
        hLbl.style.color = 'var(--accent)';
        hLbl.textContent = 'More Tools (Hidden from Toolbar)';
        menu.appendChild(hLbl);
        getToolbarOrder().forEach(k => {{
          if (!hiddenTools.has(k)) return;
          const def = TOOL_DEFS[k];
          if (!def) return;
          addRow(def.icon + ' ' + def.label, '', () => def.fn(anchorEl));
        }});
        addMenuSep(menu);
      }}
      addRow('🔑 Autofill Password', '', () => {{ closeOverlays(); send('autofill_password'); }});
      addMenuSep(menu);
      const zBar = document.createElement('div');
      zBar.className = 'pop-row';
      zBar.style.justifyContent = 'space-between';
      zBar.style.padding = '3px 6px';
      zBar.onclick = (e) => e.stopPropagation();
      const zLbl = document.createElement('span');
      zLbl.style.fontSize = '12.5px';
      zLbl.textContent = 'Zoom';
      const zOut = document.createElement('button');
      zOut.className = 'mbtn'; zOut.style.padding = '3px 9px'; zOut.textContent = '−';
      zOut.onclick = () => send('zoom_out');
      const zVal = document.createElement('button');
      zVal.id = 'menuZoomVal';
      zVal.className = 'mbtn'; zVal.style.padding = '3px 9px'; zVal.textContent = (state.zoomPct || 100) + '%';
      zVal.onclick = () => send('zoom_reset');
      const zIn = document.createElement('button');
      zIn.className = 'mbtn'; zIn.style.padding = '3px 9px'; zIn.textContent = '+';
      zIn.onclick = () => send('zoom_in');
      zBar.appendChild(zLbl);
      const zRight = document.createElement('div');
      zRight.style.display = 'flex'; zRight.style.gap = '4px';
      zRight.appendChild(zOut); zRight.appendChild(zVal); zRight.appendChild(zIn);
      zBar.appendChild(zRight);
      menu.appendChild(zBar);
      addMenuSep(menu);
      if (state.updateInfo && state.updateInfo.available) {{
        const upd = document.createElement('button');
        upd.type = 'button';
        upd.className = 'menu-update-pill';
        upd.textContent = '↑ Update Available';
        const curV = state.updateInfo.current_version || '1.2';
        const latV = state.updateInfo.latest_version || '';
        attachQuickTip(upd, "You're on " + curV + ' · New update ' + latV + ' available');
        upd.onclick = (e) => {{ e.stopPropagation(); closeOverlays(); send('open_update'); }};
        menu.appendChild(upd);
      }}
      addRow('⚙️ Settings', '⌘,', () => {{ closeOverlays(); send('open_settings'); }});
      addRow('🛠️ Customize Toolbar…', '', () => {{ closeOverlays(); send('open_customize'); }});
    }}, anchorEl);
  }}

  function openCustomizeToolbarModal() {{
    closeMenuOnly();
    const order = getToolbarOrder().slice();
    const hidden = new Set(Array.isArray(state.hiddenTools) ? state.hiddenTools : []);
    const anchor = document.getElementById('mainMenuBtn');
    const rect = anchor ? anchor.getBoundingClientRect() : {{ right: window.innerWidth - 16, bottom: 80 }};
    showMenuAt(rect.right - 310, rect.bottom + 10, (menu) => {{
      menu.style.minWidth = '300px';
      const hdr = document.createElement('div');
      hdr.className = 'menu-empty';
      hdr.style.fontWeight = '600';
      hdr.style.color = 'var(--accent)';
      hdr.textContent = '🛠️ Customize Toolbar (≡ Menu stays locked)';
      menu.appendChild(hdr);

      const listEl = document.createElement('div');
      const save = () => {{
        state.toolbarOrder = order.slice();
        state.hiddenTools = Array.from(hidden);
        renderToolbarRight();
        send('save_toolbar_prefs', {{ title: JSON.stringify(order), url: JSON.stringify(Array.from(hidden)) }});
      }};
      const drawList = () => {{
        listEl.textContent = '';
        order.forEach((key, idx) => {{
          const def = TOOL_DEFS[key];
          if (!def) return;
          const row = document.createElement('div');
          row.className = 'cust-row';
          const left = document.createElement('label');
          left.className = 'cust-left';
          const cb = document.createElement('input');
          cb.type = 'checkbox';
          cb.checked = !hidden.has(key);
          cb.onchange = () => {{
            if (cb.checked) hidden.delete(key); else hidden.add(key);
            save();
          }};
          const txt = document.createElement('span');
          txt.textContent = def.icon + ' ' + def.label;
          left.appendChild(cb);
          left.appendChild(txt);
          row.appendChild(left);

          const btns = document.createElement('div');
          btns.className = 'cust-btns';
          const up = document.createElement('button');
          up.className = 'cust-arrow'; up.textContent = '◀'; up.title = 'Move Left';
          up.disabled = idx === 0;
          up.onclick = (e) => {{
            e.stopPropagation();
            if (idx === 0) return;
            const tmp = order[idx - 1]; order[idx - 1] = order[idx]; order[idx] = tmp;
            save(); drawList();
          }};
          const dn = document.createElement('button');
          dn.className = 'cust-arrow'; dn.textContent = '▶'; dn.title = 'Move Right';
          dn.disabled = idx === order.length - 1;
          dn.onclick = (e) => {{
            e.stopPropagation();
            if (idx >= order.length - 1) return;
            const tmp = order[idx + 1]; order[idx + 1] = order[idx]; order[idx] = tmp;
            save(); drawList();
          }};
          btns.appendChild(up); btns.appendChild(dn);
          row.appendChild(btns);
          listEl.appendChild(row);
        }});
      }};
      drawList();
      menu.appendChild(listEl);

      addMenuSep(menu);
      const foot = document.createElement('div');
      foot.className = 'pop-row';
      foot.style.justifyContent = 'space-between';
      const rst = document.createElement('button');
      rst.className = 'mbtn'; rst.textContent = 'Reset Defaults';
      rst.onclick = (e) => {{
        e.stopPropagation();
        order.length = 0;
        DEFAULT_TOOLBAR_ORDER.forEach(k => order.push(k));
        hidden.clear();
        save(); drawList();
      }};
      const done = document.createElement('button');
      done.className = 'mbtn primary'; done.textContent = 'Done';
      done.onclick = (e) => {{ e.stopPropagation(); closeOverlays(); }};
      foot.appendChild(rst); foot.appendChild(done);
      menu.appendChild(foot);
    }}, anchor);
  }}

  function ensureNotes() {{
    if (!Array.isArray(state.notes) || state.notes.length === 0) {{
      state.notes = [{{ id: 'pad-' + Date.now(), title: 'Quick List', mode: 'both', tasks: [], note: '' }}];
    }}
    if (!activeNoteTabId || !state.notes.some(n => n.id === activeNoteTabId)) {{
      activeNoteTabId = state.notes[0].id;
    }}
    return state.notes;
  }}

  function persistNotes() {{
    send('save_notes', {{ title: JSON.stringify(state.notes || []) }});
  }}

  function syncChromeHeightVar() {{
    const bar = document.getElementById('chromeShell') || document.querySelector('.chrome') || document.querySelector('.tab-bar') || document.getElementById('chrome');
    const h = bar ? Math.max(40, Math.round(bar.getBoundingClientRect().bottom)) : 88;
    document.documentElement.style.setProperty('--chrome-h', h + 'px');
    return h;
  }}
  window.addEventListener('resize', syncChromeHeightVar);

  window.__kiroSetNotesOpen = function(open) {{
    notesPinned = !!open;
    const btn = document.getElementById('notesBtn');
    if (btn) btn.classList.toggle('notes-pinned-glow', notesPinned);
  }};

  function syncNotesAnchor() {{
    if (!notesPinned) return;
    const btn = document.getElementById('notesBtn');
    if (!btn) return;
    const r = btn.getBoundingClientRect();
    const tabPos = document.body.dataset.pos || (state && state.tabPosition) || 'top';
    const ax = Math.round(r.left + r.width / 2);
    const ay = Math.round(tabPos === 'bottom' ? r.top : r.bottom);
    if (ax > 0 && ay > 0) send('update_notes_anchor', {{ title: ax + ',' + ay }});
  }}

  function openNotesMenu(anchorEl) {{
    syncChromeHeightVar();
    closeOverlays(false);
    notesPinned = !notesPinned;
    const btn = anchorEl || document.getElementById('notesBtn');
    let ax = 0;
    let ay = 0;
    if (btn) {{
      const r = btn.getBoundingClientRect();
      const tabPos = document.body.dataset.pos || (state && state.tabPosition) || 'top';
      ax = Math.round(r.left + r.width / 2);
      ay = Math.round(tabPos === 'bottom' ? r.top : r.bottom);
      btn.classList.toggle('notes-pinned-glow', notesPinned);
    }}
    send('set_notes_pinned', {{ id: notesPinned ? 1 : 0, title: ax + ',' + ay }});
    return;
    const el = anchorEl || document.getElementById('mainMenuBtn');
    const rect = el.getBoundingClientRect();
    showMenuAt(rect.left, rect.bottom + 10, (menu) => {{
      const outerMenu = document.getElementById('floatingMenu');
      if (outerMenu) {{
        outerMenu.classList.add('notes-pop');
        outerMenu.classList.add('docked');
      }}
      menu.style.boxSizing = 'border-box';
      menu.style.width = '100%';
      menu.style.minWidth = '0';
      menu.onclick = (e) => e.stopPropagation();

      const render = () => {{
        const tabs = ensureNotes();
        const cur = tabs.find(t => t.id === activeNoteTabId) || tabs[0];
        activeNoteTabId = cur.id;
        menu.textContent = '';

        // Tab bar (just like browser tabs: [Tab1] [Tab2] ... [+] [📌])
        const tabsSection = document.createElement('div');
        tabsSection.className = 'nt-tabs-section';
        const tabsWrap = document.createElement('div');
        tabsWrap.className = 'nt-tabs-wrap';
        const tabBar = document.createElement('div');
        tabBar.className = 'nt-tabs';
        tabs.forEach((t, tabIdx) => {{
          const pill = document.createElement('div');
          pill.className = 'nt-tab' + (t.id === cur.id ? ' active' : '');
          pill.title = 'Click to switch · Right-click to rename or delete';
          pill.oncontextmenu = (e) => {{
            e.preventDefault();
            e.stopPropagation();
            const existing = document.getElementById('ntTabCtx');
            if (existing) existing.remove();
            const ctx = document.createElement('div');
            ctx.id = 'ntTabCtx';
            ctx.style.cssText = 'position:fixed;z-index:99;min-width:140px;padding:6px;border-radius:10px;background:rgba(28,32,46,0.98);border:1px solid rgba(255,255,255,0.26);box-shadow:0 12px 28px rgba(0,0,0,0.58);left:' + e.clientX + 'px;top:' + e.clientY + 'px;';
            const mk = (lbl, fn, danger) => {{
              const it = document.createElement('div');
              it.className = 'menu-item' + (danger ? ' danger' : '');
              it.textContent = lbl;
              it.onclick = (ev) => {{ ev.stopPropagation(); ctx.remove(); fn(); }};
              ctx.appendChild(it);
            }};
            mk('Rename…', () => {{
              const nn = prompt('Rename tab:', t.title || 'List');
              if (nn && nn.trim()) {{ t.title = nn.trim(); t.customName = true; persistNotes(); render(); }}
            }});
            mk('Duplicate', () => {{
              const copy = JSON.parse(JSON.stringify(t));
              copy.id = 'pad-' + Date.now();
              copy.title = (t.title || 'List') + ' Copy';
              state.notes.push(copy);
              activeNoteTabId = copy.id;
              persistNotes(); render();
            }});
            if (tabs.length > 1) {{
              mk('Delete Tab', () => {{
                state.notes = tabs.filter(item => item.id !== t.id);
                if (activeNoteTabId === t.id) activeNoteTabId = state.notes[0].id;
                persistNotes(); render();
              }}, true);
            }}
            document.body.appendChild(ctx);
            const closeCtx = () => {{ ctx.remove(); document.removeEventListener('mousedown', closeCtx); }};
            setTimeout(() => document.addEventListener('mousedown', closeCtx), 10);
          }};
          const nameSpan = document.createElement('span');
          nameSpan.textContent = t.title || 'List';
          nameSpan.title = 'Double-click to rename';
          nameSpan.ondblclick = (e) => {{
            e.stopPropagation();
            const nextName = prompt('Rename tab:', t.title || 'List');
            if (nextName && nextName.trim()) {{
              t.title = nextName.trim();
              persistNotes();
              render();
            }}
          }};
          pill.appendChild(nameSpan);
          if (tabs.length > 1) {{
            const x = document.createElement('span');
            x.className = 'nt-tab-x';
            x.textContent = '×';
            x.title = 'Delete tab';
            x.onclick = (e) => {{
              e.stopPropagation();
              state.notes = tabs.filter(item => item.id !== t.id);
              if (activeNoteTabId === t.id) activeNoteTabId = state.notes[0].id;
              persistNotes();
              render();
            }};
            pill.appendChild(x);
          }}
          pill.onclick = () => {{ activeNoteTabId = t.id; render(); }};
          tabBar.appendChild(pill);
        }});
        const addBtn = document.createElement('button');
        addBtn.className = 'nt-add-tab';
        addBtn.textContent = '+';
        addBtn.title = 'New Notes / Tasks tab';
        addBtn.onclick = () => {{
          const id = 'pad-' + Date.now();
          state.notes.push({{ id, title: 'List ' + (state.notes.length + 1), mode: 'both', tasks: [], note: '' }});
          activeNoteTabId = id;
          persistNotes();
          render();
        }};
        const pinBtn = document.createElement('button');
        pinBtn.type = 'button';
        pinBtn.className = 'nt-pin-btn' + (notesPinned ? ' pinned' : '');
        pinBtn.textContent = '📌';
        pinBtn.title = notesPinned ? 'Unpin Notes (click outside to close)' : 'Pin Notes open';
        pinBtn.onclick = (e) => {{
          e.stopPropagation();
          notesPinned = !notesPinned;
          send('set_notes_pinned', {{ id: notesPinned ? 1 : 0 }});
          pinBtn.classList.toggle('pinned', notesPinned);
          pinBtn.title = notesPinned ? 'Unpin Notes (click outside to close)' : 'Pin Notes open';
          const fm = document.getElementById('floatingMenu');
          if (fm) fm.classList.toggle('docked', notesPinned);
          const backdrop = document.getElementById('overlayBackdrop');
          if (backdrop) backdrop.classList.toggle('show', !notesPinned);
        }};
        tabsWrap.appendChild(tabBar);
        tabsWrap.appendChild(addBtn);
        tabsWrap.appendChild(pinBtn);
        tabsSection.appendChild(tabsWrap);

        // Permanent mini horizontal scrollbar (shows when lists overflow, hides when they fit)
        const hTrack = document.createElement('div');
        hTrack.className = 'nt-hscroll';
        const hThumb = document.createElement('div');
        hThumb.className = 'nt-hscroll-thumb';
        hTrack.appendChild(hThumb);
        tabsSection.appendChild(hTrack);
        menu.appendChild(tabsSection);

        const syncNotesHScroll = () => {{
          const sw = tabBar.scrollWidth;
          const cw = tabBar.clientWidth;
          if (sw > cw + 2) {{
            hTrack.classList.add('visible');
            const tw = Math.max(28, Math.round((cw / sw) * cw));
            const maxScroll = Math.max(1, sw - cw);
            const maxLeft = Math.max(0, cw - tw);
            const left = Math.round((tabBar.scrollLeft / maxScroll) * maxLeft);
            hThumb.style.width = tw + 'px';
            hThumb.style.left = left + 'px';
          }} else {{
            hTrack.classList.remove('visible');
          }}
        }};
        tabBar.addEventListener('scroll', syncNotesHScroll, {{ passive: true }});
        tabBar.addEventListener('wheel', (e) => {{
          if (tabBar.scrollWidth > tabBar.clientWidth + 2 && Math.abs(e.deltaY) > Math.abs(e.deltaX)) {{
            e.preventDefault();
            tabBar.scrollLeft += e.deltaY;
          }}
        }}, {{ passive: false }});
        let dragThumb = false;
        let dragStartX = 0;
        let dragStartScroll = 0;
        hThumb.addEventListener('mousedown', (e) => {{
          e.preventDefault();
          e.stopPropagation();
          dragThumb = true;
          dragStartX = e.clientX;
          dragStartScroll = tabBar.scrollLeft;
          const onMove = (ev) => {{
            if (!dragThumb) return;
            const sw = tabBar.scrollWidth;
            const cw = tabBar.clientWidth;
            const tw = hThumb.getBoundingClientRect().width || 28;
            const maxLeft = Math.max(1, cw - tw);
            const maxScroll = Math.max(1, sw - cw);
            tabBar.scrollLeft = dragStartScroll + ((ev.clientX - dragStartX) / maxLeft) * maxScroll;
          }};
          const onUp = () => {{
            dragThumb = false;
            document.removeEventListener('mousemove', onMove);
            document.removeEventListener('mouseup', onUp);
          }};
          document.addEventListener('mousemove', onMove);
          document.addEventListener('mouseup', onUp);
        }});
        hTrack.addEventListener('mousedown', (e) => {{
          if (e.target === hThumb) return;
          e.preventDefault();
          e.stopPropagation();
          const tr = hTrack.getBoundingClientRect();
          const ratio = Math.max(0, Math.min(1, (e.clientX - tr.left) / Math.max(1, tr.width)));
          tabBar.scrollLeft = ratio * Math.max(0, tabBar.scrollWidth - tabBar.clientWidth);
        }});
        requestAnimationFrame(() => {{
          const activePill = tabBar.querySelector('.nt-tab.active');
          if (activePill && activePill.scrollIntoView) {{
            activePill.scrollIntoView({{ block: 'nearest', inline: 'nearest' }});
          }}
          syncNotesHScroll();
        }});

        // Mode switcher: Both / Tasks / Notes
        const modes = document.createElement('div');
        modes.className = 'nt-modes';
        [['both', 'Both'], ['tasks', 'Tasks Only'], ['notes', 'Notes Only']].forEach(([val, lbl]) => {{
          const b = document.createElement('button');
          b.className = 'nt-mode-btn' + ((cur.mode || 'both') === val ? ' active' : '');
          b.textContent = lbl;
          b.onclick = () => {{ cur.mode = val; persistNotes(); render(); }};
          modes.appendChild(b);
        }});
        menu.appendChild(modes);

        const mode = cur.mode || 'both';
        if (mode === 'both' || mode === 'tasks') {{
          const tasksWrap = document.createElement('div');
          tasksWrap.className = 'nt-tasks';
          if (!Array.isArray(cur.tasks)) cur.tasks = [];
          cur.tasks.forEach((tk, idx) => {{
            const row = document.createElement('div');
            row.className = 'nt-task-row' + (tk.done ? ' done' : '');
            const chk = document.createElement('button');
            chk.className = 'nt-check' + (tk.done ? ' done' : '');
            chk.textContent = tk.done ? '✓' : '';
            chk.title = tk.done ? 'Mark incomplete' : 'Mark done';
            chk.onclick = () => {{ tk.done = !tk.done; persistNotes(); render(); }};

            const inp = document.createElement('input');
            inp.className = 'nt-task-inp' + (tk.done ? ' done' : '');
            inp.value = tk.text || '';
            inp.onchange = () => {{ tk.text = inp.value; persistNotes(); }};

            const up = document.createElement('button');
            up.className = 'nt-task-act'; up.textContent = '▲'; up.title = 'Move Up';
            up.onclick = () => {{
              if (idx === 0) return;
              const tmp = cur.tasks[idx - 1]; cur.tasks[idx - 1] = cur.tasks[idx]; cur.tasks[idx] = tmp;
              persistNotes(); render();
            }};
            const dn = document.createElement('button');
            dn.className = 'nt-task-act'; dn.textContent = '▼'; dn.title = 'Move Down';
            dn.onclick = () => {{
              if (idx >= cur.tasks.length - 1) return;
              const tmp = cur.tasks[idx + 1]; cur.tasks[idx + 1] = cur.tasks[idx]; cur.tasks[idx] = tmp;
              persistNotes(); render();
            }};
            const del = document.createElement('button');
            del.className = 'nt-task-act del'; del.textContent = '×'; del.title = 'Delete task';
            del.onclick = () => {{
              cur.tasks.splice(idx, 1);
              persistNotes(); render();
            }};

            row.appendChild(chk); row.appendChild(inp); row.appendChild(up); row.appendChild(dn); row.appendChild(del);
            tasksWrap.appendChild(row);
          }});
          menu.appendChild(tasksWrap);

          const addRow = document.createElement('div');
          addRow.className = 'pop-row';
          const newInp = document.createElement('input');
          newInp.className = 'pop-inp';
          newInp.placeholder = '+ Add a task (press Enter)...';
          const addTaskBtn = document.createElement('button');
          addTaskBtn.className = 'pop-btn';
          addTaskBtn.textContent = 'Add';
          const doAdd = () => {{
            const txt = newInp.value.trim();
            if (!txt) return;
            cur.tasks.push({{ id: 't-' + Date.now(), text: txt, done: false }});
            if (!cur.customName && /^Quick List$|^List \d+$/.test(cur.title || '')) {{ cur.title = txt.slice(0, 18); }}
            persistNotes();
            render();
          }};
          addTaskBtn.onclick = doAdd;
          newInp.addEventListener('keydown', (e) => {{ if (e.key === 'Enter') doAdd(); }});
          addRow.appendChild(newInp); addRow.appendChild(addTaskBtn);
          menu.appendChild(addRow);
        }}

        if (mode === 'both') {{
          const div = document.createElement('div');
          div.className = 'nt-divider';
          menu.appendChild(div);
        }}

        if (mode === 'both' || mode === 'notes') {{
          const ta = document.createElement('textarea');
          ta.className = 'nt-textarea';
          ta.placeholder = 'Write quick notes here...';
          ta.value = cur.note || '';
          let saveTimer = null;
          ta.addEventListener('input', () => {{
            cur.note = ta.value;
            if (ta.selectionStart >= ta.value.length - 1) {{
              ta.scrollTop = ta.scrollHeight;
            }}
            clearTimeout(saveTimer);
            saveTimer = setTimeout(persistNotes, 120);
          }});
          ta.addEventListener('blur', () => {{
            cur.note = ta.value;
            persistNotes();
          }});
          menu.appendChild(ta);
        }}
      }};

      render();
    }}, el);
  }}

  // Horizontal mouse-wheel scrolling for Tab Bar and Bookmarks Bar
  ['tabbar', 'bookmarks'].forEach(id => {{
    const el = document.getElementById(id);
    if (!el) return;
    el.addEventListener('wheel', (e) => {{
      if (Math.abs(e.deltaY) > Math.abs(e.deltaX) && el.scrollWidth > el.clientWidth) {{
        e.preventDefault();
        el.scrollLeft += e.deltaY;
      }}
    }}, {{ passive: false }});
  }});

  function updateShieldGlow() {{
    const btn = document.getElementById('shieldBtn');
    if (!btn) return;
    const list = (state.tabTrackers || []);
    btn.classList.remove('shield-good', 'shield-warn', 'shield-risk');
    if (list.length === 0) {{
      btn.classList.add('shield-good');
      btn.title = 'Privacy Shield — Protected (0 trackers)';
    }} else if (list.length <= 3) {{
      btn.classList.add('shield-warn');
      btn.title = 'Privacy Shield — ' + list.length + ' tracker' + (list.length === 1 ? '' : 's') + ' blocked';
    }} else {{
      btn.classList.add('shield-risk');
      btn.title = 'Privacy Shield — High tracking (' + list.length + ' blocked — click to review)';
    }}
  }}
  window.updateShieldState = function(trackers, netInfo) {{
    if (Array.isArray(trackers)) state.tabTrackers = trackers;
    if (netInfo && typeof netInfo === 'object') state.netInfo = netInfo;
    updateShieldGlow();
    const dlLbl = document.getElementById('dlVpnLbl');
    const dlAct = document.getElementById('dlVpnAct');
    if (dlLbl && dlAct) {{
      const ni = state.netInfo || {{}};
      const sv = (state.vpnApp || '').trim();
      dlLbl.textContent = ni.vpn ? '🛡️ VPN Tunnel Active' : '⚠️ No VPN Active';
      dlAct.className = ni.vpn ? 'net-badge-on' : 'net-badge-off';
      dlAct.textContent = sv ? ('Open ' + sv + ' ↗') : (ni.vpn ? 'Protected' : 'Set VPN ▾');
    }}
  }};

  function openShieldMenu(anchorEl) {{
    const existing = document.getElementById('floatingMenu');
    if (existing && existing.classList.contains('show') && (activeMenuAnchorId === 'shieldBtn' || existing.dataset.owner === 'shield')) {{
      closeMenuOnly();
      maybeReleaseOverlay();
      return;
    }}
    const rect = anchorEl.getBoundingClientRect();
    showMenuAt(Math.max(12, rect.left - 8), rect.bottom + 10, (menu) => {{
      if (existing) existing.dataset.owner = 'shield';
      const list = state.tabTrackers || [];
      const hdr = document.createElement('div');
      hdr.className = 'menu-empty';
      hdr.style.fontWeight = '700';
      hdr.style.fontSize = '12.5px';
      if (list.length === 0) {{
        hdr.style.color = '#2ed573';
        hdr.textContent = '🛡️ Protected — No Trackers Detected';
      }} else if (list.length <= 3) {{
        hdr.style.color = '#ffc107';
        hdr.textContent = '🛡️ ' + list.length + ' Tracker' + (list.length === 1 ? '' : 's') + ' Blocked';
      }} else {{
        hdr.style.color = '#ff6b6b';
        hdr.textContent = '🛡️ High Risk — ' + list.length + ' Trackers Blocked';
      }}
      menu.appendChild(hdr);

      if (list.length === 0) {{
        const sub = document.createElement('div');
        sub.className = 'menu-empty';
        sub.textContent = 'Active profile isolation and ad-sync blocking are guarding this tab.';
        menu.appendChild(sub);
      }} else {{
        list.slice(0, 12).forEach(dom => {{
          const r = document.createElement('div');
          r.className = 'tracker-row';
          const sp = document.createElement('span');
          sp.textContent = dom;
          sp.style.overflow = 'hidden';
          sp.style.textOverflow = 'ellipsis';
          const b = document.createElement('button');
          b.className = 'tracker-del';
          b.textContent = 'Clean';
          b.onclick = (e) => {{
            e.stopPropagation();
            send('clear_tracker_domain', {{ url: dom }});
            state.tabTrackers = (state.tabTrackers || []).filter(x => x !== dom);
            updateShieldGlow();
            closeOverlays();
          }};
          r.appendChild(sp);
          r.appendChild(b);
          menu.appendChild(r);
        }});
        addMenuSep(menu);
        addMenuItem(menu, '🧹 Clean & Clear All Trackers', () => {{
          send('clear_tab_trackers');
          state.tabTrackers = [];
          updateShieldGlow();
          closeOverlays();
        }});
      }}
    }}, anchorEl);
  }}

  window.kiroPromptPopup = function(url) {{
    const box = document.getElementById('popupPrompt');
    const title = document.getElementById('ppTitle');
    const sub = document.getElementById('ppSub');
    const allowBtn = document.getElementById('ppAllowBtn');
    const dismissBtn = document.getElementById('ppDismissBtn');
    if (!box || !title || !sub || !allowBtn || !dismissBtn) return;
    let host = url;
    try {{ host = new URL(url).hostname || url; }} catch (_) {{}}
    title.textContent = 'Open New Tab?';
    sub.textContent = host + ' wants to open a new tab.';
    send('set_chrome_overlay', {{ id: 1 }});
    requestAnimationFrame(() => box.classList.add('show'));
    const done = (allow) => {{
      box.classList.remove('show');
      if (allow) send('allow_popup', {{ url: url }});
      setTimeout(maybeReleaseOverlay, 160);
    }};
    allowBtn.onclick = () => done(true);
    dismissBtn.onclick = () => done(false);
  }};

  window.kiroPromptAutofill = function(domain, managerLabel) {{
    const box = document.getElementById('autofillPrompt');
    const title = document.getElementById('afTitle');
    const sub = document.getElementById('afSub');
    const fillBtn = document.getElementById('afFillBtn');
    const dismissBtn = document.getElementById('afDismissBtn');
    if (!box || !title || !sub || !fillBtn || !dismissBtn) return;
    title.textContent = 'Autofill with ' + (managerLabel || 'Password Manager');
    sub.textContent = 'Fill saved login for ' + (domain || 'this site') + '?';
    send('set_chrome_overlay', {{ id: 1 }});
    requestAnimationFrame(() => box.classList.add('show'));
    const done = (fill) => {{
      box.classList.remove('show');
      if (fill) send('autofill_password');
      setTimeout(maybeReleaseOverlay, 160);
    }};
    fillBtn.onclick = () => done(true);
    dismissBtn.onclick = () => done(false);
  }};

  window.kiroPromptSaveLogin = function(domain, username, password, managerLabel) {{
    const box = document.getElementById('autofillPrompt');
    const title = document.getElementById('afTitle');
    const sub = document.getElementById('afSub');
    const fillBtn = document.getElementById('afFillBtn');
    const dismissBtn = document.getElementById('afDismissBtn');
    if (!box || !title || !sub || !fillBtn || !dismissBtn) return;
    title.textContent = 'Save login to ' + (managerLabel || 'Password Manager') + '?';
    sub.textContent = (username ? (username + ' • ') : '') + (domain || 'this site');
    fillBtn.textContent = 'Save';
    dismissBtn.textContent = 'Not Now';
    send('set_chrome_overlay', {{ id: 1 }});
    requestAnimationFrame(() => box.classList.add('show'));
    const done = (save) => {{
      box.classList.remove('show');
      fillBtn.textContent = 'Autofill';
      if (save) {{
        send('save_keychain_login', {{ url: domain || '', title: username || '', core: password || '' }});
      }}
      setTimeout(maybeReleaseOverlay, 160);
    }};
    fillBtn.onclick = () => done(true);
    dismissBtn.onclick = () => done(false);
  }};

  let lastScrollMask = -1;
  function reportScrollbarMask() {{
    const tb = document.getElementById('tabScrollTrack');
    const bm = document.getElementById('bmScrollTrack');
    const mask = (tb && tb.classList.contains('visible') ? 1 : 0) | (bm && bm.classList.contains('visible') ? 2 : 0);
    if (mask !== lastScrollMask) {{
      lastScrollMask = mask;
      send('chrome_scrollbars', {{ id: mask }});
    }}
  }}
  function bindCustomHScroll(scrollerId, trackId, thumbId, blurLId, blurRId) {{
    const scroller = document.getElementById(scrollerId);
    const track = document.getElementById(trackId);
    const thumb = document.getElementById(thumbId);
    const blurL = document.getElementById(blurLId);
    const blurR = document.getElementById(blurRId);
    if (!scroller || !track || !thumb) return () => {{}};
    let dragging = false, startX = 0, startLeft = 0;

    function sync() {{
      const sw = scroller.scrollWidth;
      const cw = scroller.clientWidth;
      const overflow = sw > cw + 2;
      track.classList.toggle('visible', overflow);
      if (blurL) blurL.classList.toggle('show', overflow && scroller.scrollLeft > 2);
      if (blurR) blurR.classList.toggle('show', overflow && scroller.scrollLeft < sw - cw - 2);
      reportScrollbarMask();
      if (!overflow) return;
      const tw = track.clientWidth;
      const thumbW = Math.max(36, Math.round((cw / sw) * tw));
      const maxScroll = Math.max(1, sw - cw);
      const maxLeft = Math.max(0, tw - thumbW);
      const left = Math.round((scroller.scrollLeft / maxScroll) * maxLeft);
      thumb.style.width = thumbW + 'px';
      thumb.style.left = left + 'px';
    }}

    scroller.addEventListener('scroll', sync, {{ passive: true }});
    window.addEventListener('resize', sync);

    thumb.addEventListener('mousedown', (e) => {{
      e.preventDefault();
      e.stopPropagation();
      dragging = true;
      thumb.classList.add('dragging');
      startX = e.clientX;
      startLeft = parseFloat(thumb.style.left) || 0;
    }});
    window.addEventListener('mousemove', (e) => {{
      if (!dragging) return;
      const tw = track.clientWidth;
      const thumbW = thumb.offsetWidth || 36;
      const maxLeft = Math.max(1, tw - thumbW);
      const newLeft = Math.max(0, Math.min(maxLeft, startLeft + (e.clientX - startX)));
      const maxScroll = Math.max(0, scroller.scrollWidth - scroller.clientWidth);
      scroller.scrollLeft = (newLeft / maxLeft) * maxScroll;
    }});
    window.addEventListener('mouseup', () => {{
      if (!dragging) return;
      dragging = false;
      thumb.classList.remove('dragging');
    }});
    track.addEventListener('mousedown', (e) => {{
      if (e.target === thumb) return;
      const r = track.getBoundingClientRect();
      const thumbW = thumb.offsetWidth || 36;
      const maxLeft = Math.max(1, r.width - thumbW);
      const targetLeft = Math.max(0, Math.min(maxLeft, e.clientX - r.left - thumbW / 2));
      const maxScroll = Math.max(0, scroller.scrollWidth - scroller.clientWidth);
      scroller.scrollLeft = (targetLeft / maxLeft) * maxScroll;
    }});
    if (typeof ResizeObserver !== 'undefined') {{
      const ro = new ResizeObserver(sync);
      ro.observe(scroller);
    }}
    setTimeout(sync, 60);
    return sync;
  }}
  const syncTabScroll = bindCustomHScroll('tabbar', 'tabScrollTrack', 'tabScrollThumb', 'tabBlurL', 'tabBlurR');
  const syncBmScroll = bindCustomHScroll('bookmarks', 'bmScrollTrack', 'bmScrollThumb', 'bmBlurL', 'bmBlurR');
  window.kiroSyncScrollbars = () => {{ syncTabScroll(); syncBmScroll(); }};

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
        shell_anchor_css = shell_anchor_css,
        tab_pos = cfg.tab_position.as_str(),
        tab_dir = if is_side { "column" } else { "row" },
        ui_scale = cfg.ui_scale.clamp(0.75, 1.5),
        anim_scale = anim_scale,
        anim_body_class = anim_body_class,
        tabbar_h = if is_side { "100%" } else { "calc(44px * var(--ui-scale))" },
        tab_ov_y = if is_side { "auto" } else { "hidden" },
        tab_min_w = if is_side { "100%" } else { "92px" },
        tab_max_w = if is_side { "100%" } else { "240px" },
        tab_w = if is_side { "100%" } else { "auto" },
        nav_wrap = if is_side { "wrap" } else { "nowrap" },
        show_bm = show_bm,
        custom_css = cfg.custom_css
    )
}
