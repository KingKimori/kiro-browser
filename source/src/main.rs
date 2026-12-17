mod config;
mod efficiency;
mod passwords;
mod privacy;
mod ui;
mod ui_chrome;
mod ui_history;
mod ui_newtab;
mod ui_settings;

use config::{
    active_account_id, append_history, clear_history, load_accounts_state, load_config_for,
    load_downloads, load_userscripts, sanitize_account_id, save_accounts_state, save_config,
    save_downloads, user_downloads_dir, webkit_data_dir, AccountProfile, Bookmark, DownloadEntry,
    KiroConfig, PinnedSite,
};
use passwords::{
    build_autofill_js, extract_domain, find_custom_pw_password, find_keepassxc_password,
    find_keychain_password, save_keepassxc_password, save_keychain_password,
};
use privacy::{
    build_privacy_script, has_explicit_port, is_local_host_or_ip, is_unwanted_popup_url,
    strip_tracking_params, upgrade_to_https,
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Window, WindowBuilder, WindowId};
use wry::dpi::{LogicalPosition, LogicalSize as WryLogicalSize, Position, Size};
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const CHROME_HEIGHT: f64 = 108.0;

#[cfg(target_os = "macos")]
fn set_webview_transparent(wv: &WebView) {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use wry::WebViewExtMacOS;
    let wk = wv.webview();
    unsafe {
        let view: *const AnyObject = (&*wk as *const _) as *const AnyObject;
        if let (Some(num_cls), Some(str_cls)) =
            (AnyClass::get("NSNumber"), AnyClass::get("NSString"))
        {
            let no_val: *mut AnyObject = msg_send![num_cls, numberWithBool: false];
            let key: *mut AnyObject =
                msg_send![str_cls, stringWithUTF8String: c"drawsBackground".as_ptr()];
            let _: () = msg_send![view, setValue: no_val, forKey: key];
        }
        if let Some(color_cls) = AnyClass::get("NSColor") {
            let clear: *mut AnyObject = msg_send![color_cls, clearColor];
            let has_sel: bool =
                msg_send![view, respondsToSelector: objc2::sel!(setUnderPageBackgroundColor:)];
            if has_sel {
                let _: () = msg_send![view, setUnderPageBackgroundColor: clear];
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn set_webview_transparent(_wv: &WebView) {}

#[cfg(target_os = "macos")]
fn raise_chrome_webview(wv: &WebView) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use wry::WebViewExtMacOS;
    let wk = wv.webview();
    unsafe {
        let view: *const AnyObject = (&*wk as *const _) as *const AnyObject;
        let superview: *mut AnyObject = msg_send![view, superview];
        if !superview.is_null() {
            let _: () = msg_send![superview, addSubview: view, positioned: 1isize, relativeTo: std::ptr::null::<AnyObject>()];
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn raise_chrome_webview(_wv: &WebView) {}

#[cfg(target_os = "macos")]
fn set_macos_swipe_gestures(wv: &WebView, enabled: bool) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use wry::WebViewExtMacOS;
    let wk = wv.webview();
    unsafe {
        let view: *const AnyObject = (&*wk as *const _) as *const AnyObject;
        let has_sel: bool = msg_send![view, respondsToSelector: objc2::sel!(setAllowsBackForwardNavigationGestures:)];
        if has_sel {
            let _: () = msg_send![view, setAllowsBackForwardNavigationGestures: enabled];
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn set_macos_swipe_gestures(_wv: &WebView, _enabled: bool) {}

#[cfg(target_os = "macos")]
fn trigger_macos_haptic(pattern: &str) -> Result<&'static str, &'static str> {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    let (pat_code, label): (isize, &'static str) = match pattern {
        "generic" => (0, "Generic (Soft Tap)"),
        "level_change" => (2, "Level Change (Firm Notch)"),
        _ => (1, "Alignment (Crisp Tick)"),
    };
    unsafe {
        let Some(cls) = AnyClass::get("NSHapticFeedbackManager") else {
            return Err("NSHapticFeedbackManager class unavailable");
        };
        let performer: *mut AnyObject = msg_send![cls, defaultPerformer];
        if performer.is_null() {
            return Err("Haptic performer returned null");
        }
        let has_sel: bool = msg_send![performer, respondsToSelector: objc2::sel!(performFeedbackPattern:performanceTime:)];
        if !has_sel {
            return Err("performFeedbackPattern selector unavailable");
        }
        // NSHapticFeedbackPerformanceTimeDefault = 0 (Apple's recommended immediate Force Touch timing)
        let _: () = msg_send![performer, performFeedbackPattern: pat_code, performanceTime: 0usize];
        Ok(label)
    }
}

#[cfg(not(target_os = "macos"))]
fn trigger_macos_haptic(_pattern: &str) -> Result<&'static str, &'static str> {
    Err("Scroll haptics are macOS-only")
}

fn fire_haptic_burst(proxy: &EventLoopProxy<UserEvent>, base_pattern: &str, _strength: u8, is_test: bool) {
    if !is_test {
        let _ = trigger_macos_haptic(base_pattern);
    } else {
        // Delay 120ms so the physical trackpad click finishes before the single preview tick
        let pat = base_pattern.to_string();
        let proxy_bg = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(120));
            let _ = proxy_bg.send_event(UserEvent::HapticPulse(pat));
        });
    }
}
#[cfg(target_os = "macos")]
const KIRO_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15 Kiro/1.0";
#[cfg(target_os = "windows")]
const KIRO_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Kiro/1.0";
#[cfg(target_os = "linux")]
const KIRO_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15 Kiro/1.0";

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn new_bm_id() -> String {
    let ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    format!("bm-{}", ns)
}

#[derive(Debug, Clone, Serialize)]
struct TabInfo {
    id: u64,
    title: String,
    url: String,
    private: bool,
    playing_audio: bool,
    muted: bool,
    #[serde(default)]
    sleeping: bool,
    #[serde(skip)]
    last_active_secs: u64,
}

struct BrowserWindow {
    win_num: u64,
    window: Window,
    chrome_webview: WebView,
    split_divider: WebView,
    chrome_overlay: bool,
    win_w: f64,
    win_h: f64,
    is_private: bool,
    tabs: HashMap<u64, WebView>,
    tabs_meta: Vec<TabInfo>,
    active_tab_id: u64,
    split_tab_id: Option<u64>,
    split_right_focused: bool,
    split_ratio: f64,
    split_anim_from: f64,
    split_anim_to: f64,
    split_anim_start: Option<std::time::Instant>,
    split_anim_dur_ms: f64,
    split_dragging: bool,
    zoom_pct: i32,
}

#[derive(Debug)]
enum UserEvent {
    Ipc(WindowId, String),
    PageNavigated(WindowId, u64, String, String),
    TitleUpdated(WindowId, u64, String),
    TabAudioChanged(WindowId, u64, bool),
    FocusTab(WindowId, u64),
    OpenNewTab(WindowId, String, bool),
    DownloadPrompt(WindowId, String, String),
    DownloadUpdated(WindowId),
    EfficiencyTick,
    HapticPulse(String),
    SplitAnimTick(WindowId),
}

fn filename_from_url_or_path(url: &str, dest: Option<&Path>) -> String {
    if let Some(name) = dest.and_then(|p| p.file_name()).and_then(|n| n.to_str()) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    let clean = url.split('?').next().unwrap_or(url).split('#').next().unwrap_or(url);
    if let Some(seg) = clean.rsplit('/').next() {
        let trimmed = seg.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "download".to_string()
}

fn record_download(id: &str, filename: &str, url: &str, path: &str, status: &str) {
    let mut items = load_downloads();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Some(existing) = items.iter_mut().find(|d| d.id == id) {
        existing.filename = filename.to_string();
        if !path.is_empty() {
            existing.path = path.to_string();
        }
        existing.status = status.to_string();
        existing.timestamp = ts;
    } else {
        items.insert(
            0,
            DownloadEntry {
                id: id.to_string(),
                filename: filename.to_string(),
                url: url.to_string(),
                path: path.to_string(),
                status: status.to_string(),
                timestamp: ts,
            },
        );
    }
    items.truncate(50);
    save_downloads(&items);
}

fn spawn_external_downloader(prog: &str, url: &str) {
    let p = prog.trim();
    if p.is_empty() {
        return;
    }
    #[cfg(target_os = "macos")]
    {
        if !p.contains('/') || p.ends_with(".app") {
            let _ = Command::new("open").arg("-a").arg(p).arg(url).spawn();
        } else {
            let _ = Command::new(p).arg(url).spawn();
        }
    }
    #[cfg(target_os = "windows")]
    {
        if Command::new(p).arg(url).spawn().is_err() {
            let _ = Command::new("cmd").args(["/C", "start", "", p, url]).spawn();
        }
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new(p).arg(url).spawn();
    }
}

fn reveal_download_item(path_str: &str) {
    let target = if !path_str.is_empty() && PathBuf::from(path_str).exists() {
        PathBuf::from(path_str)
    } else {
        user_downloads_dir()
    };
    #[cfg(target_os = "macos")]
    {
        if target.is_file() {
            let _ = Command::new("open").arg("-R").arg(&target).spawn();
        } else {
            let _ = Command::new("open").arg(&target).spawn();
        }
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer").arg(&target).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let dir = if target.is_file() {
            target.parent().unwrap_or(&target).to_path_buf()
        } else {
            target
        };
        let _ = Command::new("xdg-open").arg(&dir).spawn();
    }
}

#[derive(Deserialize)]
struct IpcMessage {
    cmd: String,
    id: Option<u64>,
    url: Option<String>,
    title: Option<String>,
    config: Option<KiroConfig>,
    core: Option<String>,
    emoji: Option<String>,
    playing: Option<bool>,
}

#[derive(Deserialize)]
struct NewtabPrefs {
    home_title: String,
    home_url: String,
    show_newtab_search: bool,
    show_newtab_pins: bool,
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn normalize_url(raw: &str, cfg: &KiroConfig) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("kiro://") {
        return trimmed.to_string();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let upgraded = upgrade_to_https(trimmed, cfg.https_only);
        return if cfg.strip_trackers {
            strip_tracking_params(&upgraded)
        } else {
            upgraded
        };
    }
    if !trimmed.contains(' ') && (is_local_host_or_ip(trimmed) || has_explicit_port(trimmed)) {
        return format!("http://{}", trimmed);
    }
    if !trimmed.contains(' ') && trimmed.contains('.') {
        let scheme = if cfg.https_only { "https" } else { "http" };
        return format!("{}://{}", scheme, trimmed);
    }
    format!("{}{}", cfg.search_engine, percent_encode(trimmed))
}

fn resolve_home_url(cfg: &KiroConfig) -> String {
    let trimmed = cfg.home_url.trim();
    if trimmed.is_empty() || trimmed == "kiro://newtab" {
        "kiro://newtab".to_string()
    } else {
        normalize_url(trimmed, cfg)
    }
}

fn title_from_url(url: &str) -> String {
    if url == "kiro://newtab" {
        return "New Tab".to_string();
    }
    if url.starts_with("kiro://settings") {
        return "Settings".to_string();
    }
    if url == "kiro://history" {
        return "History".to_string();
    }
    let clean = url
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    clean.split('/').next().unwrap_or("Tab").to_string()
}

fn chrome_rect(w: f64, h: f64, cfg: &KiroConfig) -> Rect {
    let scale = cfg.ui_scale.clamp(0.75, 1.5);
    let base_h = if cfg.show_bookmarks_bar { CHROME_HEIGHT } else { 84.0 };
    let bar_h = (base_h * scale).round();
    let side_w = (250.0 * scale).round();
    match cfg.tab_position.as_str() {
        "bottom" => Rect {
            position: Position::Logical(LogicalPosition::new(0.0, (h - bar_h).max(0.0))),
            size: Size::Logical(WryLogicalSize::new(w, bar_h)),
        },
        "left" => Rect {
            position: Position::Logical(LogicalPosition::new(0.0, 0.0)),
            size: Size::Logical(WryLogicalSize::new(side_w, h)),
        },
        "right" => Rect {
            position: Position::Logical(LogicalPosition::new((w - side_w).max(0.0), 0.0)),
            size: Size::Logical(WryLogicalSize::new(side_w, h)),
        },
        _ => Rect {
            position: Position::Logical(LogicalPosition::new(0.0, 0.0)),
            size: Size::Logical(WryLogicalSize::new(w, bar_h)),
        },
    }
}

fn content_rect(w: f64, h: f64, cfg: &KiroConfig) -> Rect {
    let scale = cfg.ui_scale.clamp(0.75, 1.5);
    let base_h = if cfg.show_bookmarks_bar { CHROME_HEIGHT } else { 84.0 };
    let bar_h = (base_h * scale).round();
    let side_w = (250.0 * scale).round();
    match cfg.tab_position.as_str() {
        "bottom" => Rect {
            position: Position::Logical(LogicalPosition::new(0.0, 0.0)),
            size: Size::Logical(WryLogicalSize::new(w, (h - bar_h).max(100.0))),
        },
        "left" => Rect {
            position: Position::Logical(LogicalPosition::new(side_w, 0.0)),
            size: Size::Logical(WryLogicalSize::new((w - side_w).max(200.0), h)),
        },
        "right" => Rect {
            position: Position::Logical(LogicalPosition::new(0.0, 0.0)),
            size: Size::Logical(WryLogicalSize::new((w - side_w).max(200.0), h)),
        },
        _ => Rect {
            position: Position::Logical(LogicalPosition::new(0.0, bar_h)),
            size: Size::Logical(WryLogicalSize::new(w, (h - bar_h).max(100.0))),
        },
    }
}

fn render_divider_html() -> &'static str {
    r##"<!DOCTYPE html><html><head><meta charset="utf-8"><style>
html,body{margin:0;padding:0;width:100vw;height:100vh;background:transparent;overflow:hidden;cursor:col-resize;user-select:none;-webkit-user-select:none;display:flex;align-items:center;justify-content:center;}
.track{position:fixed;top:0;bottom:0;left:50%;transform:translateX(-50%);width:8px;display:flex;align-items:center;justify-content:center;cursor:col-resize;}
.line{width:2px;height:100%;background:rgba(255,255,255,0.16);transition:background .15s,width .15s;}
.grip{position:absolute;width:4px;height:42px;border-radius:4px;background:rgba(255,255,255,0.42);transition:background .15s,transform .15s;}
body.dragging .line, .track:hover .line{width:3px;background:#D4AF37;}
body.dragging .grip, .track:hover .grip{background:#D4AF37;transform:scaleY(1.15);}
</style></head><body><div class="track" id="track"><div class="line"></div><div class="grip"></div></div><script>
let dragging=false;
const track=document.getElementById('track');
function send(cmd,extra={}){window.ipc.postMessage(JSON.stringify(Object.assign({cmd},extra)));}
document.addEventListener('pointerdown',(e)=>{if(e.button!==0)return;dragging=true;document.body.classList.add('dragging');send('split_drag_start');});
window.addEventListener('pointermove',(e)=>{if(!dragging)return;const r=Math.min(0.8,Math.max(0.2,e.clientX/Math.max(1,window.innerWidth)));track.style.left=(r*100)+'%';send('split_drag_move',{url:String(r)});});
function endDrag(){if(!dragging)return;dragging=false;document.body.classList.remove('dragging');track.style.left='50%';send('split_drag_end');}
window.addEventListener('pointerup',endDrag);
window.addEventListener('pointercancel',endDrag);
document.addEventListener('dblclick',()=>send('split_reset_ratio'));
</script></body></html>"##
}

fn align_split_tab_order(bw: &mut BrowserWindow) {
    if let Some(sid) = bw.split_tab_id {
        let (left_id, right_id) = if bw.split_right_focused {
            (sid, bw.active_tab_id)
        } else {
            (bw.active_tab_id, sid)
        };
        if let (Some(lpos), Some(rpos)) = (
            bw.tabs_meta.iter().position(|t| t.id == left_id),
            bw.tabs_meta.iter().position(|t| t.id == right_id),
        ) {
            if lpos > rpos {
                let item = bw.tabs_meta.remove(lpos);
                bw.tabs_meta.insert(rpos, item);
            }
        }
    }
}

fn start_split_anim(
    bw: &mut BrowserWindow,
    wid: WindowId,
    from_ratio: f64,
    to_ratio: f64,
    anim_speed: f64,
    proxy: &EventLoopProxy<UserEvent>,
) {
    let from = from_ratio.clamp(0.2, 0.8);
    let to = to_ratio.clamp(0.2, 0.8);
    if anim_speed <= 0.0 || (from - to).abs() < 0.005 {
        bw.split_ratio = to;
        bw.split_anim_start = None;
        return;
    }
    let dur_ms = (260.0 * anim_speed).clamp(80.0, 900.0);
    bw.split_ratio = from;
    bw.split_anim_from = from;
    bw.split_anim_to = to;
    bw.split_anim_start = Some(std::time::Instant::now());
    bw.split_anim_dur_ms = dur_ms;
    let proxy_bg = proxy.clone();
    std::thread::spawn(move || {
        let start = std::time::Instant::now();
        let total = std::time::Duration::from_secs_f64(dur_ms / 1000.0);
        let step = std::time::Duration::from_millis(8); // ~120fps for ProMotion displays
        loop {
            if proxy_bg.send_event(UserEvent::SplitAnimTick(wid)).is_err() {
                break;
            }
            if start.elapsed() >= total {
                break;
            }
            std::thread::sleep(step);
        }
    });
}

fn apply_window_bounds(bw: &BrowserWindow, cfg: &KiroConfig) {
    let chr_r = if bw.chrome_overlay {
        Rect {
            position: Position::Logical(LogicalPosition::new(0.0, 0.0)),
            size: Size::Logical(WryLogicalSize::new(bw.win_w, bw.win_h)),
        }
    } else {
        chrome_rect(bw.win_w, bw.win_h, cfg)
    };
    let _ = bw.chrome_webview.set_bounds(chr_r);

    let cr = content_rect(bw.win_w, bw.win_h, cfg);
    let (cx, cy, cw, ch) = match (cr.position, cr.size) {
        (Position::Logical(p), Size::Logical(s)) => (p.x, p.y, s.width, s.height),
        _ => (0.0, CHROME_HEIGHT, bw.win_w, (bw.win_h - CHROME_HEIGHT).max(100.0)),
    };

    let valid_split = bw
        .split_tab_id
        .filter(|&sid| sid != bw.active_tab_id && bw.tabs.contains_key(&sid));

    if let Some(sid) = valid_split {
        let divider_w = 8.0;
        let ratio = bw.split_ratio.clamp(0.2, 0.8);
        let max_left = (cw - divider_w - 140.0).max(140.0);
        let left_w = ((cw - divider_w) * ratio).round().clamp(140.0, max_left);
        let right_w = (cw - divider_w - left_w).max(140.0);
        let left_r = Rect {
            position: Position::Logical(LogicalPosition::new(cx, cy)),
            size: Size::Logical(WryLogicalSize::new(left_w, ch)),
        };
        let right_r = Rect {
            position: Position::Logical(LogicalPosition::new(cx + left_w + divider_w, cy)),
            size: Size::Logical(WryLogicalSize::new(right_w, ch)),
        };
        let (left_id, right_id) = if bw.split_right_focused {
            (sid, bw.active_tab_id)
        } else {
            (bw.active_tab_id, sid)
        };
        for (tid, wv) in &bw.tabs {
            if *tid == left_id {
                let _ = wv.set_bounds(left_r);
                let _ = wv.set_visible(true);
            } else if *tid == right_id {
                let _ = wv.set_bounds(right_r);
                let _ = wv.set_visible(true);
            } else {
                let _ = wv.set_visible(false);
            }
        }
        let div_r = if bw.split_dragging {
            Rect {
                position: Position::Logical(LogicalPosition::new(cx, cy)),
                size: Size::Logical(WryLogicalSize::new(cw, ch)),
            }
        } else {
            Rect {
                position: Position::Logical(LogicalPosition::new(cx + left_w, cy)),
                size: Size::Logical(WryLogicalSize::new(divider_w, ch)),
            }
        };
        let _ = bw.split_divider.set_bounds(div_r);
        let _ = bw.split_divider.set_visible(true);
        raise_chrome_webview(&bw.split_divider);
    } else {
        let _ = bw.split_divider.set_visible(false);
        for (tid, wv) in &bw.tabs {
            if *tid == bw.active_tab_id {
                let _ = wv.set_bounds(cr);
                let _ = wv.set_visible(true);
            } else {
                let _ = wv.set_visible(false);
            }
        }
    }
    raise_chrome_webview(&bw.chrome_webview);
}

fn handle_kiro_protocol(
    uri: &str,
    cfg: &Arc<Mutex<KiroConfig>>,
) -> Response<Cow<'static, [u8]>> {
    let guard = cfg.lock().unwrap();
    let route = uri
        .trim_start_matches("kiro://")
        .trim_start_matches("http://kiro.localhost/")
        .trim_start_matches("https://kiro.localhost/");
    let html = if route.starts_with("chrome") {
        ui_chrome::render_chrome_html(&guard)
    } else if route.starts_with("settings") {
        ui_settings::render_settings_html(&guard)
    } else if route.starts_with("history") {
        ui_history::render_history_html(&guard)
    } else {
        ui_newtab::render_newtab_html(&guard)
    };
    Response::builder()
        .header(CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Cow::Owned(html.into_bytes()))
        .unwrap()
}

#[allow(clippy::too_many_arguments)]
fn create_tab_webview(
    window: &Window,
    wid: WindowId,
    web_ctx: &mut WebContext,
    tab_id: u64,
    url: &str,
    private: bool,
    w: f64,
    h: f64,
    cfg: &Arc<Mutex<KiroConfig>>,
    userscripts: &str,
    proxy: EventLoopProxy<UserEvent>,
) -> WebView {
    let cfg_proto = Arc::clone(cfg);
    let (privacy_js, c_rect) = {
        let guard = cfg.lock().unwrap();
        let mut js = build_privacy_script(&guard, userscripts);
        js.push_str(&format!(
            "window.__kiroInvertScroll={};window.__kiroTrackpadGestures={};window.__kiroUseNativeSwipe={};window.__kiroScrollHaptics={};window.__kiroScrollHapticsStep={};window.__kiroHdrPreferred={};window.__kiroAdaptiveRefresh={};",
            guard.invert_scroll,
            guard.trackpad_gestures,
            cfg!(target_os = "macos"),
            cfg!(target_os = "macos") && guard.scroll_haptics_enabled,
            guard.scroll_haptics_step.clamp(20, 200),
            guard.hdr_preferred,
            guard.adaptive_refresh_rate
        ));
        js.push_str(r##"
(function(){
  // Smart Adaptive Refresh Rate (ProMotion / VRR idle animation pausing)
  window.__kiroSetAdaptiveRefresh=function(v){
    window.__kiroAdaptiveRefresh=!!v;
    if(!v&&document.documentElement)document.documentElement.classList.remove('__kiro-idle');
  };
  if(!location.protocol.startsWith('kiro')){
    var __kiroIdleTimer=null;
    var __kiroIdleStyle=null;
    function ensureIdleStyle(){
      if(__kiroIdleStyle||!document.head)return;
      __kiroIdleStyle=document.createElement('style');
      __kiroIdleStyle.id='__kiro-adaptive-hz';
      __kiroIdleStyle.textContent='html.__kiro-idle *,html.__kiro-idle *::before,html.__kiro-idle *::after{animation-play-state:paused!important;}html.__kiro-idle video,html.__kiro-idle [role="progressbar"]{animation-play-state:running!important;}';
      document.head.appendChild(__kiroIdleStyle);
    }
    function wakeDisplay(){
      if(document.documentElement)document.documentElement.classList.remove('__kiro-idle');
      clearTimeout(__kiroIdleTimer);
      if(!window.__kiroAdaptiveRefresh)return;
      __kiroIdleTimer=setTimeout(function(){
        if(!window.__kiroAdaptiveRefresh||!document.documentElement)return;
        ensureIdleStyle();
        // Don't pause when media is actively playing
        var vids=document.querySelectorAll('video');
        for(var i=0;i<vids.length;i++){if(!vids[i].paused&&!vids[i].ended)return;}
        document.documentElement.classList.add('__kiro-idle');
      },4500);
    }
    ['pointermove','pointerdown','wheel','keydown','touchstart','scroll'].forEach(function(ev){
      window.addEventListener(ev,wakeDisplay,{capture:true,passive:true});
    });
    document.addEventListener('visibilitychange',function(){
      if(document.hidden&&window.__kiroAdaptiveRefresh&&document.documentElement){
        ensureIdleStyle();
        document.documentElement.classList.add('__kiro-idle');
      }else{wakeDisplay();}
    },{passive:true});
    wakeDisplay();
  }
})();
"##);
        js.push_str(r##"
(function(){
  window.__kiroSetInvertScroll=function(v){window.__kiroInvertScroll=!!v;};
  window.__kiroSetTrackpadGestures=function(v){window.__kiroTrackpadGestures=!!v;};
  window.__kiroSetScrollHaptics=function(en,step){window.__kiroScrollHaptics=!!en;if(typeof step==='number')window.__kiroScrollHapticsStep=Math.max(20,Math.min(200,step));};
  window.__kiroApplyHdr=function(v){
    window.__kiroHdrPreferred=!!v;
    try{
      if(document.documentElement){
        document.documentElement.style.setProperty('dynamic-range-limit',v?'high':'standard');
      }
    }catch(e){}
  };
  if(document.readyState==='loading'){
    document.addEventListener('DOMContentLoaded',function(){window.__kiroApplyHdr(window.__kiroHdrPreferred);},{once:true});
  }else{
    window.__kiroApplyHdr(window.__kiroHdrPreferred);
  }
  function findScrollTarget(el){
    var cur=el;
    while(cur&&cur!==document.body&&cur!==document.documentElement){
      if(cur.nodeType===1){
        var cs=window.getComputedStyle(cur);
        var oy=cs.overflowY, ox=cs.overflowX;
        var canY=(oy==='auto'||oy==='scroll'||oy==='overlay')&&cur.scrollHeight>cur.clientHeight+1;
        var canX=(ox==='auto'||ox==='scroll'||ox==='overlay')&&cur.scrollWidth>cur.clientWidth+1;
        if(canY||canX)return cur;
      }
      cur=cur.parentNode;
    }
    return null;
  }
  function canScrollHoriz(el,dir){
    var cur=el;
    while(cur&&cur!==document.body&&cur!==document.documentElement){
      if(cur.nodeType===1){
        var cs=window.getComputedStyle(cur);
        var ox=cs.overflowX;
        if((ox==='auto'||ox==='scroll'||ox==='overlay')&&cur.scrollWidth>cur.clientWidth+2){
          if(dir>0&&cur.scrollLeft+cur.clientWidth<cur.scrollWidth-2)return true;
          if(dir<0&&cur.scrollLeft>2)return true;
        }
      }
      cur=cur.parentNode;
    }
    return false;
  }
  var __kiroSwipeAccum=0, __kiroSwipeTimer=null, __kiroSwipeLock=0, __kiroSwipeBadge=null;
  var __kiroHapticAccum=0, __kiroLastHaptic=0;
  var __kiroZoomScale=1.0, __kiroZoomRaf=0, __kiroZoomSyncTimer=null;
  var __kiroDefaultZoom=1.0, __kiroDetentActive=true, __kiroDetentAccum=0, __kiroDetentDir=0, __kiroDetentCooldown=0;
  var __kiroZoomBadge=null, __kiroZoomBadgeTimer=null;
  function showZoomBadge(pct,snapped){
    if(!document.body)return;
    if(!__kiroZoomBadge){
      __kiroZoomBadge=document.createElement('div');
      __kiroZoomBadge.id='__kiro-zoom-badge';
      __kiroZoomBadge.style.cssText='position:fixed;top:18px;left:50%;transform:translateX(-50%) translateY(-6px) scale(0.9);z-index:2147483647;padding:7px 14px;border-radius:999px;background:rgba(24,24,30,0.88);border:1px solid rgba(255,255,255,0.24);color:#fff;font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text",sans-serif;font-size:13px;font-weight:600;letter-spacing:0.01em;pointer-events:none;box-shadow:0 12px 28px rgba(0,0,0,0.42);backdrop-filter:blur(18px);-webkit-backdrop-filter:blur(18px);opacity:0;transition:opacity 0.16s cubic-bezier(0.22,1,0.36,1),transform 0.22s cubic-bezier(0.22,1,0.36,1),border-color 0.18s;';
      document.body.appendChild(__kiroZoomBadge);
    }
    __kiroZoomBadge.textContent=snapped?(pct+'% • Default'):(pct+'%');
    __kiroZoomBadge.style.borderColor=snapped?'rgba(212,175,55,0.85)':'rgba(255,255,255,0.24)';
    __kiroZoomBadge.style.opacity='1';
    __kiroZoomBadge.style.transform=snapped?'translateX(-50%) translateY(0) scale(1.06)':'translateX(-50%) translateY(0) scale(1)';
    clearTimeout(__kiroZoomBadgeTimer);
    __kiroZoomBadgeTimer=setTimeout(function(){
      if(__kiroZoomBadge){
        __kiroZoomBadge.style.opacity='0';
        __kiroZoomBadge.style.transform='translateX(-50%) translateY(-6px) scale(0.9)';
      }
    },680);
  }
  window.__kiroSetZoomScale=function(pct){
    var s=Math.max(0.5,Math.min(3.0,(Number(pct)||100)/100));
    var isDefault=Math.abs(s-__kiroDefaultZoom)<0.005;
    __kiroZoomScale=isDefault?__kiroDefaultZoom:s;
    __kiroDetentActive=isDefault;
    __kiroDetentAccum=0;
    __kiroDetentDir=0;
    document.documentElement.style.transition='zoom 0.18s cubic-bezier(0.22,1,0.36,1)';
    document.documentElement.style.zoom=String(__kiroZoomScale);
    showZoomBadge(Math.round(__kiroZoomScale*100),isDefault);
    setTimeout(function(){if(document.documentElement)document.documentElement.style.transition='';},200);
  };
  function scheduleZoomApply(snapped){
    if(__kiroZoomRaf)return;
    __kiroZoomRaf=requestAnimationFrame(function(){
      __kiroZoomRaf=0;
      document.documentElement.style.transition=snapped?'zoom 0.12s cubic-bezier(0.22,1,0.36,1)':'';
      document.documentElement.style.zoom=String(__kiroZoomScale);
    });
    showZoomBadge(Math.round(__kiroZoomScale*100),!!snapped);
    clearTimeout(__kiroZoomSyncTimer);
    __kiroZoomSyncTimer=setTimeout(function(){
      try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'set_zoom_label',id:Math.round(__kiroZoomScale*100)}));}catch(err){}
    },80);
  }
  function showSwipeBadge(dir){
    if(!document.body)return;
    if(!__kiroSwipeBadge){
      __kiroSwipeBadge=document.createElement('div');
      __kiroSwipeBadge.id='__kiro-swipe-badge';
      __kiroSwipeBadge.style.cssText='position:fixed;top:50%;transform:translateY(-50%) scale(0.85);z-index:2147483647;width:46px;height:46px;border-radius:50%;background:rgba(24,24,30,0.88);border:1px solid rgba(255,255,255,0.28);color:#fff;font-size:20px;display:flex;align-items:center;justify-content:center;pointer-events:none;box-shadow:0 12px 28px rgba(0,0,0,0.48);backdrop-filter:blur(18px);-webkit-backdrop-filter:blur(18px);opacity:0;transition:opacity 0.16s cubic-bezier(0.22,1,0.36,1),transform 0.18s cubic-bezier(0.22,1,0.36,1);';
      document.body.appendChild(__kiroSwipeBadge);
    }
    __kiroSwipeBadge.textContent=dir==='back'?'\u2190':'\u2192';
    __kiroSwipeBadge.style.left=dir==='back'?'16px':'auto';
    __kiroSwipeBadge.style.right=dir==='forward'?'16px':'auto';
    __kiroSwipeBadge.style.opacity='1';
    __kiroSwipeBadge.style.transform='translateY(-50%) scale(1)';
    clearTimeout(__kiroSwipeBadge._t);
    __kiroSwipeBadge._t=setTimeout(function(){
      if(__kiroSwipeBadge){
        __kiroSwipeBadge.style.opacity='0';
        __kiroSwipeBadge.style.transform='translateY(-50%) scale(0.85)';
      }
    },260);
  }
  window.addEventListener('wheel',function(e){
    var dx=e.deltaX, dy=e.deltaY;
    if(e.deltaMode===1){dx*=16;dy*=16;}
    else if(e.deltaMode===2){dx*=window.innerWidth;dy*=window.innerHeight;}
    // Magnetic detent pinch-to-zoom: snaps smoothly into default (100%), holds with tension, releases cleanly past threshold
    if(window.__kiroTrackpadGestures&&e.ctrlKey&&!location.protocol.startsWith('kiro')){
      e.preventDefault();
      if(Math.abs(dy)<0.8)return;
      var prev=__kiroZoomScale;
      var clampedDy=Math.max(-40,Math.min(40,dy));
      var nowZ=Date.now();
      var snappedNow=false;
      if(__kiroDetentActive){
        var dir=clampedDy>0?1:-1;
        if(__kiroDetentDir!==0&&dir!==__kiroDetentDir){
          __kiroDetentAccum=0;
        }
        __kiroDetentDir=dir;
        __kiroDetentAccum+=Math.abs(clampedDy);
        if(__kiroDetentAccum<48){
          __kiroZoomScale=__kiroDefaultZoom;
          scheduleZoomApply(true);
          return;
        }
        // Tension released — smoothly glide out from default without jumping
        __kiroDetentActive=false;
        __kiroDetentAccum=0;
        __kiroDetentDir=0;
        __kiroDetentCooldown=nowZ+260;
        __kiroZoomScale=Math.max(0.5,Math.min(3.0,__kiroDefaultZoom*Math.exp(-dir*0.015)));
        if(window.__kiroScrollHaptics&&window.ipc){
          try{window.ipc.postMessage(JSON.stringify({cmd:'haptic_tick'}));}catch(err){}
        }
        scheduleZoomApply(false);
        return;
      }
      var nextZoom=Math.max(0.5,Math.min(3.0,prev*Math.exp(-clampedDy*0.008)));
      var prevDist=prev-__kiroDefaultZoom;
      var nextDist=nextZoom-__kiroDefaultZoom;
      var crossed=(prevDist>0&&nextDist<=0)||(prevDist<0&&nextDist>=0);
      var approaching=Math.abs(nextDist)<Math.abs(prevDist)&&Math.abs(nextDist)<=0.04;
      if(nowZ>__kiroDetentCooldown&&(crossed||approaching)){
        __kiroZoomScale=__kiroDefaultZoom;
        __kiroDetentActive=true;
        __kiroDetentAccum=0;
        __kiroDetentDir=0;
        snappedNow=true;
        if(window.__kiroScrollHaptics&&window.ipc){
          try{window.ipc.postMessage(JSON.stringify({cmd:'haptic_tick'}));}catch(err){}
        }
      }else{
        __kiroZoomScale=nextZoom;
        if(window.__kiroScrollHaptics&&window.ipc){
          var hitEdge=(__kiroZoomScale===0.5&&prev>0.5)||(__kiroZoomScale===3.0&&prev<3.0);
          if(hitEdge){try{window.ipc.postMessage(JSON.stringify({cmd:'haptic_tick'}));}catch(err){}}
        }
      }
      scheduleZoomApply(snappedNow);
      return;
    }
    // Two-finger horizontal swipe Back/Forward (Windows & Linux only; macOS uses native WKWebView gestures)
    if(!window.__kiroUseNativeSwipe&&window.__kiroTrackpadGestures&&!e.ctrlKey&&!e.metaKey&&Math.abs(dx)>Math.abs(dy)*1.35&&Math.abs(dx)>4&&!location.protocol.startsWith('kiro')){
      if(!canScrollHoriz(e.target,dx)){
        var nowS=Date.now();
        if(nowS-__kiroSwipeLock>900){
          __kiroSwipeAccum+=dx;
          clearTimeout(__kiroSwipeTimer);
          __kiroSwipeTimer=setTimeout(function(){__kiroSwipeAccum=0;},180);
          if(__kiroSwipeAccum<-120){
            __kiroSwipeAccum=0;__kiroSwipeLock=nowS;
            showSwipeBadge('back');
            try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'go_back'}));}catch(err){}
          }else if(__kiroSwipeAccum>120){
            __kiroSwipeAccum=0;__kiroSwipeLock=nowS;
            showSwipeBadge('forward');
            try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'go_forward'}));}catch(err){}
          }
        }
      }
    }
    // Scroll haptic feedback ticks (macOS-only, controlled in Settings)
    if(window.__kiroScrollHaptics&&!e.ctrlKey&&!e.metaKey&&Math.abs(dy)>Math.abs(dx)&&Math.abs(dy)>0){
      var step=Math.max(20,Math.min(200,Number(window.__kiroScrollHapticsStep)||48));
      __kiroHapticAccum+=Math.abs(dy);
      var nowH=Date.now();
      if(__kiroHapticAccum>=step&&nowH-__kiroLastHaptic>14){
        __kiroHapticAccum=0;
        __kiroLastHaptic=nowH;
        try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'haptic_tick'}));}catch(err){}
      }
    }
    if(!window.__kiroInvertScroll||e.ctrlKey||e.metaKey||e.defaultPrevented)return;
    if(dx===0&&dy===0)return;
    e.preventDefault();
    var target=findScrollTarget(e.target);
    if(target){
      target.scrollBy({left:-dx,top:-dy,behavior:'auto'});
    }else{
      window.scrollBy({left:-dx,top:-dy,behavior:'auto'});
    }
  },{capture:true,passive:false});
  window.addEventListener('pointerdown',function(){try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'focus_tab'}));}catch(e){}},{capture:true,passive:true});
  function applyPaneRing(){
    var st=window.__kiroPaneState;
    if(!st)return;
    var root=document.documentElement;
    if(!root)return;
    var el=document.getElementById('__kiro-split-ring');
    if(!el){
      el=document.createElement('div');
      el.id='__kiro-split-ring';
      el.style.cssText='position:fixed;inset:0;pointer-events:none;z-index:2147483647;box-sizing:border-box;border-radius:2px;';
      root.appendChild(el);
    }
    var sp=typeof st.animSpeed==='number'?st.animSpeed:1;
    var ms=sp<=0?0:Math.round(180*sp);
    el.style.transition=ms<=0?'none':('opacity '+ms+'ms cubic-bezier(0.22,1,0.36,1), border-color '+ms+'ms, box-shadow '+ms+'ms');
    if(st.inSplit&&st.focused){
      var acc=st.accent||'#D4AF37';
      el.style.border='2.5px solid '+acc;
      el.style.boxShadow='inset 0 0 0 1px rgba(255,255,255,0.22), inset 0 0 18px '+acc+'40';
      el.style.opacity='1';
    }else if(st.inSplit){
      el.style.border='1.5px dashed rgba(96, 165, 250, 0.55)';
      el.style.boxShadow='none';
      el.style.opacity='0.85';
    }else{
      el.style.opacity='0';
      el.style.border='none';
      el.style.boxShadow='none';
    }
  }
  window.__kiroSetPaneFocus=function(focused,inSplit,accent,animSpeed){
    window.__kiroPaneState={focused:!!focused,inSplit:!!inSplit,accent:accent||'#D4AF37',animSpeed:typeof animSpeed==='number'?animSpeed:1};
    applyPaneRing();
  };
  if(document.readyState==='loading'){
    document.addEventListener('DOMContentLoaded',applyPaneRing,{once:true});
  }
  window.__kiroMuted=false;
  window.__kiroLastAudio=false;
  var audioCtxs=[];
  var OrigAC=window.AudioContext||window.webkitAudioContext;
  if(OrigAC){
    var WrappedAC=function(){
      var ctx=new OrigAC(...arguments);
      audioCtxs.push(ctx);
      if(window.__kiroMuted&&ctx.suspend){try{ctx.suspend();}catch(e){}}
      return ctx;
    };
    WrappedAC.prototype=OrigAC.prototype;
    if(window.AudioContext)window.AudioContext=WrappedAC;
    if(window.webkitAudioContext)window.webkitAudioContext=WrappedAC;
  }
  function enforceMute(){
    var media=document.querySelectorAll('audio,video');
    for(var i=0;i<media.length;i++){
      if(window.__kiroMuted&&!media[i].muted)media[i].muted=true;
    }
  }
  window.__kiroSetMuted=function(m){
    window.__kiroMuted=!!m;
    var media=document.querySelectorAll('audio,video');
    for(var i=0;i<media.length;i++){
      media[i].muted=window.__kiroMuted;
    }
    for(var j=0;j<audioCtxs.length;j++){
      try{
        if(window.__kiroMuted&&audioCtxs[j].suspend)audioCtxs[j].suspend();
        else if(!window.__kiroMuted&&audioCtxs[j].resume)audioCtxs[j].resume();
      }catch(e){}
    }
    checkAudio();
  };
  function checkAudio(){
    if(document.hidden&&!window.__kiroLastAudio)return;
    enforceMute();
    var media=document.querySelectorAll('audio,video');
    var playing=false;
    for(var i=0;i<media.length;i++){
      var el=media[i];
      if(!el.paused&&!el.ended&&el.readyState>0&&(window.__kiroMuted||(!el.muted&&el.volume>0))){
        playing=true;break;
      }
    }
    if(!playing){
      for(var j=0;j<audioCtxs.length;j++){
        if(audioCtxs[j].state==='running'){playing=true;break;}
      }
    }
    if(playing!==window.__kiroLastAudio){
      window.__kiroLastAudio=playing;
      try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'tab_audio',playing:playing}));}catch(e){}
    }
  }
  ['play','pause','ended','volumechange'].forEach(function(ev){
    window.addEventListener(ev,checkAudio,{capture:true,passive:true});
  });
  setInterval(checkAudio,800);

  // Safari-style inline password autofill key badge & floating popover
  if(!location.protocol.startsWith('kiro')){
    var __kiroActivePwInput=null;
    var __kiroKeyBtn=null;
    var __kiroPopover=null;
    var __kiroLastProbeKey='';
    var __kiroLastProbeAt=0;

    function isLoginInput(el){
      if(!el||el.tagName!=='INPUT')return false;
      var t=(el.type||'text').toLowerCase();
      if(t==='password')return true;
      if(t!=='text'&&t!=='email'&&t!=='tel'&&t!=='search'&&t!=='')return false;
      if(el.disabled||el.readOnly)return false;
      var meta=((el.name||'')+' '+(el.id||'')+' '+(el.autocomplete||'')+' '+(el.placeholder||'')+' '+(el.getAttribute('aria-label')||'')).toLowerCase();
      if(/user|login|email|acct|account|uid|uname|identifier|sign.?in/.test(meta))return true;
      var form=el.form||el.closest('form');
      if(form&&form.querySelector('input[type="password"]'))return true;
      if(document.querySelector('input[type="password"]')){
        var r=el.getBoundingClientRect();
        if(r.width>100&&r.height>18&&/name|mail|id|host/.test(meta))return true;
      }
      return false;
    }

    function ensureUi(){
      if(!document.body)return false;
      if(!__kiroKeyBtn){
        __kiroKeyBtn=document.createElement('button');
        __kiroKeyBtn.id='__kiro-pw-key';
        __kiroKeyBtn.type='button';
        __kiroKeyBtn.title='Kiro Autofill';
        __kiroKeyBtn.textContent='\uD83D\uDD11';
        __kiroKeyBtn.style.cssText='position:fixed;z-index:2147483645;width:24px;height:22px;padding:0;margin:0;border:1px solid rgba(255,255,255,0.22);border-radius:6px;background:rgba(48,48,56,0.92);color:#f5f5f7;font-size:12px;line-height:20px;text-align:center;cursor:pointer;display:none;box-shadow:0 2px 8px rgba(0,0,0,0.35);backdrop-filter:blur(10px);-webkit-backdrop-filter:blur(10px);';
        __kiroKeyBtn.addEventListener('mousedown',function(e){
          e.preventDefault();
          e.stopPropagation();
          if(__kiroActivePwInput){
            probeInput(__kiroActivePwInput,true);
          }
        },true);
        document.body.appendChild(__kiroKeyBtn);
      }
      if(!__kiroPopover){
        __kiroPopover=document.createElement('div');
        __kiroPopover.id='__kiro-pw-popover';
        __kiroPopover.style.cssText='position:fixed;z-index:2147483646;min-width:250px;max-width:310px;border-radius:14px;background:rgba(36,36,42,0.90);border:1px solid rgba(255,255,255,0.22);box-shadow:0 18px 44px rgba(0,0,0,0.58),inset 0 1px 0 rgba(255,255,255,0.18);backdrop-filter:blur(26px) saturate(180%);-webkit-backdrop-filter:blur(26px) saturate(180%);color:#f5f5f7;font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text",sans-serif;font-size:13px;overflow:hidden;display:none;padding:6px 0;';
        document.body.appendChild(__kiroPopover);
      }
      return true;
    }

    function positionUi(){
      if(!__kiroActivePwInput||!__kiroKeyBtn)return;
      var r=__kiroActivePwInput.getBoundingClientRect();
      if(r.width===0||r.height===0||r.bottom<0||r.top>window.innerHeight){
        hideAll();
        return;
      }
      __kiroKeyBtn.style.left=Math.max(4,r.right-29)+'px';
      __kiroKeyBtn.style.top=Math.round(r.top+(r.height-22)/2)+'px';
      __kiroKeyBtn.style.display='block';
      if(__kiroPopover&&__kiroPopover.style.display==='block'){
        var popW=Math.min(310,Math.max(250,r.width));
        var left=Math.min(window.innerWidth-popW-10,Math.max(8,r.left));
        var top=r.bottom+8;
        if(top+150>window.innerHeight&&r.top>160)top=Math.max(8,r.top-124);
        __kiroPopover.style.width=popW+'px';
        __kiroPopover.style.left=left+'px';
        __kiroPopover.style.top=top+'px';
      }
    }

    function hideAll(){
      if(__kiroPopover)__kiroPopover.style.display='none';
      if(__kiroKeyBtn)__kiroKeyBtn.style.display='none';
    }

    function mkRow(icon,title,sub,onClick){
      var row=document.createElement('div');
      row.style.cssText='display:flex;align-items:center;gap:10px;padding:9px 14px;cursor:pointer;transition:background 0.12s ease;';
      row.onmouseenter=function(){row.style.background='rgba(255,255,255,0.12)';};
      row.onmouseleave=function(){row.style.background='transparent';};
      row.addEventListener('mousedown',function(e){
        e.preventDefault();
        e.stopPropagation();
        onClick();
      },true);
      if(icon){
        var ic=document.createElement('div');
        ic.textContent=icon;
        ic.style.cssText='width:30px;height:30px;border-radius:8px;background:rgba(255,255,255,0.10);display:flex;align-items:center;justify-content:center;font-size:15px;flex-shrink:0;';
        row.appendChild(ic);
      }
      var col=document.createElement('div');
      col.style.cssText='min-width:0;flex:1;';
      var t=document.createElement('div');
      t.textContent=title;
      t.style.cssText='font-weight:600;font-size:13px;color:#fff;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;';
      col.appendChild(t);
      if(sub){
        var s=document.createElement('div');
        s.textContent=sub;
        s.style.cssText='font-size:11.5px;color:rgba(235,235,245,0.62);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-top:1px;';
        col.appendChild(s);
      }
      row.appendChild(col);
      return row;
    }

    window.__kiroShowPwPopover=function(info){
      if(!ensureUi()||!__kiroActivePwInput||!info)return;
      __kiroPopover.textContent='';
      var dom=info.domain||location.hostname||'this site';
      if(info.state==='found'){
        __kiroPopover.appendChild(mkRow('\uD83D\uDD11',info.username||'Saved Login',dom,function(){
          hideAll();
          try{window.ipc.postMessage(JSON.stringify({cmd:'autofill_password'}));}catch(e){}
        }));
      }else if(info.state==='ready_prompt'){
        __kiroPopover.appendChild(mkRow('\uD83D\uDD11',info.label||('Unlock '+(info.manager||'Password Manager')),dom,function(){
          hideAll();
          try{window.ipc.postMessage(JSON.stringify({cmd:'autofill_password'}));}catch(e){}
        }));
      }else{
        var head=document.createElement('div');
        head.style.cssText='padding:8px 14px 4px;font-size:12px;color:rgba(235,235,245,0.72);line-height:1.35;';
        head.textContent=info.message||('No saved login for '+dom+'. Set up autofill to use your password manager here.');
        __kiroPopover.appendChild(head);
        var cta=mkRow('\u2699\uFE0F','Set up Autofill in Settings \u2192','KeePassXC, Keychain, or Custom CLI',function(){
          hideAll();
          try{window.ipc.postMessage(JSON.stringify({cmd:'open_settings_section',url:'passwords'}));}catch(e){}
        });
        __kiroPopover.appendChild(cta);
      }
      var sep=document.createElement('div');
      sep.style.cssText='height:1px;background:rgba(255,255,255,0.12);margin:4px 0;';
      __kiroPopover.appendChild(sep);
      var foot=document.createElement('div');
      foot.textContent='Other Passwords for '+dom+'\u2026';
      foot.style.cssText='padding:7px 14px;font-size:12.5px;color:#f5f5f7;cursor:pointer;transition:background 0.12s ease;';
      foot.onmouseenter=function(){foot.style.background='rgba(255,255,255,0.12)';};
      foot.onmouseleave=function(){foot.style.background='transparent';};
      foot.addEventListener('mousedown',function(e){
        e.preventDefault();
        e.stopPropagation();
        hideAll();
        try{window.ipc.postMessage(JSON.stringify({cmd:'open_settings_section',url:'passwords'}));}catch(err){}
      },true);
      __kiroPopover.appendChild(foot);
      __kiroPopover.style.display='block';
      positionUi();
    };

    function probeInput(el,force){
      if(!ensureUi())return;
      __kiroActivePwInput=el;
      positionUi();
      var key=location.hostname+'|'+location.pathname;
      var now=Date.now();
      if(!force&&__kiroLastProbeKey===key&&(now-__kiroLastProbeAt)<400&&__kiroPopover&&__kiroPopover.style.display==='block'){
        return;
      }
      __kiroLastProbeKey=key;
      __kiroLastProbeAt=now;
      try{
        if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'pw_probe_domain',url:location.href}));
      }catch(e){}
    }

    document.addEventListener('focusin',function(e){
      if(isLoginInput(e.target))probeInput(e.target,false);
    },true);
    document.addEventListener('mousedown',function(e){
      if(__kiroPopover&&__kiroPopover.contains(e.target))return;
      if(__kiroKeyBtn&&__kiroKeyBtn.contains(e.target))return;
      if(isLoginInput(e.target)){
        probeInput(e.target,true);
      }else{
        hideAll();
      }
    },true);
    document.addEventListener('keydown',function(e){
      if(e.key==='Escape')hideAll();
    },true);
    window.addEventListener('scroll',positionUi,{capture:true,passive:true});
    window.addEventListener('resize',positionUi,{passive:true});
  }
})();
"##);
        (js, content_rect(w, h, &guard))
    };
    let cfg_dl = Arc::clone(cfg);
    let cfg_nav = Arc::clone(cfg);
    let proxy_nav = proxy.clone();
    let proxy_ipc = proxy.clone();
    let proxy_load = proxy.clone();
    let proxy_win = proxy.clone();
    let proxy_dl_start = proxy.clone();
    let proxy_dl_done = proxy.clone();

    let wv = WebViewBuilder::with_web_context(web_ctx)
        .with_bounds(c_rect)
        .with_user_agent(KIRO_UA)
        .with_url(url)
        .with_incognito(private)
        .with_initialization_script(&privacy_js)
        .with_custom_protocol("kiro".into(), move |_id, req| {
            handle_kiro_protocol(&req.uri().to_string(), &cfg_proto)
        })
        .with_ipc_handler(move |req| {
            let body = req.body().to_string();
            if let Ok(msg) = serde_json::from_str::<IpcMessage>(&body) {
                if msg.cmd == "page_title" {
                    if let Some(t) = msg.title {
                        let _ = proxy_ipc.send_event(UserEvent::TitleUpdated(wid, tab_id, t));
                        return;
                    }
                } else if msg.cmd == "focus_tab" {
                    let _ = proxy_ipc.send_event(UserEvent::FocusTab(wid, tab_id));
                    return;
                } else if msg.cmd == "tab_audio" {
                    let _ = proxy_ipc.send_event(UserEvent::TabAudioChanged(
                        wid,
                        tab_id,
                        msg.playing.unwrap_or(false),
                    ));
                    return;
                }
            }
            let _ = proxy_ipc.send_event(UserEvent::Ipc(wid, body));
        })
        .with_on_page_load_handler(move |event, loaded_url| {
            if let PageLoadEvent::Finished = event {
                let title = title_from_url(&loaded_url);
                if !private {
                    append_history(&title, &loaded_url);
                }
                let _ = proxy_load.send_event(UserEvent::PageNavigated(wid, tab_id, loaded_url, title));
            }
        })
        .with_new_window_req_handler(move |new_url| {
            let low = new_url.to_lowercase();
            let is_bg_auth = low.is_empty()
                || low == "about:blank"
                || low.contains("/_/bscframe")
                || low.contains("/setsid")
                || low.contains("/rotatecookies")
                || low.contains("/checkconnection")
                || low.contains("/listaccounts")
                || low.contains("/checkcookie")
                || low.contains("/oauth2/iframe")
                || low.contains("signin_passive")
                || low.contains("ogs.google.com")
                || low.contains("consent.google.com")
                || low.contains("consent.youtube.com");
            if !is_bg_auth && !is_unwanted_popup_url(&new_url) {
                let _ = proxy_win.send_event(UserEvent::OpenNewTab(wid, new_url, private));
            }
            false
        })
        .with_navigation_handler(move |nav_url| {
            let low = nav_url.to_lowercase();
            let is_torrent = low.starts_with("magnet:")
                || low.split('?').next().unwrap_or(&low).ends_with(".torrent");
            if is_torrent {
                let prog = {
                    let guard = cfg_nav.lock().unwrap();
                    guard.download_program.trim().to_string()
                };
                if !prog.is_empty() {
                    spawn_external_downloader(&prog, &nav_url);
                    record_download(&nav_url, &filename_from_url_or_path(&nav_url, None), &nav_url, "", &format!("Sent to {}", prog));
                } else {
                    #[cfg(target_os = "macos")]
                    { let _ = Command::new("open").arg(&nav_url).spawn(); }
                    #[cfg(target_os = "windows")]
                    { let _ = Command::new("cmd").args(["/C", "start", "", &nav_url]).spawn(); }
                    #[cfg(target_os = "linux")]
                    { let _ = Command::new("xdg-open").arg(&nav_url).spawn(); }
                    record_download(&nav_url, &filename_from_url_or_path(&nav_url, None), &nav_url, "", "Opened with default app");
                }
                let _ = proxy_nav.send_event(UserEvent::DownloadUpdated(wid));
                return false;
            }
            true
        })
        .with_download_started_handler(move |dl_url, dest| {
            let filename = filename_from_url_or_path(&dl_url, Some(dest.as_path()));
            let (mode, prog) = {
                let guard = cfg_dl.lock().unwrap();
                (guard.download_mode.clone(), guard.download_program.clone())
            };
            if mode == "default" {
                let target = user_downloads_dir().join(&filename);
                *dest = target.clone();
                record_download(
                    &dl_url,
                    &filename,
                    &dl_url,
                    &target.to_string_lossy(),
                    "Downloading",
                );
                let _ = proxy_dl_start.send_event(UserEvent::DownloadUpdated(wid));
                true
            } else if mode == "custom" && !prog.trim().is_empty() {
                spawn_external_downloader(prog.trim(), &dl_url);
                record_download(
                    &dl_url,
                    &filename,
                    &dl_url,
                    "",
                    &format!("Sent to {}", prog.trim()),
                );
                let _ = proxy_dl_start.send_event(UserEvent::DownloadUpdated(wid));
                false
            } else {
                let _ = proxy_dl_start.send_event(UserEvent::DownloadPrompt(wid, dl_url, filename));
                false
            }
        })
        .with_download_completed_handler(move |dl_url, path_opt, success| {
            let filename = filename_from_url_or_path(&dl_url, path_opt.as_deref());
            let path_str = path_opt
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let status = if success { "Completed" } else { "Failed" };
            record_download(&dl_url, &filename, &dl_url, &path_str, status);
            let _ = proxy_dl_done.send_event(UserEvent::DownloadUpdated(wid));
        })
        .build_as_child(window)
        .expect("Failed to build tab WebView");
    {
        let guard = cfg.lock().unwrap();
        set_macos_swipe_gestures(&wv, guard.trackpad_gestures);
    }
    wv
}

fn sync_split_pane_highlights(bw: &BrowserWindow, cfg: &KiroConfig) {
    let in_split = bw
        .split_tab_id
        .is_some_and(|sid| sid != bw.active_tab_id && bw.tabs.contains_key(&sid));
    let accent = if cfg.theme.accent_color.trim().is_empty() {
        "#D4AF37"
    } else {
        cfg.theme.accent_color.trim()
    };
    let accent_json = serde_json::to_string(accent).unwrap_or_else(|_| r##""#D4AF37""##.to_string());
    for (&tid, wv) in &bw.tabs {
        let (focused, tab_in_split) = if in_split && tid == bw.active_tab_id {
            (true, true)
        } else if in_split && bw.split_tab_id == Some(tid) {
            (false, true)
        } else {
            (false, false)
        };
        let js = format!(
            "if(window.__kiroSetPaneFocus) window.__kiroSetPaneFocus({}, {}, {}, {});",
            focused, tab_in_split, accent_json, cfg.animation_speed
        );
        let _ = wv.evaluate_script(&js);
    }
}

fn show_chrome_toast(bw: &BrowserWindow, msg: &str, is_err: bool) {
    let m = serde_json::to_string(msg).unwrap_or_else(|_| "\"\"".to_string());
    let _ = bw.chrome_webview.evaluate_script(&format!(
        "if(window.showToast) window.showToast({}, {});",
        m, is_err
    ));
}

#[allow(clippy::too_many_arguments)]
fn wake_tab_if_sleeping(
    bw: &mut BrowserWindow,
    wid: WindowId,
    target_id: u64,
    current_acc_id: &str,
    web_contexts: &mut HashMap<String, WebContext>,
    cfg: &Arc<Mutex<KiroConfig>>,
    userscripts: &str,
    proxy: &EventLoopProxy<UserEvent>,
) {
    let wake_info = bw
        .tabs_meta
        .iter()
        .find(|t| t.id == target_id && (t.sleeping || !bw.tabs.contains_key(&target_id)))
        .map(|t| (t.url.clone(), t.private));
    if let Some((url, is_priv)) = wake_info {
        let ctx_key = if is_priv {
            format!("{}-private", current_acc_id)
        } else {
            current_acc_id.to_string()
        };
        let web_ctx = web_contexts
            .entry(ctx_key)
            .or_insert_with(|| WebContext::new(Some(webkit_data_dir(current_acc_id))));
        let wv = create_tab_webview(
            &bw.window,
            wid,
            web_ctx,
            target_id,
            &url,
            is_priv,
            bw.win_w,
            bw.win_h,
            cfg,
            userscripts,
            proxy.clone(),
        );
        bw.tabs.insert(target_id, wv);
        if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == target_id) {
            meta.sleeping = false;
            meta.last_active_secs = now_secs();
        }
    }
}

fn sleep_idle_tabs_in_bw(bw: &mut BrowserWindow, timeout_secs: u64, force_all_idle: bool) -> usize {
    let now = now_secs();
    let mut to_sleep = Vec::new();
    for meta in &bw.tabs_meta {
        if meta.sleeping
            || meta.id == bw.active_tab_id
            || bw.split_tab_id == Some(meta.id)
            || meta.playing_audio
            || meta.url == "kiro://settings"
            || meta.url == "kiro://history"
        {
            continue;
        }
        let idle = now.saturating_sub(meta.last_active_secs);
        if force_all_idle || (timeout_secs > 0 && idle >= timeout_secs) {
            to_sleep.push(meta.id);
        }
    }
    let count = to_sleep.len();
    for tid in to_sleep {
        bw.tabs.remove(&tid);
        if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == tid) {
            meta.sleeping = true;
        }
    }
    count
}

fn broadcast_efficiency_stats(windows: &HashMap<WindowId, BrowserWindow>, cfg: &KiroConfig) {
    let mut active_tabs = 0usize;
    let mut sleeping_tabs = 0usize;
    for bw in windows.values() {
        for t in &bw.tabs_meta {
            if t.sleeping {
                sleeping_tabs += 1;
            } else {
                active_tabs += 1;
            }
        }
    }
    let stats = efficiency::sample_live_stats(
        &cfg.efficiency_mode,
        cfg.auto_sleep_tabs,
        active_tabs,
        sleeping_tabs,
    );
    let js = format!(
        "if(window.updateEfficiencyStats) window.updateEfficiencyStats({});",
        serde_json::to_string(&stats).unwrap_or_else(|_| "{}".to_string())
    );
    for bw in windows.values() {
        for wv in bw.tabs.values() {
            let _ = wv.evaluate_script(&js);
        }
    }
}

fn sync_chrome_ui_bw(bw: &BrowserWindow, cfg: &KiroConfig) {
    let accounts = load_accounts_state();
    let downloads = load_downloads();
    let payload = serde_json::json!({
        "tabs": bw.tabs_meta,
        "activeId": bw.active_tab_id,
        "splitTabId": bw.split_tab_id,
        "splitFocusedSide": if bw.split_tab_id.is_some() { if bw.split_right_focused { "right" } else { "left" } } else { "" },
        "zoomPct": bw.zoom_pct,
        "bookmarks": cfg.bookmarks,
        "theme": cfg.theme,
        "accounts": accounts,
        "downloads": downloads,
        "downloadMode": cfg.download_mode,
        "downloadProgram": cfg.download_program,
        "chromeBgColor": cfg.chrome_bg_color,
        "chromeBgImage": cfg.chrome_bg_image,
        "uiScale": cfg.ui_scale.clamp(0.75, 1.5),
        "animationSpeed": cfg.animation_speed,
    });
    let js = format!("if(window.updateChromeState) window.updateChromeState({});", payload);
    let _ = bw.chrome_webview.evaluate_script(&js);
    sync_split_pane_highlights(bw, cfg);
}

fn broadcast_other_windows(windows: &HashMap<WindowId, BrowserWindow>) {
    let mut entries: Vec<(u64, WindowId, String, usize)> = windows
        .iter()
        .map(|(&wid, bw)| {
            let active_title = bw
                .tabs_meta
                .iter()
                .find(|t| t.id == bw.active_tab_id)
                .map(|t| t.title.clone())
                .unwrap_or_else(|| "Kiro".to_string());
            (bw.win_num, wid, active_title, bw.tabs_meta.len())
        })
        .collect();
    entries.sort_by_key(|e| e.0);
    for (_, target_wid, _, _) in &entries {
        let others: Vec<serde_json::Value> = entries
            .iter()
            .filter(|(_, wid, _, _)| wid != target_wid)
            .map(|(num, _, title, count)| {
                serde_json::json!({ "id": num, "title": title, "tabCount": count })
            })
            .collect();
        if let Some(bw) = windows.get(target_wid) {
            let js = format!(
                "if(window.updateOtherWindows) window.updateOtherWindows({});",
                serde_json::to_string(&others).unwrap_or_else(|_| "[]".to_string())
            );
            let _ = bw.chrome_webview.evaluate_script(&js);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_browser_window(
    elwt: &EventLoopWindowTarget<UserEvent>,
    current_acc_id: &str,
    web_contexts: &mut HashMap<String, WebContext>,
    cfg: &Arc<Mutex<KiroConfig>>,
    userscripts: &str,
    next_tab_id: &mut u64,
    next_win_num: &mut u64,
    is_private: bool,
    initial_url: Option<String>,
    proxy: &EventLoopProxy<UserEvent>,
) -> (WindowId, BrowserWindow) {
    let (init_w, init_h, start_url, start_priv) = {
        let guard = cfg.lock().unwrap();
        (
            guard.window_width.max(640.0),
            guard.window_height.max(480.0),
            initial_url.unwrap_or_else(|| resolve_home_url(&guard)),
            is_private || guard.private_by_default,
        )
    };
    let title = if start_priv { "Kiro — Private" } else { "Kiro" };
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(init_w, init_h))
        .with_min_inner_size(LogicalSize::new(720.0, 480.0))
        .build(elwt)
        .expect("Failed to create Kiro window");

    let wid = window.id();
    let scale = window.scale_factor();
    let phys = window.inner_size();
    let win_w = phys.width as f64 / scale;
    let win_h = phys.height as f64 / scale;

    let init_chrome_rect = {
        let guard = cfg.lock().unwrap();
        chrome_rect(win_w, win_h, &guard)
    };
    let cfg_chrome = Arc::clone(cfg);
    let proxy_chrome = proxy.clone();
    let chrome_webview = WebViewBuilder::new()
        .with_transparent(true)
        .with_bounds(init_chrome_rect)
        .with_url("kiro://chrome")
        .with_custom_protocol("kiro".into(), move |_id, req| {
            handle_kiro_protocol(&req.uri().to_string(), &cfg_chrome)
        })
        .with_ipc_handler(move |req| {
            let _ = proxy_chrome.send_event(UserEvent::Ipc(wid, req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Failed to create chrome WebView");
    set_webview_transparent(&chrome_webview);

    let proxy_div = proxy.clone();
    let split_divider = WebViewBuilder::new()
        .with_transparent(true)
        .with_bounds(Rect {
            position: Position::Logical(LogicalPosition::new(win_w * 0.5, CHROME_HEIGHT)),
            size: Size::Logical(WryLogicalSize::new(8.0, (win_h - CHROME_HEIGHT).max(100.0))),
        })
        .with_html(render_divider_html())
        .with_ipc_handler(move |req| {
            let _ = proxy_div.send_event(UserEvent::Ipc(wid, req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Failed to create split divider WebView");
    set_webview_transparent(&split_divider);
    let _ = split_divider.set_visible(false);

    let mut tabs = HashMap::new();
    let mut tabs_meta = Vec::new();
    let first_id = *next_tab_id;
    *next_tab_id += 1;

    let ctx_key = if start_priv {
        format!("{}-private", current_acc_id)
    } else {
        current_acc_id.to_string()
    };
    let web_ctx = web_contexts
        .entry(ctx_key)
        .or_insert_with(|| WebContext::new(Some(webkit_data_dir(current_acc_id))));
    let first_wv = create_tab_webview(
        &window,
        wid,
        web_ctx,
        first_id,
        &start_url,
        start_priv,
        win_w,
        win_h,
        cfg,
        userscripts,
        proxy.clone(),
    );
    tabs.insert(first_id, first_wv);
    tabs_meta.push(TabInfo {
        id: first_id,
        title: title_from_url(&start_url),
        url: start_url,
        private: start_priv,
        playing_audio: false,
        muted: false,
        sleeping: false,
        last_active_secs: now_secs(),
    });

    (
        wid,
        BrowserWindow {
            win_num: { let n = *next_win_num; *next_win_num += 1; n },
            window,
            chrome_webview,
            split_divider,
            chrome_overlay: false,
            win_w,
            win_h,
            is_private: start_priv,
            tabs,
            tabs_meta,
            active_tab_id: first_id,
            split_tab_id: None,
            split_right_focused: false,
            split_ratio: 0.5,
            split_anim_from: 0.5,
            split_anim_to: 0.5,
            split_anim_start: None,
            split_anim_dur_ms: 0.0,
            split_dragging: false,
            zoom_pct: 100,
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn apply_account_switch(
    new_acc_id: &str,
    current_acc_id: &mut String,
    bw: &mut BrowserWindow,
    wid: WindowId,
    web_contexts: &mut HashMap<String, WebContext>,
    cfg: &Arc<Mutex<KiroConfig>>,
    userscripts: &mut String,
    next_tab_id: &mut u64,
    proxy: &EventLoopProxy<UserEvent>,
) {
    *current_acc_id = new_acc_id.to_string();
    let new_cfg = load_config_for(new_acc_id);
    let (start_priv, start_url) = {
        let mut guard = cfg.lock().unwrap();
        *guard = new_cfg;
        let h_url = resolve_home_url(&guard);
        (bw.is_private || guard.private_by_default, h_url)
    };
    *userscripts = load_userscripts();
    bw.tabs.clear();
    bw.tabs_meta.clear();
    bw.split_tab_id = None;
    let tid = *next_tab_id;
    *next_tab_id += 1;
    let web_ctx = web_contexts
        .entry(current_acc_id.clone())
        .or_insert_with(|| WebContext::new(Some(webkit_data_dir(current_acc_id))));
    let wv = create_tab_webview(
        &bw.window,
        wid,
        web_ctx,
        tid,
        &start_url,
        start_priv,
        bw.win_w,
        bw.win_h,
        cfg,
        userscripts,
        proxy.clone(),
    );
    bw.tabs.insert(tid, wv);
    bw.tabs_meta.push(TabInfo {
        id: tid,
        title: title_from_url(&start_url),
        url: start_url,
        private: start_priv,
        playing_audio: false,
        muted: false,
        sleeping: false,
        last_active_secs: now_secs(),
    });
    bw.active_tab_id = tid;
    bw.chrome_overlay = false;
    let guard = cfg.lock().unwrap();
    apply_window_bounds(bw, &guard);
    let _ = bw.chrome_webview.load_url("kiro://chrome");
    sync_chrome_ui_bw(bw, &guard);
}

fn main() {
    let mut current_acc_id = active_account_id();
    let initial_cfg = load_config_for(&current_acc_id);
    let mut web_contexts: HashMap<String, WebContext> = HashMap::new();
    let cfg = Arc::new(Mutex::new(initial_cfg));
    let mut userscripts = load_userscripts();

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    {
        let proxy_eff = proxy.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(12));
            if proxy_eff.send_event(UserEvent::EfficiencyTick).is_err() {
                break;
            }
        });
    }

    let mut next_tab_id: u64 = 1;
    let mut next_win_num: u64 = 1;
    let mut windows: HashMap<WindowId, BrowserWindow> = HashMap::new();
    let (main_wid, main_bw) = spawn_browser_window(
        &event_loop,
        &current_acc_id,
        &mut web_contexts,
        &cfg,
        &userscripts,
        &mut next_tab_id,
        &mut next_win_num,
        false,
        None,
        &proxy,
    );
    windows.insert(main_wid, main_bw);

    event_loop.run(move |event, elwt, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                windows.remove(&window_id);
                if windows.is_empty() {
                    *control_flow = ControlFlow::Exit;
                } else {
                    broadcast_other_windows(&windows);
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                if let Some(bw) = windows.get_mut(&window_id) {
                    let sf = bw.window.scale_factor();
                    bw.win_w = new_size.width as f64 / sf;
                    bw.win_h = new_size.height as f64 / sf;
                    let guard = cfg.lock().unwrap();
                    apply_window_bounds(bw, &guard);
                }
            }
            Event::UserEvent(UserEvent::PageNavigated(wid, tid, loaded_url, title)) => {
                if let Some(bw) = windows.get_mut(&wid) {
                    if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == tid) {
                        meta.url = loaded_url;
                        meta.title = title;
                    }
                    let is_muted = bw
                        .tabs_meta
                        .iter()
                        .find(|t| t.id == tid)
                        .is_some_and(|t| t.muted);
                    if let Some(wv) = bw.tabs.get(&tid) {
                        if bw.zoom_pct != 100 {
                            let _ = wv.evaluate_script(&format!(
                                "document.documentElement.style.zoom='{}%';",
                                bw.zoom_pct
                            ));
                        }
                        if is_muted {
                            let _ = wv.evaluate_script("if(window.__kiroSetMuted) window.__kiroSetMuted(true);");
                        }
                    }
                    let guard = cfg.lock().unwrap();
                    if let Some(wv) = bw.tabs.get(&tid) {
                        let _ = wv.evaluate_script(&format!(
                            "if(window.__kiroSetInvertScroll) window.__kiroSetInvertScroll({});if(window.__kiroSetTrackpadGestures) window.__kiroSetTrackpadGestures({});if(window.__kiroSetScrollHaptics) window.__kiroSetScrollHaptics({}, {});if(window.__kiroApplyHdr) window.__kiroApplyHdr({});",
                            guard.invert_scroll,
                            guard.trackpad_gestures,
                            cfg!(target_os = "macos") && guard.scroll_haptics_enabled,
                            guard.scroll_haptics_step.clamp(20, 200),
                            guard.hdr_preferred
                        ));
                    }
                    sync_chrome_ui_bw(bw, &guard);
                }
            }
            Event::UserEvent(UserEvent::TabAudioChanged(wid, tid, playing)) => {
                if let Some(bw) = windows.get_mut(&wid) {
                    let mut changed = false;
                    if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == tid) {
                        if meta.playing_audio != playing {
                            meta.playing_audio = playing;
                            changed = true;
                        }
                    }
                    if changed {
                        let guard = cfg.lock().unwrap();
                        sync_chrome_ui_bw(bw, &guard);
                    }
                }
            }
            Event::UserEvent(UserEvent::TitleUpdated(wid, tid, title)) => {
                if let Some(bw) = windows.get_mut(&wid) {
                    let trimmed = title.trim();
                    if !trimmed.is_empty() {
                        let mut changed = false;
                        if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == tid) {
                            if meta.title != trimmed {
                                meta.title = trimmed.to_string();
                                changed = true;
                            }
                        }
                        if changed {
                            let guard = cfg.lock().unwrap();
                            sync_chrome_ui_bw(bw, &guard);
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::FocusTab(wid, target_id)) => {
                if let Some(bw) = windows.get_mut(&wid) {
                    if bw.split_tab_id == Some(target_id) && target_id != bw.active_tab_id {
                        bw.split_tab_id = Some(bw.active_tab_id);
                        bw.active_tab_id = target_id;
                        bw.split_right_focused = !bw.split_right_focused;
                        let guard = cfg.lock().unwrap();
                        sync_chrome_ui_bw(bw, &guard);
                    }
                }
            }
            Event::UserEvent(UserEvent::OpenNewTab(wid, url, priv_mode)) => {
                if let Some(bw) = windows.get_mut(&wid) {
                    if url != "kiro://newtab"
                        && bw.tabs_meta.iter().any(|t| t.id == bw.active_tab_id && t.url == url)
                    {
                        return;
                    }
                    let tid = next_tab_id;
                    next_tab_id += 1;
                    let eff_priv = priv_mode || bw.is_private;
                    let ctx_key = if eff_priv {
                        format!("{}-private", current_acc_id)
                    } else {
                        current_acc_id.clone()
                    };
                    let web_ctx = web_contexts
                        .entry(ctx_key)
                        .or_insert_with(|| WebContext::new(Some(webkit_data_dir(&current_acc_id))));
                    let wv = create_tab_webview(
                        &bw.window,
                        wid,
                        web_ctx,
                        tid,
                        &url,
                        eff_priv,
                        bw.win_w,
                        bw.win_h,
                        &cfg,
                        &userscripts,
                        proxy.clone(),
                    );
                    bw.tabs.insert(tid, wv);
                    bw.tabs_meta.push(TabInfo {
                        id: tid,
                        title: title_from_url(&url),
                        url,
                        private: eff_priv,
                        playing_audio: false,
                        muted: false,
                        sleeping: false,
                        last_active_secs: now_secs(),
                    });
                    bw.active_tab_id = tid;
                    let guard = cfg.lock().unwrap();
                    apply_window_bounds(bw, &guard);
                    sync_chrome_ui_bw(bw, &guard);
                }
            }
            Event::UserEvent(UserEvent::DownloadPrompt(wid, url, filename)) => {
                if let Some(bw) = windows.get(&wid) {
                    let payload = serde_json::json!({ "url": url, "filename": filename });
                    let js = format!("if(window.promptDownload) window.promptDownload({});", payload);
                    let _ = bw.chrome_webview.evaluate_script(&js);
                }
            }
            Event::UserEvent(UserEvent::EfficiencyTick) => {
                let (eff_mode, auto_sleep) = {
                    let guard = cfg.lock().unwrap();
                    (guard.efficiency_mode.clone(), guard.auto_sleep_tabs)
                };
                let mut total_awake = 0usize;
                let mut total_sleep = 0usize;
                for bw in windows.values() {
                    for t in &bw.tabs_meta {
                        if t.sleeping { total_sleep += 1; } else { total_awake += 1; }
                    }
                }
                let stats = efficiency::sample_live_stats(&eff_mode, auto_sleep, total_awake, total_sleep);
                let mut slept_any = false;
                if auto_sleep && stats.sleep_timeout_secs > 0 {
                    for bw in windows.values_mut() {
                        if sleep_idle_tabs_in_bw(bw, stats.sleep_timeout_secs, false) > 0 {
                            slept_any = true;
                        }
                    }
                }
                let guard = cfg.lock().unwrap();
                if slept_any {
                    for bw in windows.values() {
                        sync_chrome_ui_bw(bw, &guard);
                    }
                }
                broadcast_efficiency_stats(&windows, &guard);
            }
            Event::UserEvent(UserEvent::HapticPulse(pat)) => {
                let _ = trigger_macos_haptic(&pat);
            }
            Event::UserEvent(UserEvent::SplitAnimTick(wid)) => {
                if let Some(bw) = windows.get_mut(&wid) {
                    if let Some(start) = bw.split_anim_start {
                        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                        let dur = bw.split_anim_dur_ms.max(1.0);
                        let t = (elapsed_ms / dur).clamp(0.0, 1.0);
                        let ease = 1.0 - (1.0 - t).powi(3); // smooth ease-out cubic
                        bw.split_ratio = bw.split_anim_from + (bw.split_anim_to - bw.split_anim_from) * ease;
                        if t >= 1.0 {
                            bw.split_ratio = bw.split_anim_to;
                            bw.split_anim_start = None;
                        }
                        let guard = cfg.lock().unwrap();
                        apply_window_bounds(bw, &guard);
                    }
                }
            }
            Event::UserEvent(UserEvent::DownloadUpdated(wid)) => {
                if let Some(bw) = windows.get(&wid) {
                    let guard = cfg.lock().unwrap();
                    sync_chrome_ui_bw(bw, &guard);
                }
            }
            Event::UserEvent(UserEvent::Ipc(wid, raw)) => {
                if let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) {
                    match msg.cmd.as_str() {
                        "new_window" => {
                            let (n_wid, n_bw) = spawn_browser_window(
                                elwt,
                                &current_acc_id,
                                &mut web_contexts,
                                &cfg,
                                &userscripts,
                                &mut next_tab_id,
                                &mut next_win_num,
                                false,
                                None,
                                &proxy,
                            );
                            windows.insert(n_wid, n_bw);
                            broadcast_other_windows(&windows);
                        }
                        "new_private_window" | "new_private_tab" => {
                            let (p_wid, p_bw) = spawn_browser_window(
                                elwt,
                                &current_acc_id,
                                &mut web_contexts,
                                &cfg,
                                &userscripts,
                                &mut next_tab_id,
                                &mut next_win_num,
                                true,
                                None,
                                &proxy,
                            );
                            windows.insert(p_wid, p_bw);
                            broadcast_other_windows(&windows);
                        }
                        "chrome_ready" => {
                            if let Some(bw) = windows.get(&wid) {
                                let guard = cfg.lock().unwrap();
                                sync_chrome_ui_bw(bw, &guard);
                            }
                            broadcast_other_windows(&windows);
                        }
                        "new_tab" => {
                            let (is_priv, h_url) = {
                                let guard = cfg.lock().unwrap();
                                (guard.private_by_default, resolve_home_url(&guard))
                            };
                            let _ = proxy.send_event(UserEvent::OpenNewTab(wid, h_url, is_priv));
                        }
                        "open_settings" => {
                            let _ = proxy.send_event(UserEvent::OpenNewTab(
                                wid,
                                "kiro://settings".to_string(),
                                false,
                            ));
                        }
                        "open_settings_section" => {
                            let sec = msg.url.unwrap_or_default();
                            let target = if sec.trim().is_empty() {
                                "kiro://settings".to_string()
                            } else {
                                format!("kiro://settings#{}", sec.trim().trim_start_matches('#'))
                            };
                            let _ = proxy.send_event(UserEvent::OpenNewTab(wid, target, false));
                        }
                        "open_history" => {
                            let _ = proxy.send_event(UserEvent::OpenNewTab(
                                wid,
                                "kiro://history".to_string(),
                                false,
                            ));
                        }
                        "open_url_new_tab" => {
                            if let Some(raw_url) = msg.url {
                                let (target_url, is_priv) = {
                                    let guard = cfg.lock().unwrap();
                                    (normalize_url(&raw_url, &guard), guard.private_by_default)
                                };
                                let _ = proxy.send_event(UserEvent::OpenNewTab(wid, target_url, is_priv));
                            }
                        }
                        "clear_history" => {
                            clear_history();
                            if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, "Browsing history cleared.", false);
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("if(window.onPrivacyResult) window.onPrivacyResult('Browsing history cleared.');");
                                }
                            }
                        }
                        "clear_cookies" | "clear_all_data" => {
                            if msg.cmd == "clear_all_data" {
                                clear_history();
                            }
                            let clear_js = "(function(){try{localStorage.clear();sessionStorage.clear();}catch(e){}try{document.cookie.split(';').forEach(function(c){document.cookie=c.replace(/^ +/,'').replace(/=.*/,'=;expires='+new Date().toUTCString()+';path=/');});}catch(e){}})();";
                            for bw in windows.values() {
                                for wv in bw.tabs.values() {
                                    let _ = wv.evaluate_script(clear_js);
                                }
                            }
                            let data_dir = webkit_data_dir(&current_acc_id);
                            let _ = std::fs::remove_dir_all(&data_dir);
                            let _ = std::fs::create_dir_all(&data_dir);
                            let label = if msg.cmd == "clear_all_data" {
                                "Cleared history, cookies, and site storage."
                            } else {
                                "Cleared cookies and site storage (restart Kiro for full cache wipe)."
                            };
                            if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, label, false);
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let j = serde_json::to_string(label).unwrap_or_else(|_| "\"\"".to_string());
                                    let _ = wv.evaluate_script(&format!("if(window.onPrivacyResult) window.onPrivacyResult({});", j));
                                }
                            }
                        }
                        "test_downloader" => {
                            let prog = {
                                let guard = cfg.lock().unwrap();
                                guard.download_program.trim().to_string()
                            };
                            let msg_txt = if prog.is_empty() {
                                "No custom download program set — Kiro will save to ~/Downloads.".to_string()
                            } else {
                                #[cfg(target_os = "macos")]
                                let ok = {
                                    if !prog.contains('/') || prog.ends_with(".app") {
                                        Command::new("open").arg("-Ra").arg(&prog).status().map(|s| s.success()).unwrap_or(false)
                                    } else {
                                        PathBuf::from(&prog).exists()
                                    }
                                };
                                #[cfg(not(target_os = "macos"))]
                                let ok = PathBuf::from(&prog).exists() || Command::new(&prog).arg("--version").output().is_ok();
                                if ok {
                                    format!("Connected: '{}' is installed and ready to receive downloads.", prog)
                                } else {
                                    format!("Could not find '{}'. Check the app name or full path.", prog)
                                }
                            };
                            if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, &msg_txt, msg_txt.starts_with("Could not"));
                            }
                        }
                        "test_password_manager" => {
                            let (pm, db_path, custom_cmd) = {
                                let guard = cfg.lock().unwrap();
                                (
                                    guard.password_manager.clone(),
                                    guard.keepassxc_db_path.clone(),
                                    guard.custom_pw_cmd.clone(),
                                )
                            };
                            let (text, is_err) = match pm.as_str() {
                                "keepassxc" => {
                                    match passwords::find_keepassxc_cli() {
                                        Some(cli) => {
                                            let trimmed = db_path.trim();
                                            let expanded = if let Some(rest) = trimmed.strip_prefix("~/") {
                                                config::user_home_dir().join(rest)
                                            } else {
                                                PathBuf::from(trimmed)
                                            };
                                            if trimmed.is_empty() {
                                                (format!("KeePassXC CLI found at {}. Enter your .kdbx database path above.", cli), true)
                                            } else if expanded.exists() {
                                                (format!("KeePassXC ready! Found CLI and database: {}", expanded.display()), false)
                                            } else {
                                                (format!("KeePassXC CLI found, but database file does not exist: {}", expanded.display()), true)
                                            }
                                        }
                                        None => ("KeePassXC CLI not found. Install KeePassXC on this computer first.".to_string(), true),
                                    }
                                }
                                "custom" => {
                                    let bin = custom_cmd.split_whitespace().next().unwrap_or("");
                                    if bin.is_empty() {
                                        ("Enter a custom command (e.g. pass show {domain}) first.".to_string(), true)
                                    } else if Command::new(bin).arg("--version").output().is_ok() || PathBuf::from(bin).exists() {
                                        (format!("Custom command '{}' is installed and reachable!", bin), false)
                                    } else {
                                        (format!("Could not find '{}'. Make sure it is installed and in your PATH.", bin), true)
                                    }
                                }
                                _ => {
                                    #[cfg(target_os = "macos")]
                                    {
                                        let ok = Command::new("security").arg("list-keychains").output().map(|o| o.status.success()).unwrap_or(false);
                                        if ok {
                                            ("macOS Keychain is connected and ready for autofill.".to_string(), false)
                                        } else {
                                            ("Could not access macOS Keychain. Check System Settings permissions.".to_string(), true)
                                        }
                                    }
                                    #[cfg(target_os = "linux")]
                                    {
                                        let ok = Command::new("secret-tool").arg("--help").output().is_ok();
                                        if ok {
                                            ("Linux Secret Service (secret-tool) is ready!".to_string(), false)
                                        } else {
                                            ("Install libsecret-tools or enable KeePassXC Secret Service integration.".to_string(), true)
                                        }
                                    }
                                    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
                                    {
                                        ("On Windows, switch Password Manager to KeePassXC (.kdbx).".to_string(), true)
                                    }
                                }
                            };
                            if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, &text, is_err);
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let j = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".to_string());
                                    let _ = wv.evaluate_script(&format!("if(window.onKeychainResult) window.onKeychainResult({});", j));
                                }
                            }
                        }
                        "sleep_idle_tabs" => {
                            let mut count = 0usize;
                            for bw in windows.values_mut() {
                                count += sleep_idle_tabs_in_bw(bw, 0, true);
                            }
                            let guard = cfg.lock().unwrap();
                            for bw in windows.values() {
                                sync_chrome_ui_bw(bw, &guard);
                            }
                            broadcast_efficiency_stats(&windows, &guard);
                            if let Some(bw) = windows.get(&wid) {
                                let msg_txt = if count == 0 {
                                    "No idle background tabs to sleep.".to_string()
                                } else {
                                    format!("Slept {} idle tab{} to save RAM & battery.", count, if count == 1 { "" } else { "s" })
                                };
                                show_chrome_toast(bw, &msg_txt, false);
                            }
                        }
                        "request_efficiency_stats" => {
                            let guard = cfg.lock().unwrap();
                            broadcast_efficiency_stats(&windows, &guard);
                        }
                        "toggle_split" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                if bw.split_tab_id.is_some() {
                                    bw.split_tab_id = None;
                                    bw.split_right_focused = false;
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard);
                                } else if bw.tabs_meta.len() >= 2 {
                                    let pos = bw
                                        .tabs_meta
                                        .iter()
                                        .position(|t| t.id == bw.active_tab_id)
                                        .unwrap_or(0);
                                    let next_idx = (pos + 1) % bw.tabs_meta.len();
                                    bw.split_tab_id = Some(bw.tabs_meta[next_idx].id);
                                    bw.split_right_focused = false;
                                    align_split_tab_order(bw);
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard);
                                } else {
                                    let (eff_priv, h_url) = {
                                        let guard = cfg.lock().unwrap();
                                        (bw.is_private || guard.private_by_default, resolve_home_url(&guard))
                                    };
                                    let tid = next_tab_id;
                                    next_tab_id += 1;
                                    let ctx_key = if eff_priv {
                                        format!("{}-private", current_acc_id)
                                    } else {
                                        current_acc_id.clone()
                                    };
                                    let web_ctx = web_contexts
                                        .entry(ctx_key)
                                        .or_insert_with(|| WebContext::new(Some(webkit_data_dir(&current_acc_id))));
                                    let wv = create_tab_webview(
                                        &bw.window,
                                        wid,
                                        web_ctx,
                                        tid,
                                        &h_url,
                                        eff_priv,
                                        bw.win_w,
                                        bw.win_h,
                                        &cfg,
                                        &userscripts,
                                        proxy.clone(),
                                    );
                                    bw.tabs.insert(tid, wv);
                                    bw.tabs_meta.push(TabInfo {
                                        id: tid,
                                        title: title_from_url(&h_url),
                                        url: h_url,
                                        private: eff_priv,
                                        playing_audio: false,
                                        muted: false,
                                        sleeping: false,
                                        last_active_secs: now_secs(),
                                    });
                                    bw.split_tab_id = Some(tid);
                                    bw.split_right_focused = false;
                                    align_split_tab_order(bw);
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "swap_split_focus" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                if let Some(sid) = bw.split_tab_id {
                                    bw.split_tab_id = Some(bw.active_tab_id);
                                    bw.active_tab_id = sid;
                                    bw.split_right_focused = !bw.split_right_focused;
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "split_with_tab" => {
                            if let (Some(bw), Some(target_id)) = (windows.get_mut(&wid), msg.id) {
                                if bw.tabs_meta.iter().any(|t| t.id == target_id) && target_id != bw.active_tab_id {
                                    wake_tab_if_sleeping(bw, wid, target_id, &current_acc_id, &mut web_contexts, &cfg, &userscripts, &proxy);
                                    bw.split_tab_id = Some(target_id);
                                    bw.split_right_focused = false;
                                    align_split_tab_order(bw);
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "stop_split" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.split_tab_id = None;
                                bw.split_right_focused = false;
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                                sync_chrome_ui_bw(bw, &guard);
                            }
                        }
                        "remove_from_split" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                if let Some(partner_id) = bw.split_tab_id {
                                    if msg.id == Some(bw.active_tab_id) {
                                        bw.active_tab_id = partner_id;
                                    }
                                    bw.split_tab_id = None;
                                    bw.split_right_focused = false;
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "swap_split_sides" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                if bw.split_tab_id.is_some() {
                                    let from_r = bw.split_ratio;
                                    let to_r = (1.0 - from_r).clamp(0.2, 0.8);
                                    bw.split_right_focused = !bw.split_right_focused;
                                    align_split_tab_order(bw);
                                    let guard = cfg.lock().unwrap();
                                    start_split_anim(bw, wid, from_r, to_r, guard.animation_speed, &proxy);
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "split_new_tab" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                let (eff_priv, h_url) = {
                                    let guard = cfg.lock().unwrap();
                                    (bw.is_private || guard.private_by_default, resolve_home_url(&guard))
                                };
                                let tid = next_tab_id;
                                next_tab_id += 1;
                                let ctx_key = if eff_priv {
                                    format!("{}-private", current_acc_id)
                                } else {
                                    current_acc_id.clone()
                                };
                                let web_ctx = web_contexts
                                    .entry(ctx_key)
                                    .or_insert_with(|| WebContext::new(Some(webkit_data_dir(&current_acc_id))));
                                let wv = create_tab_webview(
                                    &bw.window,
                                    wid,
                                    web_ctx,
                                    tid,
                                    &h_url,
                                    eff_priv,
                                    bw.win_w,
                                    bw.win_h,
                                    &cfg,
                                    &userscripts,
                                    proxy.clone(),
                                );
                                bw.tabs.insert(tid, wv);
                                bw.tabs_meta.push(TabInfo {
                                    id: tid,
                                    title: title_from_url(&h_url),
                                    url: h_url,
                                    private: eff_priv,
                                    playing_audio: false,
                                    muted: false,
                                    sleeping: false,
                                    last_active_secs: now_secs(),
                                });
                                bw.split_tab_id = Some(tid);
                                bw.split_right_focused = false;
                                align_split_tab_order(bw);
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                                sync_chrome_ui_bw(bw, &guard);
                            }
                        }
                        "split_drag_start" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.split_anim_start = None;
                                bw.split_dragging = true;
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                            }
                        }
                        "split_drag_move" => {
                            if let (Some(bw), Some(r_str)) = (windows.get_mut(&wid), msg.url) {
                                if let Ok(r) = r_str.parse::<f64>() {
                                    bw.split_ratio = r.clamp(0.2, 0.8);
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                }
                            }
                        }
                        "split_drag_end" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.split_dragging = false;
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                            }
                        }
                        "split_reset_ratio" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                let from_r = bw.split_ratio;
                                let guard = cfg.lock().unwrap();
                                start_split_anim(bw, wid, from_r, 0.5, guard.animation_speed, &proxy);
                                apply_window_bounds(bw, &guard);
                            }
                        }
                        "reorder_tab" => {
                            if let (Some(bw), Some(tab_id), Some(idx_str)) =
                                (windows.get_mut(&wid), msg.id, msg.url)
                            {
                                if let Ok(target_idx) = idx_str.parse::<usize>() {
                                    if let Some(cur_idx) =
                                        bw.tabs_meta.iter().position(|t| t.id == tab_id)
                                    {
                                        let clamped = target_idx.min(bw.tabs_meta.len() - 1);
                                        if cur_idx != clamped {
                                            let item = bw.tabs_meta.remove(cur_idx);
                                            bw.tabs_meta.insert(clamped, item);
                                            let guard = cfg.lock().unwrap();
                                            if let Some(sid) = bw.split_tab_id {
                                                if let (Some(active_pos), Some(split_pos)) = (
                                                    bw.tabs_meta.iter().position(|t| t.id == bw.active_tab_id),
                                                    bw.tabs_meta.iter().position(|t| t.id == sid),
                                                ) {
                                                    let should_right = active_pos > split_pos;
                                                    if bw.split_right_focused != should_right {
                                                        let from_r = bw.split_ratio;
                                                        let to_r = (1.0 - from_r).clamp(0.2, 0.8);
                                                        bw.split_right_focused = should_right;
                                                        start_split_anim(bw, wid, from_r, to_r, guard.animation_speed, &proxy);
                                                        apply_window_bounds(bw, &guard);
                                                    }
                                                }
                                            }
                                            sync_chrome_ui_bw(bw, &guard);
                                        }
                                    }
                                }
                            }
                        }
                        "detach_tab" => {
                            if let Some(tab_id) = msg.id {
                                let detached_info = if let Some(bw) = windows.get_mut(&wid) {
                                    if bw.tabs_meta.len() > 1 {
                                        if let Some(pos) =
                                            bw.tabs_meta.iter().position(|t| t.id == tab_id)
                                        {
                                            let info = bw.tabs_meta.remove(pos);
                                            bw.tabs.remove(&tab_id);
                                            if bw.split_tab_id == Some(tab_id) {
                                                bw.split_tab_id = None;
                                            }
                                            if bw.active_tab_id == tab_id {
                                                if let Some(first) = bw.tabs_meta.first() {
                                                    bw.active_tab_id = first.id;
                                                }
                                            }
                                            let guard = cfg.lock().unwrap();
                                            apply_window_bounds(bw, &guard);
                                            sync_chrome_ui_bw(bw, &guard);
                                            Some((info.url, info.private))
                                        } else {
                                            None
                                        }
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                };
                                if let Some((url, is_priv)) = detached_info {
                                    let (new_wid, new_bw) = spawn_browser_window(
                                        elwt,
                                        &current_acc_id,
                                        &mut web_contexts,
                                        &cfg,
                                        &userscripts,
                                        &mut next_tab_id,
                                        &mut next_win_num,
                                        is_priv,
                                        Some(url),
                                        &proxy,
                                    );
                                    windows.insert(new_wid, new_bw);
                                    broadcast_other_windows(&windows);
                                }
                            }
                        }
                        "move_tab_to_window" => {
                            if let (Some(tab_id), Some(target_num_str)) = (msg.id, msg.url) {
                                if let Ok(target_num) = target_num_str.parse::<u64>() {
                                    let target_wid = windows
                                        .iter()
                                        .find(|(&w, bw)| w != wid && bw.win_num == target_num)
                                        .map(|(&w, _)| w);
                                    if let Some(t_wid) = target_wid {
                                        let mut close_src = false;
                                        let moved_info = if let Some(src_bw) = windows.get_mut(&wid) {
                                            if let Some(pos) = src_bw.tabs_meta.iter().position(|t| t.id == tab_id) {
                                                let info = src_bw.tabs_meta.remove(pos);
                                                src_bw.tabs.remove(&tab_id);
                                                if src_bw.split_tab_id == Some(tab_id) {
                                                    src_bw.split_tab_id = None;
                                                }
                                                if src_bw.tabs_meta.is_empty() {
                                                    close_src = true;
                                                } else {
                                                    if src_bw.active_tab_id == tab_id {
                                                        if let Some(first) = src_bw.tabs_meta.first() {
                                                            src_bw.active_tab_id = first.id;
                                                        }
                                                    }
                                                    let guard = cfg.lock().unwrap();
                                                    apply_window_bounds(src_bw, &guard);
                                                    sync_chrome_ui_bw(src_bw, &guard);
                                                }
                                                Some((info.url, info.private))
                                            } else {
                                                None
                                            }
                                        } else {
                                            None
                                        };
                                        if let Some((url, is_priv)) = moved_info {
                                            if close_src {
                                                windows.remove(&wid);
                                            }
                                            if let Some(dst_bw) = windows.get_mut(&t_wid) {
                                                let new_tid = next_tab_id;
                                                next_tab_id += 1;
                                                let eff_priv = is_priv || dst_bw.is_private;
                                                let ctx_key = if eff_priv {
                                                    format!("{}-private", current_acc_id)
                                                } else {
                                                    current_acc_id.clone()
                                                };
                                                let web_ctx = web_contexts
                                                    .entry(ctx_key)
                                                    .or_insert_with(|| WebContext::new(Some(webkit_data_dir(&current_acc_id))));
                                                let wv = create_tab_webview(
                                                    &dst_bw.window,
                                                    t_wid,
                                                    web_ctx,
                                                    new_tid,
                                                    &url,
                                                    eff_priv,
                                                    dst_bw.win_w,
                                                    dst_bw.win_h,
                                                    &cfg,
                                                    &userscripts,
                                                    proxy.clone(),
                                                );
                                                dst_bw.tabs.insert(new_tid, wv);
                                                dst_bw.tabs_meta.push(TabInfo {
                                                    id: new_tid,
                                                    title: title_from_url(&url),
                                                    url,
                                                    private: eff_priv,
                                                    playing_audio: false,
                                                    muted: false,
                                                    sleeping: false,
                                                    last_active_secs: now_secs(),
                                                });
                                                dst_bw.active_tab_id = new_tid;
                                                let guard = cfg.lock().unwrap();
                                                apply_window_bounds(dst_bw, &guard);
                                                sync_chrome_ui_bw(dst_bw, &guard);
                                            }
                                            broadcast_other_windows(&windows);
                                        }
                                    }
                                }
                            }
                        }
                        "set_zoom_label" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                if let Some(v) = msg.id {
                                    bw.zoom_pct = (v as i32).clamp(50, 300);
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "zoom_in" | "zoom_out" | "zoom_reset" | "set_zoom" => {
                            if msg.cmd == "zoom_reset" {
                                let (en, pat) = {
                                    let guard = cfg.lock().unwrap();
                                    (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone())
                                };
                                if en { let _ = trigger_macos_haptic(&pat); }
                            }
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.zoom_pct = match msg.cmd.as_str() {
                                    "zoom_in" => (bw.zoom_pct + 10).min(300),
                                    "zoom_out" => (bw.zoom_pct - 10).max(50),
                                    "set_zoom" => msg.id.map(|v| (v as i32).clamp(50, 300)).unwrap_or(100),
                                    _ => 100,
                                };
                                let js = format!(
                                    "if(window.__kiroSetZoomScale) window.__kiroSetZoomScale({}); else document.documentElement.style.zoom='{}%';",
                                    bw.zoom_pct, bw.zoom_pct
                                );
                                for wv in bw.tabs.values() {
                                    let _ = wv.evaluate_script(&js);
                                }
                                let guard = cfg.lock().unwrap();
                                sync_chrome_ui_bw(bw, &guard);
                            }
                        }
                        "toggle_tab_mute" => {
                            if let (Some(bw), Some(target_id)) = (windows.get_mut(&wid), msg.id) {
                                let mut new_muted = None;
                                if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == target_id) {
                                    meta.muted = !meta.muted;
                                    new_muted = Some(meta.muted);
                                }
                                if let Some(m) = new_muted {
                                    if let Some(wv) = bw.tabs.get(&target_id) {
                                        let _ = wv.evaluate_script(&format!(
                                            "if(window.__kiroSetMuted) window.__kiroSetMuted({});",
                                            m
                                        ));
                                    }
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "switch_tab" => {
                            if let (Some(bw), Some(target_id)) = (windows.get_mut(&wid), msg.id) {
                                if bw.tabs_meta.iter().any(|t| t.id == target_id) && target_id != bw.active_tab_id {
                                    let prev_id = bw.active_tab_id;
                                    if let Some(m) = bw.tabs_meta.iter_mut().find(|t| t.id == prev_id) {
                                        m.last_active_secs = now_secs();
                                    }
                                    wake_tab_if_sleeping(bw, wid, target_id, &current_acc_id, &mut web_contexts, &cfg, &userscripts, &proxy);
                                    let was_split_partner = bw.split_tab_id == Some(target_id);
                                    if was_split_partner {
                                        bw.split_tab_id = Some(bw.active_tab_id);
                                        bw.split_right_focused = !bw.split_right_focused;
                                    }
                                    bw.active_tab_id = target_id;
                                    if let Some(m) = bw.tabs_meta.iter_mut().find(|t| t.id == target_id) {
                                        m.last_active_secs = now_secs();
                                    }
                                    let guard = cfg.lock().unwrap();
                                    if !was_split_partner {
                                        apply_window_bounds(bw, &guard);
                                    }
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "close_tab" | "close_active_tab" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                let target_id = if msg.cmd == "close_active_tab" {
                                    bw.active_tab_id
                                } else {
                                    msg.id.unwrap_or(bw.active_tab_id)
                                };
                                if bw.tabs_meta.len() > 1 {
                                    bw.tabs.remove(&target_id);
                                    bw.tabs_meta.retain(|t| t.id != target_id);
                                    if bw.split_tab_id == Some(target_id) {
                                        bw.split_tab_id = None;
                                    }
                                    if bw.active_tab_id == target_id {
                                        if let Some(first) = bw.tabs_meta.first() {
                                            bw.active_tab_id = first.id;
                                        }
                                    }
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "focus_url" => {
                            if let Some(bw) = windows.get(&wid) {
                                let _ = bw.chrome_webview.evaluate_script("if(window.focusUrlBar) window.focusUrlBar();");
                            }
                        }
                        "navigate" => {
                            if let (Some(bw), Some(raw_url)) = (windows.get_mut(&wid), msg.url) {
                                let target_url = {
                                    let guard = cfg.lock().unwrap();
                                    normalize_url(&raw_url, &guard)
                                };
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.load_url(&target_url);
                                }
                                if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == bw.active_tab_id) {
                                    meta.url = target_url.clone();
                                    meta.title = title_from_url(&target_url);
                                }
                                let guard = cfg.lock().unwrap();
                                sync_chrome_ui_bw(bw, &guard);
                            }
                        }
                        "go_back" => {
                            let (en, pat) = {
                                let guard = cfg.lock().unwrap();
                                (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone())
                            };
                            if en { let _ = trigger_macos_haptic(&pat); }
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("history.back()");
                                }
                            }
                        }
                        "go_forward" => {
                            let (en, pat) = {
                                let guard = cfg.lock().unwrap();
                                (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone())
                            };
                            if en { let _ = trigger_macos_haptic(&pat); }
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("history.forward()");
                                }
                            }
                        }
                        "reload" => {
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("location.reload()");
                                }
                            }
                        }
                        "set_chrome_overlay" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.chrome_overlay = msg.id == Some(1);
                                let r = if bw.chrome_overlay {
                                    Rect {
                                        position: Position::Logical(LogicalPosition::new(0.0, 0.0)),
                                        size: Size::Logical(WryLogicalSize::new(bw.win_w, bw.win_h)),
                                    }
                                } else {
                                    let guard = cfg.lock().unwrap();
                                    chrome_rect(bw.win_w, bw.win_h, &guard)
                                };
                                let _ = bw.chrome_webview.set_bounds(r);
                                set_webview_transparent(&bw.chrome_webview);
                                raise_chrome_webview(&bw.chrome_webview);
                            }
                        }
                        "create_folder" => {
                            if let Some(title) = msg.title {
                                let trimmed = title.trim().to_string();
                                if !trimmed.is_empty() {
                                    let mut guard = cfg.lock().unwrap();
                                    guard.bookmarks.push(Bookmark {
                                        id: new_bm_id(),
                                        title: trimmed,
                                        url: String::new(),
                                        is_folder: true,
                                        parent_id: None,
                                        pinned: true,
                                        emoji: String::new(),
                                    });
                                    save_config(&guard);
                                    for bw in windows.values() {
                                        sync_chrome_ui_bw(bw, &guard);
                                    }
                                }
                            }
                        }
                        "add_bookmark" => {
                            if let (Some(title), Some(url)) = (msg.title, msg.url) {
                                let parent_id = msg.core.filter(|s| !s.is_empty());
                                let mut guard = cfg.lock().unwrap();
                                if !guard.bookmarks.iter().any(|b| !b.is_folder && b.url == url) {
                                    guard.bookmarks.push(Bookmark {
                                        id: new_bm_id(),
                                        title,
                                        url,
                                        is_folder: false,
                                        parent_id,
                                        pinned: true,
                                        emoji: msg.emoji.unwrap_or_else(|| "🔖".to_string()),
                                    });
                                    save_config(&guard);
                                }
                                for bw in windows.values() {
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "rename_bookmark_item" => {
                            if let (Some(target_id), Some(new_title)) = (msg.core, msg.title) {
                                let trimmed = new_title.trim().to_string();
                                if !trimmed.is_empty() {
                                    let mut guard = cfg.lock().unwrap();
                                    if let Some(item) = guard.bookmarks.iter_mut().find(|b| b.id == target_id) {
                                        item.title = trimmed;
                                        if let Some(em) = msg.emoji {
                                            if !item.is_folder {
                                                item.emoji = em;
                                            }
                                        }
                                        save_config(&guard);
                                    }
                                    for bw in windows.values() {
                                        sync_chrome_ui_bw(bw, &guard);
                                    }
                                }
                            }
                        }
                        "move_bookmark_item" => {
                            if let Some(target_id) = msg.core {
                                let new_parent = msg.url.filter(|s| !s.is_empty());
                                let mut guard = cfg.lock().unwrap();
                                if let Some(item) = guard.bookmarks.iter_mut().find(|b| b.id == target_id && !b.is_folder) {
                                    item.parent_id = new_parent;
                                    save_config(&guard);
                                }
                                for bw in windows.values() {
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "delete_bookmark_item" => {
                            let target_id = msg.core.unwrap_or_default();
                            let target_url = msg.url.unwrap_or_default();
                            let mut guard = cfg.lock().unwrap();
                            guard.bookmarks.retain(|b| {
                                let id_match = !target_id.is_empty()
                                    && (b.id == target_id
                                        || b.parent_id.as_deref() == Some(target_id.as_str()));
                                let url_match = !target_url.is_empty()
                                    && !b.is_folder
                                    && b.url.trim_end_matches('/') == target_url.trim_end_matches('/');
                                !(id_match || url_match)
                            });
                            save_config(&guard);
                            for bw in windows.values() {
                                sync_chrome_ui_bw(bw, &guard);
                            }
                        }
                        "remove_bookmark" => {
                            if let Some(url) = msg.url {
                                let mut guard = cfg.lock().unwrap();
                                guard.bookmarks.retain(|b| b.url != url);
                                save_config(&guard);
                                for bw in windows.values() {
                                    sync_chrome_ui_bw(bw, &guard);
                                }
                            }
                        }
                        "save_pinned_sites" => {
                            if let Some(raw_pins) = msg.title {
                                if let Ok(pins) = serde_json::from_str::<Vec<PinnedSite>>(&raw_pins) {
                                    let mut guard = cfg.lock().unwrap();
                                    guard.pinned_sites = pins;
                                    save_config(&guard);
                                }
                            }
                        }
                        "save_newtab_prefs" => {
                            if let Some(raw_prefs) = msg.title {
                                if let Ok(prefs) = serde_json::from_str::<NewtabPrefs>(&raw_prefs) {
                                    let mut guard = cfg.lock().unwrap();
                                    guard.home_title = prefs.home_title;
                                    guard.home_url = prefs.home_url;
                                    guard.show_newtab_search = prefs.show_newtab_search;
                                    guard.show_newtab_pins = prefs.show_newtab_pins;
                                    save_config(&guard);
                                }
                            }
                        }
                        "save_download_prefs" => {
                            let mode = msg.url.unwrap_or_else(|| "ask".to_string());
                            let prog = msg.core.unwrap_or_default();
                            let mut guard = cfg.lock().unwrap();
                            guard.download_mode = mode;
                            guard.download_program = prog;
                            save_config(&guard);
                            for bw in windows.values() {
                                sync_chrome_ui_bw(bw, &guard);
                            }
                        }
                        "open_download_item" => {
                            reveal_download_item(msg.url.as_deref().unwrap_or(""));
                        }
                        "download_confirm" => {
                            let url = msg.url.unwrap_or_default();
                            let filename = msg.title.unwrap_or_else(|| "download".to_string());
                            let prog = msg.core.unwrap_or_default().trim().to_string();
                            if !url.is_empty() {
                                if !prog.is_empty() {
                                    spawn_external_downloader(&prog, &url);
                                    record_download(
                                        &url,
                                        &filename,
                                        &url,
                                        "",
                                        &format!("Sent to {}", prog),
                                    );
                                    if let Some(bw) = windows.get(&wid) {
                                        let guard = cfg.lock().unwrap();
                                        sync_chrome_ui_bw(bw, &guard);
                                    }
                                } else {
                                    let dest = user_downloads_dir().join(&filename);
                                    let dest_str = dest.to_string_lossy().to_string();
                                    record_download(&url, &filename, &url, &dest_str, "Downloading");
                                    if let Some(bw) = windows.get(&wid) {
                                        let guard = cfg.lock().unwrap();
                                        sync_chrome_ui_bw(bw, &guard);
                                    }
                                    let proxy_bg = proxy.clone();
                                    std::thread::spawn(move || {
                                        let ok = {
                                            #[cfg(target_os = "windows")]
                                            {
                                                let ps = format!(
                                                    "Invoke-WebRequest -Uri '{}' -OutFile '{}'",
                                                    url.replace('\'', "''"),
                                                    dest_str.replace('\'', "''")
                                                );
                                                Command::new("powershell")
                                                    .args(["-NoProfile", "-Command", &ps])
                                                    .status()
                                                    .map(|s| s.success())
                                                    .unwrap_or(false)
                                            }
                                            #[cfg(not(target_os = "windows"))]
                                            {
                                                Command::new("curl")
                                                    .args(["-L", "-sS", "-o", &dest_str, &url])
                                                    .status()
                                                    .map(|s| s.success())
                                                    .unwrap_or(false)
                                            }
                                        };
                                        record_download(
                                            &url,
                                            &filename,
                                            &url,
                                            &dest_str,
                                            if ok { "Completed" } else { "Failed" },
                                        );
                                        let _ = proxy_bg.send_event(UserEvent::DownloadUpdated(wid));
                                    });
                                }
                            }
                        }
                        "haptic_tick" => {
                            let (en, pat) = {
                                let guard = cfg.lock().unwrap();
                                (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone())
                            };
                            if en {
                                let _ = trigger_macos_haptic(&pat);
                            }
                        }
                        "test_haptic" => {
                            let pat = msg.url.unwrap_or_else(|| "level_change".to_string());
                            if cfg!(target_os = "macos") {
                                fire_haptic_burst(&proxy, &pat, 3, true);
                                if let Some(bw) = windows.get(&wid) {
                                    show_chrome_toast(bw, &format!("Previewing {} — rest finger on trackpad", pat), false);
                                }
                            } else if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, "Scroll haptics are macOS-only.", true);
                            }
                        }
                        "save_config" => {
                            if let Some(new_cfg) = msg.config {
                                let mut guard = cfg.lock().unwrap();
                                *guard = new_cfg;
                                save_config(&guard);
                                let theme_js = format!(
                                    "if(window.updateKiroTheme) window.updateKiroTheme({});if(window.updateKiroAnim) window.updateKiroAnim({});if(window.__kiroSetInvertScroll) window.__kiroSetInvertScroll({});if(window.__kiroSetTrackpadGestures) window.__kiroSetTrackpadGestures({});if(window.__kiroSetScrollHaptics) window.__kiroSetScrollHaptics({}, {});if(window.__kiroApplyHdr) window.__kiroApplyHdr({});",
                                    serde_json::to_string(&guard.theme).unwrap_or_default(),
                                    guard.animation_speed,
                                    guard.invert_scroll,
                                    guard.trackpad_gestures,
                                    cfg!(target_os = "macos") && guard.scroll_haptics_enabled,
                                    guard.scroll_haptics_step.clamp(20, 200),
                                    guard.hdr_preferred
                                );
                                for bw in windows.values() {
                                    sync_chrome_ui_bw(bw, &guard);
                                    for wv in bw.tabs.values() {
                                        let _ = wv.evaluate_script(&theme_js);
                                    }
                                }
                            }
                        }
                        "apply_layout" => {
                            if let Some(new_cfg) = msg.config {
                                let (new_w, new_h) = {
                                    let mut guard = cfg.lock().unwrap();
                                    *guard = new_cfg;
                                    save_config(&guard);
                                    (guard.window_width.max(640.0), guard.window_height.max(480.0))
                                };
                                let guard = cfg.lock().unwrap();
                                let theme_js = format!(
                                    "if(window.updateKiroTheme) window.updateKiroTheme({});if(window.updateKiroAnim) window.updateKiroAnim({});if(window.__kiroSetInvertScroll) window.__kiroSetInvertScroll({});if(window.__kiroSetTrackpadGestures) window.__kiroSetTrackpadGestures({});if(window.__kiroSetScrollHaptics) window.__kiroSetScrollHaptics({}, {});if(window.__kiroApplyHdr) window.__kiroApplyHdr({});",
                                    serde_json::to_string(&guard.theme).unwrap_or_default(),
                                    guard.animation_speed,
                                    guard.invert_scroll,
                                    guard.trackpad_gestures,
                                    cfg!(target_os = "macos") && guard.scroll_haptics_enabled,
                                    guard.scroll_haptics_step.clamp(20, 200),
                                    guard.hdr_preferred
                                );
                                for bw in windows.values_mut() {
                                    bw.win_w = new_w;
                                    bw.win_h = new_h;
                                    bw.window.set_inner_size(LogicalSize::new(new_w, new_h));
                                    apply_window_bounds(bw, &guard);
                                    sync_split_pane_highlights(bw, &guard);
                                    let _ = bw.chrome_webview.load_url("kiro://chrome");
                                    for wv in bw.tabs.values() {
                                        let _ = wv.evaluate_script(&theme_js);
                                    }
                                }
                            }
                        }
                        "pw_probe_domain" => {
                            if let Some(bw) = windows.get(&wid) {
                                let url_str = msg.url.unwrap_or_else(|| {
                                    bw.tabs_meta
                                        .iter()
                                        .find(|t| t.id == bw.active_tab_id)
                                        .map(|t| t.url.clone())
                                        .unwrap_or_default()
                                });
                                let domain = extract_domain(&url_str).unwrap_or_default();
                                if !domain.is_empty() {
                                    let (pm, db_path, custom_cmd) = {
                                        let guard = cfg.lock().unwrap();
                                        (
                                            guard.password_manager.clone(),
                                            guard.keepassxc_db_path.clone(),
                                            guard.custom_pw_cmd.clone(),
                                        )
                                    };
                                    let payload = match pm.as_str() {
                                        "keepassxc" => {
                                            let cli_ok = passwords::find_keepassxc_cli().is_some();
                                            let trimmed = db_path.trim();
                                            let expanded = if let Some(rest) = trimmed.strip_prefix("~/") {
                                                config::user_home_dir().join(rest)
                                            } else {
                                                PathBuf::from(trimmed)
                                            };
                                            if cli_ok && !trimmed.is_empty() && expanded.exists() {
                                                serde_json::json!({
                                                    "state": "ready_prompt",
                                                    "manager": "KeePassXC",
                                                    "label": "Unlock KeePassXC",
                                                    "domain": domain
                                                })
                                            } else {
                                                serde_json::json!({
                                                    "state": "not_setup",
                                                    "manager": "KeePassXC",
                                                    "message": if !cli_ok { "KeePassXC isn't installed yet. Configure Autofill in Settings." } else { "Set your KeePassXC (.kdbx) database path in Settings to autofill." },
                                                    "domain": domain
                                                })
                                            }
                                        }
                                        "custom" => {
                                            let bin = custom_cmd.split_whitespace().next().unwrap_or("");
                                            let ok = !bin.is_empty() && (PathBuf::from(bin).exists() || Command::new(bin).arg("--version").output().is_ok());
                                            if ok {
                                                serde_json::json!({
                                                    "state": "ready_prompt",
                                                    "manager": bin,
                                                    "label": format!("Autofill with {}", bin),
                                                    "domain": domain
                                                })
                                            } else {
                                                serde_json::json!({
                                                    "state": "not_setup",
                                                    "manager": "Custom CLI",
                                                    "message": "Set up your custom password manager command in Settings.",
                                                    "domain": domain
                                                })
                                            }
                                        }
                                        _ => match find_keychain_password(&domain) {
                                            Ok(Some((user, _pass))) => serde_json::json!({
                                                "state": "found",
                                                "manager": "Keychain",
                                                "username": user,
                                                "domain": domain
                                            }),
                                            Ok(None) => serde_json::json!({
                                                "state": "none",
                                                "manager": "Keychain",
                                                "message": format!("No login saved for {} yet. Add one or switch to KeePassXC in Settings.", domain),
                                                "domain": domain
                                            }),
                                            Err(e) => serde_json::json!({
                                                "state": "not_setup",
                                                "manager": "Keychain",
                                                "message": e,
                                                "domain": domain
                                            }),
                                        },
                                    };
                                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                        let js = format!("if(window.__kiroShowPwPopover) window.__kiroShowPwPopover({});", payload);
                                        let _ = wv.evaluate_script(&js);
                                    }
                                }
                            }
                        }
                        "autofill_password" => {
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(meta) = bw.tabs_meta.iter().find(|t| t.id == bw.active_tab_id) {
                                    let Some(domain) = extract_domain(&meta.url) else {
                                        show_chrome_toast(bw, "Open a website login page to autofill.", true);
                                        return;
                                    };
                                    let (pm, db_path, custom_cmd) = {
                                        let guard = cfg.lock().unwrap();
                                        (
                                            guard.password_manager.clone(),
                                            guard.keepassxc_db_path.clone(),
                                            guard.custom_pw_cmd.clone(),
                                        )
                                    };
                                    let res = match pm.as_str() {
                                        "keepassxc" => find_keepassxc_password(&db_path, &domain),
                                        "custom" => find_custom_pw_password(&custom_cmd, &domain, &meta.url),
                                        _ => find_keychain_password(&domain),
                                    };
                                    match res {
                                        Ok(Some((user, pass))) => {
                                            if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                                let js = build_autofill_js(&user, &pass);
                                                let _ = wv.evaluate_script(&js);
                                            }
                                            show_chrome_toast(bw, &format!("Autofilled login for {}", domain), false);
                                        }
                                        Ok(None) => {
                                            show_chrome_toast(bw, &format!("No saved login found for {}", domain), true);
                                        }
                                        Err(e) => {
                                            show_chrome_toast(bw, &e, true);
                                        }
                                    }
                                }
                            }
                        }
                        "save_keychain_login" => {
                            if let (Some(domain), Some(user), Some(pass)) = (msg.url, msg.title, msg.core) {
                                let (pm, db_path) = {
                                    let guard = cfg.lock().unwrap();
                                    (guard.password_manager.clone(), guard.keepassxc_db_path.clone())
                                };
                                let res = match pm.as_str() {
                                    "keepassxc" => save_keepassxc_password(&db_path, &domain, &user, &pass),
                                    "custom" => Err("Custom CLI password managers are read-only from Kiro — add entries directly in your manager.".to_string()),
                                    _ => save_keychain_password(&domain, &user, &pass),
                                };
                                let text = match res {
                                    Ok(m) | Err(m) => m,
                                };
                                if let Some(bw) = windows.get(&wid) {
                                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                        let json_msg = serde_json::to_string(&text).unwrap_or_default();
                                        let _ = wv.evaluate_script(&format!(
                                            "if(window.onKeychainResult) window.onKeychainResult({});",
                                            json_msg
                                        ));
                                    }
                                }
                            }
                        }
                        "switch_account" => {
                            if let Some(target_id) = msg.core {
                                let mut st = load_accounts_state();
                                if st.accounts.iter().any(|a| a.id == target_id) {
                                    st.active_id = target_id.clone();
                                    save_accounts_state(&st);
                                    if let Some(bw) = windows.get_mut(&wid) {
                                        apply_account_switch(
                                            &target_id,
                                            &mut current_acc_id,
                                            bw,
                                            wid,
                                            &mut web_contexts,
                                            &cfg,
                                            &mut userscripts,
                                            &mut next_tab_id,
                                            &proxy,
                                        );
                                    }
                                }
                            }
                        }
                        "create_account" => {
                            if let Some(name) = msg.title {
                                let icon = msg.core.unwrap_or_else(|| "💼".to_string());
                                let mut st = load_accounts_state();
                                let mut new_id = sanitize_account_id(&name);
                                while st.accounts.iter().any(|a| a.id == new_id) {
                                    new_id.push('2');
                                }
                                st.accounts.push(AccountProfile {
                                    id: new_id.clone(),
                                    name,
                                    icon,
                                });
                                st.active_id = new_id.clone();
                                save_accounts_state(&st);
                                if let Some(bw) = windows.get_mut(&wid) {
                                    apply_account_switch(
                                        &new_id,
                                        &mut current_acc_id,
                                        bw,
                                        wid,
                                        &mut web_contexts,
                                        &cfg,
                                        &mut userscripts,
                                        &mut next_tab_id,
                                        &proxy,
                                    );
                                }
                            }
                        }
                        "delete_account" => {
                            if let Some(target_id) = msg.core {
                                if target_id != "personal" {
                                    let mut st = load_accounts_state();
                                    st.accounts.retain(|a| a.id != target_id);
                                    let was_active = st.active_id == target_id;
                                    if was_active {
                                        st.active_id = "personal".to_string();
                                    }
                                    save_accounts_state(&st);
                                    if was_active {
                                        if let Some(bw) = windows.get_mut(&wid) {
                                            apply_account_switch(
                                                "personal",
                                                &mut current_acc_id,
                                                bw,
                                                wid,
                                                &mut web_contexts,
                                                &cfg,
                                                &mut userscripts,
                                                &mut next_tab_id,
                                                &proxy,
                                            );
                                        }
                                    } else {
                                        let guard = cfg.lock().unwrap();
                                        if let Some(bw) = windows.get(&wid) {
                                            sync_chrome_ui_bw(bw, &guard);
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    });
}
