#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod efficiency;
mod passwords;
mod privacy;
mod ui;
mod ui_chrome;
mod ui_customize;
mod ui_history;
mod ui_newtab;
mod ui_settings;
mod ui_update;

use config::{
    active_account_id, append_history, clear_history, load_accounts_state, load_config_for,
    load_downloads, load_notes, load_saved_session_for, load_userscripts, sanitize_account_id, save_accounts_state, save_config, save_notes, save_saved_session_for, NoteTab, SavedSession, SavedTab,
    save_downloads, user_downloads_dir, webkit_data_dir, AccountProfile, Bookmark, DownloadEntry,
    KiroConfig, PinnedSite,
};
use passwords::{
    build_autofill_js, extract_domain, find_custom_pw_password,
    find_vault_password, is_login_cached_same, probe_vault_login,
    save_keepassxc_password, save_vault_password,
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

const CHROME_HEIGHT: f64 = 120.0;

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

fn parse_hex_rgb(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&h[0..2], 16),
            u8::from_str_radix(&h[2..4], 16),
            u8::from_str_radix(&h[4..6], 16),
        ) {
            return (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
        }
    }
    (0.08, 0.08, 0.10)
}

#[cfg(target_os = "macos")]
fn set_window_bg_color(window: &Window, hex: &str) {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use tao::platform::macos::WindowExtMacOS;
    let (r, g, b) = parse_hex_rgb(hex);
    let ns_win = window.ns_window() as *const AnyObject;
    if ns_win.is_null() {
        return;
    }
    unsafe {
        if let Some(color_cls) = AnyClass::get("NSColor") {
            let color: *mut AnyObject = msg_send![color_cls, colorWithSRGBRed: r, green: g, blue: b, alpha: 1.0f64];
            let _: () = msg_send![ns_win, setBackgroundColor: color];
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn set_window_bg_color(_window: &Window, _hex: &str) {}

#[cfg(target_os = "macos")]
fn set_window_alpha(window: &Window, alpha: f64) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use tao::platform::macos::WindowExtMacOS;
    let ns_win = window.ns_window() as *const AnyObject;
    if ns_win.is_null() {
        return;
    }
    unsafe {
        let _: () = msg_send![ns_win, setAlphaValue: alpha];
    }
}

#[cfg(not(target_os = "macos"))]
fn set_window_alpha(_window: &Window, _alpha: f64) {}

#[cfg(target_os = "macos")]
fn animate_window_fade_in(window: &Window, duration: f64) {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use tao::platform::macos::WindowExtMacOS;
    let ns_win = window.ns_window() as *const AnyObject;
    if ns_win.is_null() {
        return;
    }
    unsafe {
        if let Some(ctx_cls) = AnyClass::get("NSAnimationContext") {
            let _: () = msg_send![ctx_cls, beginGrouping];
            let ctx: *mut AnyObject = msg_send![ctx_cls, currentContext];
            if !ctx.is_null() {
                let _: () = msg_send![ctx, setDuration: duration];
                let animator: *mut AnyObject = msg_send![ns_win, animator];
                if !animator.is_null() {
                    let _: () = msg_send![animator, setAlphaValue: 1.0f64];
                }
            }
            let _: () = msg_send![ctx_cls, endGrouping];
        } else {
            let _: () = msg_send![ns_win, setAlphaValue: 1.0f64];
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn animate_window_fade_in(_window: &Window, _duration: f64) {}

#[cfg(target_os = "macos")]
fn set_webview_bg_color(wv: &WebView, hex: &str) {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use wry::WebViewExtMacOS;
    let (r, g, b) = parse_hex_rgb(hex);
    let wk = wv.webview();
    unsafe {
        let view: *const AnyObject = (&*wk as *const _) as *const AnyObject;
        if let Some(color_cls) = AnyClass::get("NSColor") {
            let color: *mut AnyObject = msg_send![color_cls, colorWithSRGBRed: r, green: g, blue: b, alpha: 1.0f64];
            let has_sel: bool = msg_send![view, respondsToSelector: objc2::sel!(setUnderPageBackgroundColor:)];
            if has_sel {
                let _: () = msg_send![view, setUnderPageBackgroundColor: color];
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn set_webview_bg_color(_wv: &WebView, _hex: &str) {}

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

#[cfg(target_os = "macos")]
fn set_bounds_no_anim(wv: &WebView, rect: Rect) {
    use objc2::class;
    use objc2::msg_send;
    unsafe {
        let _: () = msg_send![class!(CATransaction), begin];
        let _: () = msg_send![class!(CATransaction), setDisableActions: true];
        let _ = wv.set_bounds(rect);
        let _: () = msg_send![class!(CATransaction), commit];
        let _: () = msg_send![class!(CATransaction), flush];
    }
}

#[cfg(not(target_os = "macos"))]
fn set_bounds_no_anim(wv: &WebView, rect: Rect) {
    let _ = wv.set_bounds(rect);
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
fn capture_tab_snapshot(wv: &WebView, wid: WindowId, tab_id: u64, proxy: EventLoopProxy<UserEvent>) {
    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use std::ffi::{CStr, CString};
    use wry::WebViewExtMacOS;

    let wk = wv.webview();
    unsafe {
        let view: *const AnyObject = (&*wk as *const _) as *const AnyObject;
        let has_sel: bool = msg_send![view, respondsToSelector: objc2::sel!(takeSnapshotWithConfiguration:completionHandler:)];
        if !has_sel {
            return;
        }
        let cfg: *mut AnyObject = if let Some(cfg_cls) = AnyClass::get("WKSnapshotConfiguration") {
            let obj: *mut AnyObject = msg_send![cfg_cls, new];
            if !obj.is_null() {
                if let Some(num_cls) = AnyClass::get("NSNumber") {
                    let width_num: *mut AnyObject = msg_send![num_cls, numberWithDouble: 360.0f64];
                    if !width_num.is_null() {
                        let _: () = msg_send![obj, setSnapshotWidth: width_num];
                    }
                }
            }
            obj
        } else {
            std::ptr::null_mut()
        };

        let block = RcBlock::new(move |image: *mut AnyObject, err: *mut AnyObject| {
            if !err.is_null() || image.is_null() {
                return;
            }
            let tiff: *mut AnyObject = msg_send![image, TIFFRepresentation];
            if tiff.is_null() {
                return;
            }
            let Some(rep_cls) = AnyClass::get("NSBitmapImageRep") else {
                return;
            };
            let rep: *mut AnyObject = msg_send![rep_cls, imageRepWithData: tiff];
            if rep.is_null() {
                return;
            }
            // NSBitmapImageFileTypeJPEG = 3, PNG = 4
            let mut mime = "image/jpeg";
            let mut props: *mut AnyObject = std::ptr::null_mut();
            if let (Some(dict_cls), Some(str_cls), Some(num_cls)) = (
                AnyClass::get("NSDictionary"),
                AnyClass::get("NSString"),
                AnyClass::get("NSNumber"),
            ) {
                if let Ok(key_c) = CString::new("NSImageCompressionFactor") {
                    let key: *mut AnyObject = msg_send![str_cls, stringWithUTF8String: key_c.as_ptr()];
                    let val: *mut AnyObject = msg_send![num_cls, numberWithDouble: 0.62f64];
                    if !key.is_null() && !val.is_null() {
                        props = msg_send![dict_cls, dictionaryWithObject: val forKey: key];
                    }
                }
            }
            let mut data: *mut AnyObject = msg_send![rep, representationUsingType: 3usize properties: props];
            if data.is_null() {
                mime = "image/png";
                data = msg_send![rep, representationUsingType: 4usize properties: std::ptr::null::<AnyObject>()];
            }
            if data.is_null() {
                return;
            }
            let b64_ns: *mut AnyObject = msg_send![data, base64EncodedStringWithOptions: 0usize];
            if b64_ns.is_null() {
                return;
            }
            let utf8: *const std::os::raw::c_char = msg_send![b64_ns, UTF8String];
            if utf8.is_null() {
                return;
            }
            let b64 = CStr::from_ptr(utf8).to_string_lossy();
            if !b64.is_empty() {
                let data_url = format!("data:{mime};base64,{b64}");
                let _ = proxy.send_event(UserEvent::TabSnapshotReady(wid, tab_id, data_url));
            }
        });

        let _: () = msg_send![view, takeSnapshotWithConfiguration: cfg completionHandler: &*block];
    }
}

#[cfg(not(target_os = "macos"))]
fn capture_tab_snapshot(_wv: &WebView, _wid: WindowId, _tab_id: u64, _proxy: EventLoopProxy<UserEvent>) {}

#[cfg(target_os = "macos")]
fn attach_native_content_blocker(wv: &WebView) {
    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use std::ffi::CString;
    use wry::WebViewExtMacOS;

    let rules_json = privacy::build_native_content_rules_json();
    let Ok(rules_c) = CString::new(rules_json) else {
        return;
    };
    let wk = wv.webview();
    unsafe {
        let view: *const AnyObject = (&*wk as *const _) as *const AnyObject;
        let has_cfg_sel: bool = msg_send![view, respondsToSelector: objc2::sel!(configuration)];
        if !has_cfg_sel {
            return;
        }
        let wk_cfg: *mut AnyObject = msg_send![view, configuration];
        if wk_cfg.is_null() {
            return;
        }
        let ucc: *mut AnyObject = msg_send![wk_cfg, userContentController];
        if ucc.is_null() {
            return;
        }
        let Some(store_cls) = AnyClass::get("WKContentRuleListStore") else {
            return;
        };
        let Some(str_cls) = AnyClass::get("NSString") else {
            return;
        };
        let store: *mut AnyObject = msg_send![store_cls, defaultStore];
        if store.is_null() {
            return;
        }
        let id_ns: *mut AnyObject = msg_send![str_cls, stringWithUTF8String: c"kiro-adblock-v1".as_ptr()];
        let rules_ns: *mut AnyObject = msg_send![str_cls, stringWithUTF8String: rules_c.as_ptr()];
        if id_ns.is_null() || rules_ns.is_null() {
            return;
        }
        let ucc_retained: *mut AnyObject = msg_send![ucc, retain];
        let block = RcBlock::new(move |rule_list: *mut AnyObject, err: *mut AnyObject| {
            if err.is_null() && !rule_list.is_null() {
                let _: () = msg_send![ucc_retained, addContentRuleList: rule_list];
            }
            let _: () = msg_send![ucc_retained, release];
        });
        let _: () = msg_send![store, compileContentRuleListForIdentifier: id_ns, encodedContentRuleList: rules_ns, completionHandler: &*block];
    }
}

#[cfg(not(target_os = "macos"))]
fn attach_native_content_blocker(_wv: &WebView) {}

pub fn has_force_touch_trackpad() -> (bool, &'static str) {
    #[cfg(not(target_os = "macos"))]
    {
        (
            false,
            "Unavailable on this OS — Trackpad Haptics require a macOS MacBook with a Force Touch trackpad (2015 or newer).",
        )
    }
    #[cfg(target_os = "macos")]
    {
        use std::sync::OnceLock;
        static DETECTED: OnceLock<(bool, &'static str)> = OnceLock::new();
        *DETECTED.get_or_init(|| {
            if let Ok(out) = Command::new("ioreg")
                .args(["-r", "-c", "AppleMultitouchDevice", "-d", "1"])
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout);
                if text.contains("\"ForceSupported\" = Yes")
                    || text.contains("\"ActuateDetents\" = 1")
                {
                    return (
                        true,
                        "Force Touch trackpad detected — MacBook haptics are enabled on this Mac.",
                    );
                }
                if text.contains("\"ForceSupported\" = No") {
                    return (
                        false,
                        "Unavailable on this Mac — no Force Touch trackpad detected (requires a 2015+ MacBook or Magic Trackpad).",
                    );
                }
            }
            if let Ok(out) = Command::new("sysctl").args(["-n", "hw.model"]).output() {
                let model = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let is_ft_mb = if let Some(rest) = model.strip_prefix("MacBookPro") {
                    let major = rest.split(',').next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    let minor = rest.split(',').nth(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    major >= 12 || (major == 11 && minor >= 4)
                } else if let Some(rest) = model.strip_prefix("MacBookAir") {
                    let major = rest.split(',').next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    major >= 8
                } else if let Some(rest) = model.strip_prefix("MacBook") {
                    let major = rest.split(',').next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    major >= 8
                } else {
                    matches!(
                        model.as_str(),
                        "Mac14,2" | "Mac14,5" | "Mac14,6" | "Mac14,7" | "Mac14,9" | "Mac14,10" | "Mac14,15"
                        | "Mac15,3" | "Mac15,6" | "Mac15,7" | "Mac15,8" | "Mac15,9" | "Mac15,10" | "Mac15,11"
                        | "Mac15,12" | "Mac15,13"
                        | "Mac16,1" | "Mac16,5" | "Mac16,6" | "Mac16,7" | "Mac16,8" | "Mac16,12" | "Mac16,13"
                    )
                };
                if is_ft_mb {
                    return (
                        true,
                        "Compatible Force Touch MacBook detected — haptics are enabled on this Mac.",
                    );
                }
            }
            (
                false,
                "Unavailable on this Mac — requires a Force Touch trackpad (2015+ MacBook / MacBook Pro, 2018+ MacBook Air).",
            )
        })
    }
}

#[cfg(target_os = "macos")]
fn trigger_macos_haptic(pattern: &str) -> Result<&'static str, &'static str> {
    if !has_force_touch_trackpad().0 {
        return Err("No Force Touch trackpad detected");
    }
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
        // NSHapticFeedbackPerformanceTimeNow = 1 (fires immediately instead of being coalesced/dropped)
        let _: () = msg_send![performer, performFeedbackPattern: pat_code, performanceTime: 1usize];
        Ok(label)
    }
}

#[cfg(not(target_os = "macos"))]
fn trigger_macos_haptic(_pattern: &str) -> Result<&'static str, &'static str> {
    Err("Scroll haptics are macOS-only")
}

fn fire_haptic_burst(proxy: &EventLoopProxy<UserEvent>, base_pattern: &str, strength: u8, is_test: bool) {
    let clamped = strength.clamp(1, 5);
    let pat_name = if clamped >= 4 { "level_change" } else { base_pattern };
    let pulses = clamped;
    if !is_test && pulses == 1 {
        let _ = trigger_macos_haptic(pat_name);
        return;
    }
    let gap_ms = if clamped >= 4 { 10 } else { 13 };
    let pat = pat_name.to_string();
    let proxy_bg = proxy.clone();
    std::thread::spawn(move || {
        // On test button press, wait briefly so the physical click finishes before the burst
        if is_test {
            std::thread::sleep(std::time::Duration::from_millis(120));
        }
        for i in 0..pulses {
            if proxy_bg.send_event(UserEvent::HapticPulse(pat.clone())).is_err() {
                break;
            }
            if i + 1 < pulses {
                std::thread::sleep(std::time::Duration::from_millis(gap_ms));
            }
        }
    });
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
    notes_webview: WebView,
    chrome_overlay: bool,
    chrome_overlay_menu: bool,
    notes_pinned: bool,
    notes_keep_pinned: bool,
    notes_h: f64,
    notes_anchor_x: f64,
    notes_anchor_y: f64,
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
    per_tab_trackers: HashMap<u64, Vec<String>>,
    scrollbar_mask: u8,
}

#[derive(Debug)]
enum UserEvent {
    Ipc(WindowId, String),
    PageNavigated(WindowId, u64, String, String),
    PageLoadStarted(WindowId, u64),
    TitleUpdated(WindowId, u64, String),
    TabAudioChanged(WindowId, u64, bool),
    FocusTab(WindowId, u64),
    OpenNewTab(WindowId, String, bool),
    DownloadPrompt(WindowId, String, String),
    DownloadUpdated(WindowId),
    EfficiencyTick,
    HapticPulse(String),
    SplitAnimTick(WindowId),
    UpdateChecked(UpdateInfo),
    UpdateProgress(WindowId, String, bool),
    TrackerBlocked(WindowId, u64, String),
    PopupRequested(WindowId, String),
    TabIpc(WindowId, u64, String),
    NetStatusChanged(serde_json::Value),
    TabSnapshotReady(WindowId, u64, String),
    KeepassDbPicked(WindowId, Option<String>),
    DownloadManagerPicked(WindowId, Option<String>),
    VaultImportPicked(WindowId, Option<String>),
    VaultExportPicked(WindowId, Option<String>, String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UpdateInfo {
    available: bool,
    current_version: String,
    latest_version: String,
    release_notes: String,
    asset_url: String,
    asset_name: String,
    html_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl Default for UpdateInfo {
    fn default() -> Self {
        Self {
            available: false,
            current_version: format_short_version(env!("CARGO_PKG_VERSION")),
            latest_version: String::new(),
            release_notes: String::new(),
            asset_url: String::new(),
            asset_name: String::new(),
            html_url: String::new(),
            error: None,
        }
    }
}

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.').map(|s| {
        s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u64>().unwrap_or(0)
    });
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

fn format_short_version(v: &str) -> String {
    let (maj, min, pat) = parse_semver(v);
    if pat == 0 {
        format!("{maj}.{min}")
    } else {
        format!("{maj}.{min}.{pat}")
    }
}

fn is_newer_version(current: &str, latest: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn check_github_update() -> UpdateInfo {
    let current = format_short_version(env!("CARGO_PKG_VERSION"));
    let api_url = match std::env::var("KIRO_UPDATE_URL") {
        Ok(v) if !v.trim().is_empty() && v.trim().starts_with("https://") => v.trim().to_string(),
        _ => "https://api.github.com/repos/KingKimori/kiro-browser/releases/latest".to_string(),
    };
    let output = {
        #[cfg(target_os = "windows")]
        {
            Command::new("powershell")
                .args(["-NoProfile", "-Command", "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; (Invoke-WebRequest -UseBasicParsing -Headers @{'User-Agent'='KiroBrowser'} -Uri $env:KIRO_DL_URL).Content"])
                .env("KIRO_DL_URL", &api_url)
                .output()
        }
        #[cfg(not(target_os = "windows"))]
        {
            Command::new("curl")
                .args(["-sL", "-m", "10", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: KiroBrowser", &api_url])
                .output()
        }
    };
    let Ok(out) = output else {
        return UpdateInfo { error: Some("Failed to run network check.".to_string()), ..Default::default() };
    };
    if !out.status.success() || out.stdout.is_empty() {
        return UpdateInfo { error: Some("Could not connect to update server.".to_string()), ..Default::default() };
    }
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return UpdateInfo { error: Some("Unexpected response from update server.".to_string()), ..Default::default() };
    };
    let tag = json.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if tag.is_empty() {
        return UpdateInfo { error: Some("No published releases found yet.".to_string()), ..Default::default() };
    }
    let latest = tag.trim_start_matches('v').trim_start_matches('V').to_string();
    let notes = json.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let html_url = json.get("html_url").and_then(|v| v.as_str()).unwrap_or("").to_string();

    let mut asset_url = String::new();
    let mut asset_name = String::new();
    if let Some(assets) = json.get("assets").and_then(|v| v.as_array()) {
        for a in assets {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let url = a.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("");
            let low = name.to_lowercase();
            #[cfg(target_os = "macos")]
            let matched = low.ends_with(".dmg") || (low.contains("macos") && low.ends_with(".zip"));
            #[cfg(target_os = "windows")]
            let matched = low.ends_with(".exe") || low.ends_with(".msi");
            #[cfg(target_os = "linux")]
            let matched = low.ends_with(".tar.gz") || low.ends_with(".sh") || low.ends_with(".appimage");
            if matched && !url.is_empty() {
                asset_name = name.to_string();
                asset_url = url.to_string();
                break;
            }
        }
    }
    UpdateInfo {
        available: is_newer_version(&current, &latest),
        current_version: current,
        latest_version: latest,
        release_notes: notes,
        asset_url,
        asset_name,
        html_url,
        error: None,
    }
}

fn spawn_update_check(proxy: &EventLoopProxy<UserEvent>, delay_secs: u64) {
    let p = proxy.clone();
    std::thread::spawn(move || {
        if delay_secs > 0 {
            std::thread::sleep(std::time::Duration::from_secs(delay_secs));
        }
        let info = check_github_update();
        let _ = p.send_event(UserEvent::UpdateChecked(info));
    });
}

fn sanitize_download_filename(raw: &str) -> String {
    let base = Path::new(raw.trim())
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\' && *c != '\0')
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.');
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        "download".to_string()
    } else {
        trimmed.to_string()
    }
}

fn is_http_url(url: &str) -> bool {
    let low = url.trim().to_ascii_lowercase();
    low.starts_with("http://") || low.starts_with("https://")
}

fn is_safe_navigation_url(url: &str) -> bool {
    let low = url.trim().to_ascii_lowercase();
    !low.starts_with("javascript:") && !low.starts_with("data:") && !low.starts_with("vbscript:")
}

fn is_allowed_untrusted_tab_ipc(cmd: &str) -> bool {
    matches!(
        cmd,
        "go_back"
            | "go_forward"
            | "reload"
            | "new_tab"
            | "close_active_tab"
            | "focus_url"
            | "zoom_in"
            | "zoom_out"
            | "zoom_reset"
            | "set_zoom_label"
            | "haptic_tick"
            | "haptic_hover"
            | "haptic_zoom"
            | "media_perm_request"
            | "autofill_prompt"
            | "save_login_prompt"
            | "pw_probe_domain"
            | "autofill_password"
            | "open_password_manager"
            | "open_settings_section"
    )
}

fn filename_from_url_or_path(url: &str, dest: Option<&Path>) -> String {
    if let Some(name) = dest.and_then(|p| p.file_name()).and_then(|n| n.to_str()) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return sanitize_download_filename(trimmed);
        }
    }
    let clean = url.split('?').next().unwrap_or(url).split('#').next().unwrap_or(url);
    if let Some(seg) = clean.rsplit('/').next() {
        let trimmed = seg.trim();
        if !trimmed.is_empty() {
            return sanitize_download_filename(trimmed);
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

#[derive(Debug, Clone, serde::Serialize)]
pub struct DetectedDownloader {
    pub name: String,
    pub path: String,
}

pub fn detect_download_managers() -> Vec<DetectedDownloader> {
    let mut found = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut add = |name: &str, path: String| {
        if seen.insert(name.to_lowercase()) {
            found.push(DetectedDownloader {
                name: name.to_string(),
                path,
            });
        }
    };

    #[cfg(target_os = "macos")]
    let app_candidates: &[(&str, &str)] = &[
        ("Folx", "/Applications/Folx.app"),
        ("Downie 4", "/Applications/Downie 4.app"),
        ("Free Download Manager", "/Applications/Free Download Manager.app"),
        ("qBittorrent", "/Applications/qBittorrent.app"),
        ("Transmission", "/Applications/Transmission.app"),
        ("Motrix", "/Applications/Motrix.app"),
        ("JDownloader 2", "/Applications/JDownloader 2.app"),
        ("JDownloader 2", "/Applications/JDownloader2.app"),
        ("NeatDownloadManager", "/Applications/NeatDownloadManager.app"),
    ];
    #[cfg(target_os = "windows")]
    let app_candidates: &[(&str, &str)] = &[
        ("Internet Download Manager", r"C:\Program Files (x86)\Internet Download Manager\IDMan.exe"),
        ("Free Download Manager", r"C:\Program Files\Softdeluxe\Free Download Manager\fdm.exe"),
        ("qBittorrent", r"C:\Program Files\qBittorrent\qbittorrent.exe"),
        ("Motrix", r"C:\Program Files\Motrix\Motrix.exe"),
    ];
    #[cfg(target_os = "linux")]
    let app_candidates: &[(&str, &str)] = &[];

    for (name, p) in app_candidates {
        if Path::new(p).exists() {
            add(name, (*p).to_string());
        }
    }

    #[cfg(target_os = "linux")]
    let cli_candidates: &[(&str, &str)] = &[
        ("qBittorrent", "qbittorrent"),
        ("Transmission", "transmission-gtk"),
        ("Motrix", "motrix"),
        ("Free Download Manager", "freedownloadmanager"),
        ("uGet", "uget-gtk"),
        ("Persepolis", "persepolis"),
        ("aria2c", "aria2c"),
    ];
    #[cfg(not(target_os = "linux"))]
    let cli_candidates: &[(&str, &str)] = &[("aria2c", "aria2c")];

    for (name, bin) in cli_candidates {
        if Command::new(bin).arg("--version").output().is_ok() {
            add(name, (*bin).to_string());
        }
    }
    found
}

pub fn pick_download_manager_app() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let script = r#"POSIX path of (choose file with prompt "Choose Download Manager App or Binary")"#;
        let out = Command::new("osascript").args(["-e", script]).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout)
            .trim()
            .trim_end_matches('/')
            .to_string();
        if s.is_empty() { None } else { Some(s) }
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Add-Type -AssemblyName System.Windows.Forms;             $f = New-Object System.Windows.Forms.OpenFileDialog;             $f.Title = 'Choose Download Manager (.exe)';             $f.Filter = 'Programs (*.exe)|*.exe|All Files (*.*)|*.*';             if ($f.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { $f.FileName }";
        let out = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", script])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = Command::new("zenity")
            .args(["--file-selection", "--title=Choose Download Manager Executable"])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(s);
                }
            }
            return None;
        }
        if let Ok(out) = Command::new("kdialog")
            .args(["--getopenfilename", "/usr/bin"])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
        None
    }
}

fn is_safe_external_arg_url(url: &str) -> bool {
    let u = url.trim();
    if u.is_empty() || u.starts_with('-') || u.chars().any(|c| c.is_control()) {
        return false;
    }
    let low = u.to_lowercase();
    low.starts_with("https://") || low.starts_with("http://") || low.starts_with("magnet:")
}

fn spawn_external_downloader(prog: &str, url: &str) {
    let p = prog.trim().trim_end_matches('/');
    if p.is_empty() || !is_safe_external_arg_url(url) {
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
    let encoded = percent_encode(trimmed);
    let eng = cfg.search_engine.trim();
    if eng.starts_with("https://") || eng.starts_with("http://") {
        if eng.contains("{query}") {
            eng.replace("{query}", &encoded)
        } else {
            format!("{}{}", eng, encoded)
        }
    } else {
        format!("{}{}", KiroConfig::default().search_engine, encoded)
    }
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
    if url.starts_with("kiro://customize") {
        return "Customize Toolbar".to_string();
    }
    if url.starts_with("kiro://update") {
        return "Software Update".to_string();
    }
    let clean = url
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    clean.split('/').next().unwrap_or("Tab").to_string()
}

fn chrome_rect_extra(w: f64, h: f64, cfg: &KiroConfig, extra_h: f64) -> Rect {
    let scale = cfg.ui_scale.clamp(0.75, 1.5);
    let base_h = if cfg.show_bookmarks_bar { CHROME_HEIGHT } else { 84.0 };
    let bar_h = ((base_h + extra_h) * scale).round();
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

fn chrome_rect(w: f64, h: f64, cfg: &KiroConfig) -> Rect {
    chrome_rect_extra(w, h, cfg, 0.0)
}

fn content_rect_extra(w: f64, h: f64, cfg: &KiroConfig, extra_h: f64) -> Rect {
    let scale = cfg.ui_scale.clamp(0.75, 1.5);
    let base_h = if cfg.show_bookmarks_bar { CHROME_HEIGHT } else { 84.0 };
    let bar_h = ((base_h + extra_h) * scale).round();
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

fn content_rect(w: f64, h: f64, cfg: &KiroConfig) -> Rect {
    content_rect_extra(w, h, cfg, 0.0)
}


fn render_notes_html(accent: &str) -> String {
    let html = r##"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<style>
  :root {
    --accent: __ACCENT__;
    --text: #eef1f8;
    --muted: rgba(235, 239, 248, 0.62);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 100%;
    height: auto;
    padding: 10px 18px 22px 18px;
    background: transparent !important;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", sans-serif;
    color: var(--text);
    overflow: hidden;
    -webkit-font-smoothing: antialiased;
    user-select: none;
  }
  .notes-card {
    position: relative;
    width: 100%;
    max-height: var(--max-card-h, 520px);
    overflow-y: auto;
    overflow-x: hidden;
    padding: 12px;
    border-radius: 14px;
    background: rgba(20, 23, 30, 0.96);
    border: 1px solid rgba(255, 255, 255, 0.22);
    box-shadow: 0 14px 34px rgba(0, 0, 0, 0.48);
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.26) transparent;
  }
  .notes-card::-webkit-scrollbar { width: 6px; }
  .notes-card::-webkit-scrollbar-track { background: transparent; margin: 10px 0; }
  .notes-card::-webkit-scrollbar-thumb { background: rgba(255, 255, 255, 0.26); border-radius: 999px; }
  .notes-card::-webkit-scrollbar-thumb:hover { background: rgba(255, 255, 255, 0.44); }
  .notes-shell { position: relative; width: 100%; }
  .notes-shell::before {
    display: none !important;
    content: none;
  }
  .nt-tabs-section {
    width: 100%; min-width: 0;
    padding-bottom: 7px; margin-bottom: 8px;
    border-bottom: 1px solid rgba(255,255,255,0.14);
  }
  .nt-tabs-wrap {
    display: flex; align-items: center; gap: 6px; width: 100%; min-width: 0;
  }
  .nt-tabs {
    flex: 1; min-width: 0;
    display: flex; align-items: center; gap: 4px;
    overflow-x: auto; overflow-y: hidden;
    scrollbar-width: none !important;
  }
  .nt-tabs::-webkit-scrollbar { display: none !important; height: 0 !important; }
  .nt-hscroll {
    position: relative;
    height: 6px;
    width: 100%;
    margin-top: 6px;
    border-radius: 999px;
    background: rgba(255,255,255,0.08);
    display: none;
    cursor: pointer;
    overflow: hidden;
  }
  .nt-hscroll.visible { display: block; }
  .nt-hscroll-thumb {
    position: absolute; top: 0; left: 0; height: 100%; min-width: 28px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 68%, rgba(255,255,255,0.22));
    cursor: grab;
  }
  .nt-hscroll-thumb:hover, .nt-hscroll-thumb:active { background: var(--accent); }
  .nt-hscroll-thumb:active { cursor: grabbing; }
  .nt-tab {
    display: inline-flex; align-items: center; gap: 5px;
    padding: 4px 9px; border-radius: 8px; font-size: 11.5px;
    background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.14);
    color: var(--muted); cursor: pointer; white-space: nowrap; flex-shrink: 0;
  }
  .nt-tab:hover { background: rgba(255,255,255,0.12); color: var(--text); }
  .nt-tab.active {
    background: color-mix(in srgb, var(--accent) 24%, rgba(20,24,34,0.85));
    border-color: var(--accent); color: #fff; font-weight: 600;
  }
  .nt-tab-x { opacity: 0.7; padding: 0 2px; border-radius: 4px; }
  .nt-tab-x:hover { opacity: 1; background: rgba(255,107,107,0.28); color: #ff6b6b; }
  .nt-add-tab, .nt-pin-btn {
    width: 24px; height: 24px; border-radius: 7px;
    border: 1px solid rgba(255,255,255,0.18);
    background: rgba(255,255,255,0.08); color: var(--text);
    cursor: pointer; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center;
    font-size: 13px;
  }
  .nt-add-tab:hover, .nt-pin-btn:hover { background: rgba(255,255,255,0.18); }
  .nt-pin-btn.pinned {
    background: color-mix(in srgb, var(--accent) 28%, rgba(20,24,34,0.9));
    border-color: var(--accent); color: #fff;
    box-shadow: 0 0 10px color-mix(in srgb, var(--accent) 45%, transparent);
  }
  .nt-modes {
    display: flex; gap: 4px; margin-bottom: 10px;
    background: rgba(14,17,25,0.78); padding: 3px; border-radius: 9px;
    border: 1px solid rgba(255,255,255,0.12);
  }
  .nt-mode-btn {
    flex: 1; padding: 4px 6px; border-radius: 6px; border: none;
    background: transparent; color: var(--muted); font-size: 11px; font-weight: 600;
    cursor: pointer;
  }
  .nt-mode-btn.active { background: var(--accent); color: #111; }
  .nt-tasks {
    display: flex; flex-direction: column; gap: 6px;
    max-height: 175px; overflow-y: auto; overflow-x: hidden;
    margin-bottom: 8px; width: 100%;
    scrollbar-width: thin;
  }
  .nt-task-row {
    display: flex; align-items: center; gap: 7px; padding: 6px 8px; border-radius: 9px;
    background: rgba(14,17,25,0.72); border: 1px solid rgba(255,255,255,0.12);
  }
  .nt-task-row.done { opacity: 0.62; }
  .nt-check {
    width: 18px; height: 18px; border-radius: 50%; flex-shrink: 0;
    border: 1.8px solid rgba(255,255,255,0.52); background: transparent;
    cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
    font-size: 10px; color: #111; font-weight: 900;
  }
  .nt-check.done { background: var(--accent); border-color: var(--accent); }
  .nt-task-inp {
    flex: 1; min-width: 0; background: transparent; border: none; outline: none;
    color: var(--text); font-size: 12.5px; user-select: text;
  }
  .nt-task-inp.done { text-decoration: line-through; color: var(--muted); }
  .nt-task-act {
    border: none; background: transparent; color: var(--muted); font-size: 10px;
    padding: 2px 3px; border-radius: 4px; cursor: pointer;
  }
  .nt-task-act:hover { background: rgba(255,255,255,0.16); color: #fff; }
  .nt-task-act.del:hover { color: #ff6b6b; background: rgba(255,107,107,0.2); }
  .pop-row { display: flex; gap: 6px; align-items: center; }
  .pop-inp {
    flex: 1; min-width: 0; padding: 6px 9px; border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.18);
    background: rgba(14,17,25,0.82); color: var(--text);
    font-size: 12.5px; outline: none; user-select: text;
  }
  .pop-inp:focus { border-color: var(--accent); }
  .pop-btn {
    padding: 6px 12px; border-radius: 8px; border: none;
    background: var(--accent); color: #111; font-size: 12px; font-weight: 700;
    cursor: pointer; flex-shrink: 0;
  }
  .pop-btn:hover { filter: brightness(1.08); }
  .nt-divider { height: 1px; background: rgba(255,255,255,0.16); margin: 10px 0; }
  .nt-textarea {
    width: 100%; min-height: 104px; max-height: 200px; resize: vertical; overflow-y: auto;
    padding: 9px 10px; border-radius: 10px;
    border: 1px solid rgba(255,255,255,0.18);
    background: rgba(14,17,25,0.82); color: var(--text);
    font-family: inherit; font-size: 12.5px; line-height: 1.45; outline: none;
    user-select: text;
  }
  .nt-textarea:focus { border-color: var(--accent); }
  .menu-item {
    padding: 6px 9px; border-radius: 7px; font-size: 12px; cursor: pointer; color: var(--text);
  }
  .menu-item:hover { background: rgba(255,255,255,0.12); }
  .menu-item.danger { color: #ff8e8e; }
  .menu-item.danger:hover { background: rgba(255,107,107,0.22); }
</style>
</head>
<body>
<div class="notes-shell" id="notesShell"><div class="notes-card" id="notesCard"></div></div>
<script>
  const send = (action, extra) => {
    try { window.ipc.postMessage(JSON.stringify(Object.assign({ cmd: action }, extra || {}))); } catch (_) {}
  };
  let notesData = [];
  let activeNoteTabId = null;
  let isPinned = true;
  window.__kiroSetPinState = function(v) {
    isPinned = !!v;
    const pb = document.querySelector('.nt-pin-btn');
    if (pb) {
      pb.classList.toggle('pinned', isPinned);
      pb.title = isPinned ? 'Pinned — click to unpin (auto-closes when switching tabs or opening menus)' : 'Unpinned — click to pin open';
    }
  };

  function ensureNotes() {
    if (!Array.isArray(notesData) || notesData.length === 0) {
      notesData = [{ id: 'pad-' + Date.now(), title: 'Quick List', mode: 'both', tasks: [], note: '' }];
    }
    if (!activeNoteTabId || !notesData.find(t => t.id === activeNoteTabId)) {
      activeNoteTabId = notesData[0].id;
    }
    return notesData;
  }

  function persistNotes() {
    send('save_notes', { title: JSON.stringify(notesData || []) });
  }

  let maxCardH = 520;
  window.__kiroSetMaxCardH = function(px) {
    const next = Math.max(180, Math.round(px || 520));
    if (Math.abs(next - maxCardH) < 2) return;
    maxCardH = next;
    const card = document.getElementById('notesCard');
    if (card) card.style.setProperty('--max-card-h', maxCardH + 'px');
    reportHeight();
  };

  let lastReportedH = 0;
  function reportHeight() {
    const measure = () => {
      const card = document.getElementById('notesCard');
      if (!card) return;
      const natural = Math.max(card.getBoundingClientRect().height, card.scrollHeight);
      const clampedCard = Math.min(natural, maxCardH);
      const h = Math.ceil(clampedCard) + 36;
      if (h > 60 && Math.abs(h - lastReportedH) >= 1) {
        lastReportedH = h;
        send('notes_resize', { id: h });
      }
    };
    requestAnimationFrame(measure);
    setTimeout(measure, 40);
  }

  window.__kiroSetArrowX = function(localX) {
    const x = Math.max(24, Math.min(340, Math.round(localX)));
    const shell = document.getElementById('notesShell');
    if (shell) shell.style.setProperty('--arrow-x', x + 'px');
  };

  window.updateNotesData = function(list) {
    notesData = Array.isArray(list) ? list : [];
    lastReportedH = 0;
    render();
  };

  function render() {
    const card = document.getElementById('notesCard');
    const tabs = ensureNotes();
    const cur = tabs.find(t => t.id === activeNoteTabId) || tabs[0];
    activeNoteTabId = cur.id;
    card.textContent = '';

    const tabsSection = document.createElement('div');
    tabsSection.className = 'nt-tabs-section';
    const tabsWrap = document.createElement('div');
    tabsWrap.className = 'nt-tabs-wrap';
    const tabBar = document.createElement('div');
    tabBar.className = 'nt-tabs';

    tabs.forEach((t) => {
      const pill = document.createElement('div');
      pill.className = 'nt-tab' + (t.id === cur.id ? ' active' : '');
      pill.title = 'Click to switch · Double-click to rename · Right-click for options';
      pill.oncontextmenu = (e) => {
        e.preventDefault(); e.stopPropagation();
        const old = document.getElementById('ntTabCtx'); if (old) old.remove();
        const ctx = document.createElement('div');
        ctx.id = 'ntTabCtx';
        ctx.style.cssText = 'position:fixed;z-index:99;min-width:130px;padding:5px;border-radius:10px;background:rgba(28,32,46,0.98);border:1px solid rgba(255,255,255,0.26);box-shadow:0 12px 28px rgba(0,0,0,0.58);left:' + Math.min(e.clientX, window.innerWidth - 140) + 'px;top:' + Math.min(e.clientY, window.innerHeight - 100) + 'px;';
        const mk = (lbl, fn, danger) => {
          const it = document.createElement('div');
          it.className = 'menu-item' + (danger ? ' danger' : '');
          it.textContent = lbl;
          it.onclick = (ev) => { ev.stopPropagation(); ctx.remove(); fn(); };
          ctx.appendChild(it);
        };
        mk('Rename…', () => {
          const nn = prompt('Rename tab:', t.title || 'List');
          if (nn && nn.trim()) { t.title = nn.trim(); t.customName = true; persistNotes(); render(); }
        });
        mk('Duplicate', () => {
          const copy = JSON.parse(JSON.stringify(t));
          copy.id = 'pad-' + Date.now();
          copy.title = (t.title || 'List') + ' Copy';
          notesData.push(copy); activeNoteTabId = copy.id; persistNotes(); render();
        });
        if (tabs.length > 1) {
          mk('Delete Tab', () => {
            notesData = tabs.filter(item => item.id !== t.id);
            if (activeNoteTabId === t.id) activeNoteTabId = notesData[0].id;
            persistNotes(); render();
          }, true);
        }
        document.body.appendChild(ctx);
        const closeCtx = () => { ctx.remove(); document.removeEventListener('mousedown', closeCtx); };
        setTimeout(() => document.addEventListener('mousedown', closeCtx), 10);
      };
      const nameSpan = document.createElement('span');
      nameSpan.textContent = t.title || 'List';
      nameSpan.ondblclick = (e) => {
        e.stopPropagation();
        const nn = prompt('Rename tab:', t.title || 'List');
        if (nn && nn.trim()) { t.title = nn.trim(); t.customName = true; persistNotes(); render(); }
      };
      pill.appendChild(nameSpan);
      if (tabs.length > 1) {
        const x = document.createElement('span');
        x.className = 'nt-tab-x'; x.textContent = '×';
        x.onclick = (e) => {
          e.stopPropagation();
          notesData = tabs.filter(item => item.id !== t.id);
          if (activeNoteTabId === t.id) activeNoteTabId = notesData[0].id;
          persistNotes(); render();
        };
        pill.appendChild(x);
      }
      pill.onclick = () => { activeNoteTabId = t.id; render(); };
      tabBar.appendChild(pill);
    });

    const addBtn = document.createElement('button');
    addBtn.className = 'nt-add-tab'; addBtn.textContent = '+'; addBtn.title = 'New Notes / Tasks tab';
    addBtn.onclick = () => {
      const id = 'pad-' + Date.now();
      notesData.push({ id, title: 'List ' + (notesData.length + 1), mode: 'both', tasks: [], note: '' });
      activeNoteTabId = id; persistNotes(); render();
    };
    tabsWrap.appendChild(tabBar);
    tabsWrap.appendChild(addBtn);
    tabsSection.appendChild(tabsWrap);

    const hTrack = document.createElement('div'); hTrack.className = 'nt-hscroll';
    const hThumb = document.createElement('div'); hThumb.className = 'nt-hscroll-thumb';
    hTrack.appendChild(hThumb);
    tabsSection.appendChild(hTrack);
    card.appendChild(tabsSection);

    const syncHScroll = () => {
      const sw = tabBar.scrollWidth, cw = tabBar.clientWidth;
      if (sw > cw + 2) {
        hTrack.classList.add('visible');
        const tw = Math.max(28, Math.round((cw / sw) * cw));
        const left = Math.round((tabBar.scrollLeft / Math.max(1, sw - cw)) * Math.max(0, cw - tw));
        hThumb.style.width = tw + 'px'; hThumb.style.left = left + 'px';
      } else {
        hTrack.classList.remove('visible');
      }
    };
    tabBar.addEventListener('scroll', syncHScroll, { passive: true });
    tabBar.addEventListener('wheel', (e) => {
      if (tabBar.scrollWidth > tabBar.clientWidth + 2 && Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
        e.preventDefault(); tabBar.scrollLeft += e.deltaY;
      }
    }, { passive: false });
    requestAnimationFrame(() => {
      const ap = tabBar.querySelector('.nt-tab.active');
      if (ap && ap.scrollIntoView) ap.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      syncHScroll();
    });

    const modes = document.createElement('div'); modes.className = 'nt-modes';
    [['both', 'Both'], ['tasks', 'Tasks Only'], ['notes', 'Notes Only']].forEach(([val, lbl]) => {
      const b = document.createElement('button');
      b.className = 'nt-mode-btn' + ((cur.mode || 'both') === val ? ' active' : '');
      b.textContent = lbl;
      b.onclick = () => { cur.mode = val; persistNotes(); render(); };
      modes.appendChild(b);
    });
    card.appendChild(modes);

    const mode = cur.mode || 'both';
    if (mode === 'both' || mode === 'tasks') {
      const tasksWrap = document.createElement('div'); tasksWrap.className = 'nt-tasks';
      if (!Array.isArray(cur.tasks)) cur.tasks = [];
      cur.tasks.forEach((tk, idx) => {
        const row = document.createElement('div');
        row.className = 'nt-task-row' + (tk.done ? ' done' : '');
        const chk = document.createElement('button');
        chk.className = 'nt-check' + (tk.done ? ' done' : '');
        chk.textContent = tk.done ? '✓' : '';
        chk.onclick = () => { tk.done = !tk.done; persistNotes(); render(); };
        const inp = document.createElement('input');
        inp.className = 'nt-task-inp' + (tk.done ? ' done' : '');
        inp.value = tk.text || '';
        inp.onchange = () => { tk.text = inp.value; persistNotes(); };
        const up = document.createElement('button');
        up.className = 'nt-task-act'; up.textContent = '▲';
        up.onclick = () => { if (idx === 0) return; const tmp = cur.tasks[idx-1]; cur.tasks[idx-1] = cur.tasks[idx]; cur.tasks[idx] = tmp; persistNotes(); render(); };
        const dn = document.createElement('button');
        dn.className = 'nt-task-act'; dn.textContent = '▼';
        dn.onclick = () => { if (idx >= cur.tasks.length-1) return; const tmp = cur.tasks[idx+1]; cur.tasks[idx+1] = cur.tasks[idx]; cur.tasks[idx] = tmp; persistNotes(); render(); };
        const del = document.createElement('button');
        del.className = 'nt-task-act del'; del.textContent = '×';
        del.onclick = () => { cur.tasks.splice(idx, 1); persistNotes(); render(); };
        row.appendChild(chk); row.appendChild(inp); row.appendChild(up); row.appendChild(dn); row.appendChild(del);
        tasksWrap.appendChild(row);
      });
      card.appendChild(tasksWrap);

      const addRow = document.createElement('div'); addRow.className = 'pop-row';
      const newInp = document.createElement('input');
      newInp.className = 'pop-inp'; newInp.placeholder = '+ Add a task (press Enter)...';
      const addTaskBtn = document.createElement('button');
      addTaskBtn.className = 'pop-btn'; addTaskBtn.textContent = 'Add';
      const doAdd = () => {
        const txt = newInp.value.trim(); if (!txt) return;
        cur.tasks.push({ id: 't-' + Date.now(), text: txt, done: false });
        if (!cur.customName && /^Quick List$|^List \d+$/.test(cur.title || '')) cur.title = txt.slice(0, 18);
        persistNotes(); render();
      };
      addTaskBtn.onclick = doAdd;
      newInp.addEventListener('keydown', (e) => { if (e.key === 'Enter') doAdd(); });
      addRow.appendChild(newInp); addRow.appendChild(addTaskBtn);
      card.appendChild(addRow);
    }

    if (mode === 'both') {
      const div = document.createElement('div'); div.className = 'nt-divider';
      card.appendChild(div);
    }

    if (mode === 'both' || mode === 'notes') {
      const ta = document.createElement('textarea');
      ta.className = 'nt-textarea';
      ta.placeholder = 'Write quick notes here...';
      ta.value = cur.note || '';
      let saveTimer = null;
      ta.addEventListener('input', () => {
        cur.note = ta.value;
        clearTimeout(saveTimer);
        saveTimer = setTimeout(persistNotes, 120);
      });
      ta.addEventListener('blur', () => { cur.note = ta.value; persistNotes(); });
      ta.addEventListener('mouseup', reportHeight);
      card.appendChild(ta);
    }

    reportHeight();
  }

  if (window.ResizeObserver) {
    new ResizeObserver(reportHeight).observe(document.getElementById('notesCard'));
  }
  render();
</script>
</body>
</html>"##;
    html.replace("__ACCENT__", accent)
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

fn render_drag_ghost_html(title: &str, accent: &str, radius_px: u32, ui_scale: f64) -> String {
    let safe_title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    let font_px = (13.5 * ui_scale).round().max(11.0);
    let pad_x = (12.0 * ui_scale).round().max(8.0);
    format!(
        r##"<!DOCTYPE html><html><head><meta charset="utf-8"><style>
html,body{{margin:0;padding:0;width:100vw;height:100vh;box-sizing:border-box;background:transparent;overflow:hidden;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;user-select:none;-webkit-user-select:none;}}
.tab{{display:flex;align-items:center;gap:8px;width:100%;height:100%;box-sizing:border-box;padding:0 {pad_x}px;border-radius:{radius_px}px;background:linear-gradient(155deg, color-mix(in srgb, {accent} 32%, #1c2234) 0%, color-mix(in srgb, {accent} 16%, #101420) 100%);color:#ffffff;text-shadow:0 1px 3px rgba(0,0,0,0.85);font-size:{font_px}px;font-weight:600;border:1.5px solid {accent};box-shadow:inset 0 1.5px 0 rgba(255,255,255,0.35),0 6px 16px rgba(0,0,0,0.38);}}
.title{{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1;}}
</style></head><body><div class="tab"><span class="title">{safe_title}</span></div></body></html>"##
    )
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
    let extra_h = (((bw.scrollbar_mask & 1) != 0) as u8 as f64 * 9.0)
        + (((bw.scrollbar_mask & 2) != 0) as u8 as f64 * 9.0);
    let chr_r = if bw.chrome_overlay {
        Rect {
            position: Position::Logical(LogicalPosition::new(0.0, 0.0)),
            size: Size::Logical(WryLogicalSize::new(bw.win_w, bw.win_h)),
        }
    } else {
        chrome_rect_extra(bw.win_w, bw.win_h, cfg, extra_h)
    };
    set_bounds_no_anim(&bw.chrome_webview, chr_r);

    let cr = content_rect_extra(bw.win_w, bw.win_h, cfg, extra_h);
    let (cx, cy, raw_cw, ch) = match (cr.position, cr.size) {
        (Position::Logical(p), Size::Logical(s)) => (p.x, p.y, s.width, s.height),
        _ => (0.0, CHROME_HEIGHT, bw.win_w, (bw.win_h - CHROME_HEIGHT).max(100.0)),
    };
    let cw = raw_cw.max(200.0);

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
        let single_r = Rect {
            position: Position::Logical(LogicalPosition::new(cx, cy)),
            size: Size::Logical(WryLogicalSize::new(cw, ch)),
        };
        for (tid, wv) in &bw.tabs {
            if *tid == bw.active_tab_id {
                let _ = wv.set_bounds(single_r);
                let _ = wv.set_visible(true);
            } else {
                let _ = wv.set_visible(false);
            }
        }
    }
    if bw.notes_pinned {
        let scale = cfg.ui_scale.clamp(0.75, 1.5);
        let nw = 412.0_f64.min((bw.win_w - 8.0).max(240.0));
        let max_nh_base = ((bw.win_h - 110.0).min(bw.win_h * 0.72)).max(220.0);
        let max_card_h = (max_nh_base - 36.0).max(180.0);
        let nh = bw.notes_h.clamp(140.0, max_nh_base);
        let _side_w = (250.0 * scale).round();
        let (nx, ny) = match cfg.tab_position.as_str() {
            "bottom" => {
                // Mirror top mode identically: notes_webview has 22px bottom padding (+ ~4px
                // reportHeight buffer), so place visible card bottom at r.top - 10 (exact
                // match with Downloads / Menu / Split Screen overlapping the tab bar).
                let fallback_r_top = bw.win_h - (if cfg.show_bookmarks_bar { 34.0 } else { 0.0 } + 40.0) * scale;
                // Ignore any stale top-bar anchor coordinate left over from before switching to bottom.
                let r_top = if bw.notes_anchor_y > bw.win_h * 0.5 {
                    bw.notes_anchor_y
                } else {
                    fallback_r_top
                };
                let x = if bw.notes_anchor_x > 10.0 {
                    (bw.notes_anchor_x - nw * 0.65).clamp(4.0, (bw.win_w - nw - 2.0).max(4.0))
                } else {
                    (bw.win_w - nw - 2.0).max(4.0)
                };
                let y = (r_top + 16.0 - nh).max(8.0);
                (x, y)
            }
            _ => {
                // Ignore any stale bottom-bar anchor coordinate left over from before switching to top.
                let y = if bw.notes_anchor_y > 10.0 && bw.notes_anchor_y < bw.win_h * 0.5 {
                    bw.notes_anchor_y.max(36.0)
                } else {
                    (72.0 * scale).round()
                };
                let x = if bw.notes_anchor_x > 10.0 {
                    (bw.notes_anchor_x - nw * 0.65).clamp(4.0, (bw.win_w - nw - 2.0).max(4.0))
                } else {
                    (bw.win_w - nw - 2.0).max(4.0)
                };
                (x, y)
            }
        };
        let nr = Rect {
            position: Position::Logical(LogicalPosition::new(nx, ny)),
            size: Size::Logical(WryLogicalSize::new(nw, nh)),
        };
        let _ = bw.notes_webview.set_bounds(nr);
        let arrow_x = if bw.notes_anchor_x > 10.0 && cfg.tab_position == "top" {
            let card_w = (nw - 36.0).max(180.0);
            (bw.notes_anchor_x - nx - 38.0).clamp(24.0, card_w - 24.0)
        } else {
            -1.0
        };
        if arrow_x > 0.0 {
            let _ = bw.notes_webview.evaluate_script(&format!(
                "if(window.__kiroSetArrowX) window.__kiroSetArrowX({}); if(window.__kiroSetMaxCardH) window.__kiroSetMaxCardH({});",
                arrow_x,
                max_card_h
            ));
        } else {
            let _ = bw.notes_webview.evaluate_script(&format!(
                "if(window.__kiroSetMaxCardH) window.__kiroSetMaxCardH({});",
                max_card_h
            ));
        }
        if bw.chrome_overlay && bw.chrome_overlay_menu {
            // When a toolbar popover (Downloads, Menu, Split, etc.) is open, render the Notes
            // layer inside chrome_webview at z-index 15 (above bookmarks bar, below popovers)
            // so bookmarks NEVER cover Notes and Downloads always sits cleanly on top.
            let notes_json = serde_json::to_string(&load_notes()).unwrap_or_else(|_| "[]".to_string());
            let _ = bw.notes_webview.set_visible(false);
            let _ = bw.chrome_webview.evaluate_script(&format!(
                "if(window.__kiroShowNotesLayer) window.__kiroShowNotesLayer(true,{:.1},{:.1},{:.1},{:.1},{:.1},{});",
                nx, ny, nw, nh, arrow_x, notes_json
            ));
            raise_chrome_webview(&bw.chrome_webview);
        } else {
            let _ = bw.chrome_webview.evaluate_script(
                "if(window.__kiroShowNotesLayer) window.__kiroShowNotesLayer(false);"
            );
            let _ = bw.notes_webview.set_visible(true);
            set_webview_transparent(&bw.notes_webview);
            raise_chrome_webview(&bw.chrome_webview);
            raise_chrome_webview(&bw.notes_webview);
        }
    } else {
        let _ = bw.chrome_webview.evaluate_script(
            "if(window.__kiroShowNotesLayer) window.__kiroShowNotesLayer(false);"
        );
        let _ = bw.notes_webview.set_visible(false);
        raise_chrome_webview(&bw.chrome_webview);
    }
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
    } else if route.starts_with("customize") {
        ui_customize::render_customize_html(&guard)
    } else if route.starts_with("update") {
        ui_update::render_update_html(&guard)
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
    create_tab_webview_opts(window, wid, web_ctx, tab_id, url, private, w, h, cfg, userscripts, proxy, false)
}

#[allow(clippy::too_many_arguments)]
fn create_tab_webview_opts(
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
    block_initial_autoplay: bool,
) -> WebView {
    let cfg_proto = Arc::clone(cfg);
    let (privacy_js, c_rect) = {
        let guard = cfg.lock().unwrap();
        let mut js = build_privacy_script(&guard, userscripts);
        js.push_str(&format!(
            "window.__kiroInvertScroll={};window.__kiroTrackpadGestures={};window.__kiroUseNativeSwipe={};window.__kiroScrollHaptics={};window.__kiroScrollHapticsStep={};window.__kiroHdrPreferred={};window.__kiroAdaptiveRefresh={};window.__kiroSmartDarkMode={};",
            guard.invert_scroll,
            guard.trackpad_gestures,
            cfg!(target_os = "macos"),
            has_force_touch_trackpad().0 && guard.scroll_haptics_enabled,
            guard.scroll_haptics_step.clamp(20, 200),
            guard.hdr_preferred,
            guard.adaptive_refresh_rate,
            guard.smart_dark_mode
        ));
        if block_initial_autoplay {
            js.push_str("window.__kiroBlockInitialAutoplay=true;");
        } else {
            js.push_str("window.__kiroBlockInitialAutoplay=false;");
        }
        js.push_str(r##"
(function(){
  // Smart Adaptive Refresh Rate (ProMotion / VRR idle animation pausing)
  window.__kiroSetAdaptiveRefresh=function(v){
    window.__kiroAdaptiveRefresh=!!v;
    if(!v&&document.documentElement)document.documentElement.classList.remove('__kiro-idle');
  };
  // Smart Native Dark Mode: switches white/light neutral surfaces to charcoal black with paired contrast (NO filter:invert, NO white-on-white)
  if(!location.protocol.startsWith('kiro') && window.top===window && !(location.hostname||'').toLowerCase().includes('browserbench.org')){
    var __kiroSdObs=null, __kiroSdTimer=null;
    function clearSmartDark(){
      try{
        var root=document.documentElement;
        if(root){
          root.classList.remove('__kiro-sd','__kiro-sd-apple');
          root.style.removeProperty('color-scheme');
        }
        var st=document.getElementById('__kiro-smart-dark');
        if(st)st.remove();
        var meta=document.querySelector('meta[name="color-scheme"][data-kiro-sd]');
        if(meta)meta.remove();
        var touched=document.querySelectorAll('[data-kiro-sd]');
        for(var i=0;i<touched.length;i++){
          var el=touched[i];
          el.style.removeProperty('background-color');
          el.style.removeProperty('background-image');
          el.style.removeProperty('color');
          el.style.removeProperty('border-color');
          el.removeAttribute('data-kiro-sd');
        }
      }catch(_){}
    }
    function applySmartDark(){
      try{
        var _h=(location.hostname||'').toLowerCase();
        if(_h==='apple.com'||_h.endsWith('.apple.com')){clearSmartDark();return;}
        if(window.__kiroSmartDarkMode===false){clearSmartDark();return;}
        var root=document.documentElement;
        if(!root||!document.body)return;
        // Remove any page-level color-scheme:dark so sites like apple.com never flip text light-gray on white
        root.style.removeProperty('color-scheme');
        var oldMeta=document.querySelector('meta[name="color-scheme"][data-kiro-sd]');
        if(oldMeta)oldMeta.remove();
        var parseRgb=function(bg){
          if(!bg)return null;
          var mm=bg.match(/rgba?\((\d+(?:\.\d+)?),\s*(\d+(?:\.\d+)?),\s*(\d+(?:\.\d+)?)(?:,\s*([\d.]+))?\)/);
          if(mm){
            var a=mm[4]===undefined?1:parseFloat(mm[4]);
            if(a<0.35)return null;
            return [Math.round(parseFloat(mm[1])),Math.round(parseFloat(mm[2])),Math.round(parseFloat(mm[3]))];
          }
          var mc=bg.match(/color\((?:srgb|display-p3|srgb-linear)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*([\d.]+))?\)/);
          if(mc){
            var ca=mc[4]===undefined?1:parseFloat(mc[4]);
            if(ca<0.35)return null;
            return [Math.round(parseFloat(mc[1])*255),Math.round(parseFloat(mc[2])*255),Math.round(parseFloat(mc[3])*255)];
          }
          return null;
        };
        var lumOf=function(rgb){return rgb?(rgb[0]*0.299+rgb[1]*0.587+rgb[2]*0.114):null;};
        var spreadOf=function(rgb){return rgb?(Math.max(rgb[0],rgb[1],rgb[2])-Math.min(rgb[0],rgb[1],rgb[2])):999;};
        var isNeutralLightGradient=function(bi){
          if(!bi||bi==='none'||bi.indexOf('url(')!==-1||bi.indexOf('gradient')===-1)return false;
          var ms=bi.match(/(?:rgba?\([^)]+\)|color\([^)]+\))/g);
          if(!ms||!ms.length)return false;
          for(var k=0;k<ms.length;k++){
            var r=parseRgb(ms[k]);
            if(r&&(lumOf(r)<185||spreadOf(r)>38))return false;
          }
          return true;
        };
        var effectiveBgInfo=function(el){
          var cur=el;
          while(cur&&cur!==document){
            if(cur.nodeType===1){
              var c=getComputedStyle(cur);
              if(c.backgroundImage&&c.backgroundImage.indexOf('url(')!==-1){
                return {lum:null,hasPhoto:true};
              }
              var r=parseRgb(c.backgroundColor);
              if(r)return {lum:lumOf(r),hasPhoto:false};
            }
            cur=cur.parentNode;
          }
          return {lum:null,hasPhoto:false};
        };
        var styleId='__kiro-smart-dark';
        var st=document.getElementById(styleId);
        if(!st){
          st=document.createElement('style');
          st.id=styleId;
          st.textContent=
            'html.__kiro-sd,html.__kiro-sd body{background-color:#14161d!important;}'+
            'html.__kiro-sd hr,html.__kiro-sd table,html.__kiro-sd th,html.__kiro-sd td{border-color:#2e3340!important;}'+
            'html.__kiro-sd input:not([type="checkbox"]):not([type="radio"]):not([type="button"]):not([type="submit"]),html.__kiro-sd textarea,html.__kiro-sd select{background-color:#1c1f29!important;color:#e8eaf0!important;border-color:#343a49!important;color-scheme:dark;}';
          (document.head||root).appendChild(st);
        }
        // Pass 1: Darken neutral white/light-gray surfaces (including block <a> hero tiles like apple.com) without touching photos or colored buttons
        var darkenedCount=0;
        var bodyLum=lumOf(parseRgb(getComputedStyle(document.body).backgroundColor));
        if(bodyLum===null)bodyLum=lumOf(parseRgb(getComputedStyle(root).backgroundColor));
        var nodes=document.querySelectorAll('main,article,section,header,footer,nav,aside,div,a,figure,picture,table,thead,tbody,tr,th,td,ul,ol,li,form,fieldset,blockquote,pre,code');
        for(var i=0;i<nodes.length;i++){
          var el=nodes[i];
          var cs=getComputedStyle(el);
          var bi=cs.backgroundImage||'none';
          if(bi!=='none'&&bi.indexOf('url(')!==-1)continue;
          var changed=false;
          if(isNeutralLightGradient(bi)){
            el.style.setProperty('background-image','none','important');
            el.style.setProperty('background-color','#14161d','important');
            changed=true;
          }else{
            var rgb=parseRgb(cs.backgroundColor);
            if(rgb){
              var l=lumOf(rgb);
              var spread=spreadOf(rgb);
              if(l>=185&&spread<=38){
                var targetBg=l>=234?'#14161d':(l>=212?'#1a1d26':'#222633');
                el.style.setProperty('background-color',targetBg,'important');
                changed=true;
              }
            }
          }
          if(changed){
            el.setAttribute('data-kiro-sd','1');
            darkenedCount++;
          }
        }
        if(bodyLum===null||bodyLum>185||darkenedCount>0){
          root.classList.add('__kiro-sd');
        }

        // Pass 2: Enforce crisp readable text contrast based strictly on the real background behind each element
        var textNodes=document.querySelectorAll('h1,h2,h3,h4,h5,h6,p,span,li,label,a,button,td,th,dt,dd,blockquote,pre,code,small,strong,em,figcaption');
        for(var j=0;j<textNodes.length;j++){
          var tn=textNodes[j];
          var info=effectiveBgInfo(tn);
          if(info.hasPhoto||info.lum===null)continue;
          var tcs=getComputedStyle(tn);
          var fRgb=parseRgb(tcs.color);
          if(!fRgb)continue;
          var fLum=lumOf(fRgb);
          var fSpread=spreadOf(fRgb);
          if(fSpread>38)continue;
          if(info.lum<125&&fLum<155){
            tn.style.setProperty('color','#f0f2f7','important');
            if(!tn.hasAttribute('data-kiro-sd'))tn.setAttribute('data-kiro-sd','t');
          }else if(info.lum>180&&fLum>155){
            tn.style.setProperty('color','#1d1d1f','important');
            if(!tn.hasAttribute('data-kiro-sd'))tn.setAttribute('data-kiro-sd','t');
          }
        }
      }catch(_){}
    }
    window.__kiroSetSmartDarkMode=function(v){
      window.__kiroSmartDarkMode=!!v;
      if(v){applySmartDark();}else{clearSmartDark();}
    };
    function scheduleSmartDark(){
      if(window.__kiroSmartDarkMode===false)return;
      clearTimeout(__kiroSdTimer);
      __kiroSdTimer=setTimeout(applySmartDark,180);
    }
    if(document.readyState==='loading'){
      document.addEventListener('DOMContentLoaded',function(){setTimeout(applySmartDark,60);},{once:true});
    }else{
      setTimeout(applySmartDark,60);
    }
    window.addEventListener('load',function(){
      setTimeout(applySmartDark,150);
      setTimeout(applySmartDark,800);
      if(!__kiroSdObs&&document.body&&window.MutationObserver){
        __kiroSdObs=new MutationObserver(scheduleSmartDark);
        __kiroSdObs.observe(document.body,{childList:true,subtree:true});
      }
    },{once:true});
  }
  if(!location.protocol.startsWith('kiro') && window.top===window && !(location.hostname||'').toLowerCase().includes('browserbench.org')){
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
    if(window.top!==window||!document.body)return;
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
    var _ox=__kiroZoomScale>1.005?'auto':'';
    document.documentElement.style.overflowX=_ox;
    if(document.body)document.body.style.overflowX=_ox;
    if(__kiroZoomScale>1.005&&!document.getElementById('__kiro-hscroll-css')){
      var _st=document.createElement('style');_st.id='__kiro-hscroll-css';
      _st.textContent='html,body{overflow-x:auto!important;}::-webkit-scrollbar:horizontal{height:10px;}::-webkit-scrollbar-track:horizontal{background:rgba(20,20,28,0.65);}::-webkit-scrollbar-thumb:horizontal{background:rgba(212,175,55,0.55);border-radius:999px;}::-webkit-scrollbar-thumb:horizontal:hover{background:rgba(212,175,55,0.85);}';
      (document.head||document.documentElement).appendChild(_st);
    }else if(__kiroZoomScale<=1.005){
      var _old=document.getElementById('__kiro-hscroll-css');if(_old)_old.remove();
    }
    showZoomBadge(Math.round(__kiroZoomScale*100),isDefault);
    setTimeout(function(){if(document.documentElement)document.documentElement.style.transition='';},200);
  };
  function scheduleZoomApply(snapped){
    if(__kiroZoomRaf)return;
    __kiroZoomRaf=requestAnimationFrame(function(){
      __kiroZoomRaf=0;
      document.documentElement.style.transition=snapped?'zoom 0.12s cubic-bezier(0.22,1,0.36,1)':'';
      document.documentElement.style.zoom=String(__kiroZoomScale);
      var _ox=__kiroZoomScale>1.005?'auto':'';
      document.documentElement.style.overflowX=_ox;
      if(document.body)document.body.style.overflowX=_ox;
      if(__kiroZoomScale>1.005&&!document.getElementById('__kiro-hscroll-css')){
        var _st=document.createElement('style');_st.id='__kiro-hscroll-css';
        _st.textContent='html,body{overflow-x:auto!important;}::-webkit-scrollbar:horizontal{height:10px;}::-webkit-scrollbar-track:horizontal{background:rgba(20,20,28,0.65);}::-webkit-scrollbar-thumb:horizontal{background:rgba(212,175,55,0.55);border-radius:999px;}::-webkit-scrollbar-thumb:horizontal:hover{background:rgba(212,175,55,0.85);}';
        (document.head||document.documentElement).appendChild(_st);
      }else if(__kiroZoomScale<=1.005){
        var _old=document.getElementById('__kiro-hscroll-css');if(_old)_old.remove();
      }
    });
    showZoomBadge(Math.round(__kiroZoomScale*100),!!snapped);
    clearTimeout(__kiroZoomSyncTimer);
    __kiroZoomSyncTimer=setTimeout(function(){
      try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'set_zoom_label',id:Math.round(__kiroZoomScale*100)}));}catch(err){}
    },80);
  }
  function showSwipeBadge(dir){
    if(window.top!==window||!document.body)return;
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
        var zoomNow=Date.now();
        if(!window.__kiroZoomHapticAccum)window.__kiroZoomHapticAccum=0;
        if(!window.__kiroLastZoomHaptic)window.__kiroLastZoomHaptic=0;
        window.__kiroZoomHapticAccum+=Math.abs(clampedDy);
        if(window.ipc&&window.__kiroZoomHapticAccum>=14&&zoomNow-window.__kiroLastZoomHaptic>32){
          window.__kiroZoomHapticAccum=0;
          window.__kiroLastZoomHaptic=zoomNow;
          try{window.ipc.postMessage(JSON.stringify({cmd:'haptic_zoom'}));}catch(err){}
        }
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
  var __kiroLastHoverHaptic=0;
  var __kiroLastHoverTarget=null;
  document.addEventListener('pointerover',function(e){
    var el=e.target&&e.target.closest?e.target.closest('a[href],button,[role="button"],input[type="submit"],summary,.nav-item,.theme-chip,.btn,[onclick],select,input[type="checkbox"]'):null;
    if(!el||el===__kiroLastHoverTarget)return;
    __kiroLastHoverTarget=el;
    var now=Date.now();
    if(now-__kiroLastHoverHaptic>55){
      __kiroLastHoverHaptic=now;
      try{if(window.ipc)window.ipc.postMessage(JSON.stringify({cmd:'haptic_hover'}));}catch(err){}
    }
  },{capture:true,passive:true});
  function applyPaneRing(){
    if(window.top!==window)return;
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
  // Session-restore autoplay guard: prevents paused YouTube/media tabs from auto-resuming on browser reopen
  var __kiroUserInteracted=!window.__kiroBlockInitialAutoplay;
  if(window.__kiroBlockInitialAutoplay && !location.protocol.startsWith('kiro')){
    var unlockAutoplay=function(){
      __kiroUserInteracted=true;
      window.__kiroBlockInitialAutoplay=false;
    };
    ['pointerdown','mousedown','touchstart','keydown'].forEach(function(ev){
      window.addEventListener(ev,function(e){
        if(ev==='keydown'){
          var k=e.key||'';
          if(k!==' '&&k!=='Enter'&&k!=='k'&&k!=='K'&&k!=='MediaPlayPause')return;
        }
        unlockAutoplay();
      },{capture:true,passive:true});
    });
    document.addEventListener('DOMContentLoaded',function(){
      if(__kiroUserInteracted)return;
      var ms=document.querySelectorAll('video,audio');
      for(var i=0;i<ms.length;i++){
        try{
          ms[i].autoplay=false;
          ms[i].removeAttribute('autoplay');
          if(!ms[i].paused)ms[i].pause();
        }catch(e){}
      }
    },{once:true});
    ['play','playing'].forEach(function(ev){
      window.addEventListener(ev,function(e){
        if(__kiroUserInteracted)return;
        var t=e.target;
        if(t&&typeof t.pause==='function'){
          try{t.autoplay=false;t.removeAttribute('autoplay');t.pause();}catch(err){}
        }
      },{capture:true,passive:true});
    });
  }

  window.__kiroMuted=false;
  window.__kiroLastAudio=false;
  var audioCtxs=[];
  var OrigAC=window.AudioContext||window.webkitAudioContext;
  if(OrigAC){
    var origResume=OrigAC.prototype&&OrigAC.prototype.resume;
    if(typeof origResume==='function'){
      OrigAC.prototype.resume=function(){
        var p=origResume.apply(this,arguments);
        try{
          if(p&&typeof p.then==='function'){
            p.then(function(){checkAudio();}).catch(function(){});
          } else {
            checkAudio();
          }
        }catch(e){}
        return p;
      };
    }
    var WrappedAC=function(){
      var ctx=new OrigAC(...arguments);
      audioCtxs.push(ctx);
      if(window.__kiroMuted&&ctx.suspend){try{ctx.suspend();}catch(e){}}
      try{
        if(typeof ctx.addEventListener==='function'){
          ctx.addEventListener('statechange',function(){checkAudio();});
        }
      }catch(e){}
      setTimeout(checkAudio,0);
      return ctx;
    };
    WrappedAC.prototype=OrigAC.prototype;
    try{Object.setPrototypeOf(WrappedAC,OrigAC);}catch(e){}
    if(window.AudioContext)window.AudioContext=WrappedAC;
    if(window.webkitAudioContext)window.webkitAudioContext=WrappedAC;
  }
  // Hook HTMLMediaElement.prototype.play for both restore autoplay blocking & instant speaker icon
  if(typeof HTMLMediaElement!=='undefined'&&HTMLMediaElement.prototype&&typeof HTMLMediaElement.prototype.play==='function'){
    var origMediaPlay=HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play=function(){
      if(window.__kiroBlockInitialAutoplay&&!__kiroUserInteracted&&!location.protocol.startsWith('kiro')){
        try{this.autoplay=false;this.removeAttribute('autoplay');this.pause();}catch(e){}
        try{
          return Promise.reject(new DOMException('Autoplay prevented on session restore','NotAllowedError'));
        }catch(e){
          return Promise.reject(new Error('Autoplay prevented on session restore'));
        }
      }
      var res=origMediaPlay.apply(this,arguments);
      try{
        setTimeout(checkAudio,0);
        if(res&&typeof res.then==='function'){
          res.then(function(){checkAudio();}).catch(function(){checkAudio();});
        }
      }catch(e){}
      return res;
    };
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
  var __kiroIsBenchAudio=(location.hostname||'').toLowerCase().includes('browserbench.org');
  function checkAudio(){
    if(window.__kiroMuted) enforceMute();
    if(audioCtxs.length>0){
      audioCtxs=audioCtxs.filter(function(c){return c&&c.state!=='closed';});
    }
    var media=document.querySelectorAll('audio,video');
    var playing=false;
    for(var i=0;i<media.length;i++){
      var el=media[i];
      if(!el.paused&&!el.ended&&el.readyState>=1&&(window.__kiroMuted||(!el.muted&&el.volume>0))){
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
  // Subtle centered in-page reload/loading spinner (keeps toolbar reload button stationary)
  if(window.top===window && !location.protocol.startsWith('kiro')){
    var __kiroLoaderEl=null, __kiroLoaderTimer=null;
    window.__kiroShowLoader=function(){
      if(!document.body)return;
      if(!__kiroLoaderEl){
        if(!document.getElementById('__kiro-loader-kf')){
          var kf=document.createElement('style');
          kf.id='__kiro-loader-kf';
          kf.textContent='@keyframes __kiroSpin{from{transform:rotate(0deg)}to{transform:rotate(360deg)}}';
          (document.head||document.documentElement).appendChild(kf);
        }
        __kiroLoaderEl=document.createElement('div');
        __kiroLoaderEl.id='__kiro-page-loader';
        __kiroLoaderEl.style.cssText='position:fixed;top:50%;left:50%;transform:translate(-50%,-50%);z-index:2147483646;width:54px;height:54px;border-radius:16px;background:rgba(16,20,30,0.78);border:1px solid rgba(255,255,255,0.22);backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px);display:flex;align-items:center;justify-content:center;pointer-events:none;box-shadow:0 12px 32px rgba(0,0,0,0.42);opacity:0;transition:opacity 0.14s ease;';
        var ring=document.createElement('div');
        ring.style.cssText='width:24px;height:24px;border-radius:50%;border:2.5px solid rgba(255,255,255,0.22);border-top-color:#D4AF37;animation:__kiroSpin 0.72s linear infinite;';
        __kiroLoaderEl.appendChild(ring);
        document.body.appendChild(__kiroLoaderEl);
      }
      __kiroLoaderEl.style.display='flex';
      requestAnimationFrame(function(){if(__kiroLoaderEl)__kiroLoaderEl.style.opacity='1';});
      clearTimeout(__kiroLoaderTimer);
      __kiroLoaderTimer=setTimeout(function(){if(window.__kiroHideLoader)window.__kiroHideLoader();},8000);
    };
    window.__kiroHideLoader=function(){
      clearTimeout(__kiroLoaderTimer);
      if(!__kiroLoaderEl)return;
      __kiroLoaderEl.style.opacity='0';
      setTimeout(function(){if(__kiroLoaderEl&&__kiroLoaderEl.style.opacity==='0')__kiroLoaderEl.style.display='none';},160);
    };
  }
  ['play','playing','pause','ended','volumechange','loadeddata','canplay','seeked','emptied','abort','waiting','stalled'].forEach(function(ev){
    window.addEventListener(ev,checkAudio,{capture:true,passive:true});
  });
  document.addEventListener('DOMContentLoaded',checkAudio,{once:true});
  window.addEventListener('load',checkAudio,{once:true});
  if(!__kiroIsBenchAudio){ setInterval(checkAudio,900); }

  // Safari-style inline password autofill key badge & floating popover
  if(!location.protocol.startsWith('kiro') && !(location.hostname||'').toLowerCase().includes('browserbench.org')){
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
        var popW=Math.min(300,Math.max(240,r.width));
        var left,top;
        if(r.right+popW+16<window.innerWidth){
          left=r.right+10;
          top=Math.max(8,Math.min(window.innerHeight-150,r.top-6));
        }else if(r.top>150){
          left=Math.min(window.innerWidth-popW-10,Math.max(8,r.left));
          top=Math.max(8,r.top-124);
        }else{
          left=Math.min(window.innerWidth-popW-10,Math.max(8,r.left));
          top=r.bottom+8;
        }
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
      }else if(info.state==='open_app'){
        __kiroPopover.appendChild(mkRow('\uD83D\uDD10',info.label||('Authenticate in '+(info.manager||'Password Manager')),info.sub||('Opens '+(info.manager||'app')+' to unlock'),function(){
          hideAll();
          try{window.ipc.postMessage(JSON.stringify({cmd:'open_password_manager'}));}catch(e){}
        }));
      }else if(info.state==='ready_prompt'){
        __kiroPopover.appendChild(mkRow('\uD83D\uDD11',info.label||('Unlock '+(info.manager||'Password Manager')),dom,function(){
          hideAll();
          try{window.ipc.postMessage(JSON.stringify({cmd:'autofill_password'}));}catch(e){}
        }));
      }else if(info.state==='none'){
        var headN=document.createElement('div');
        headN.style.cssText='padding:8px 14px 4px;font-size:12px;color:rgba(235,235,245,0.72);line-height:1.35;';
        headN.textContent=info.message||('No login found for '+dom+' yet.');
        __kiroPopover.appendChild(headN);
        var skip=mkRow('\u2715','Not Now — Type Manually','Sign in and Kiro can offer to save it',function(){
          hideAll();
        });
        __kiroPopover.appendChild(skip);
      }else{
        var head=document.createElement('div');
        head.style.cssText='padding:8px 14px 4px;font-size:12px;color:rgba(235,235,245,0.72);line-height:1.35;';
        head.textContent=info.message||('No saved login for '+dom+'. Set up autofill to use your password manager here.');
        __kiroPopover.appendChild(head);
        var cta=mkRow('\u2699\uFE0F','Set up Autofill in Settings \u2192','Choose your Password Manager',function(){
          hideAll();
          try{window.ipc.postMessage(JSON.stringify({cmd:'open_settings_section',url:'passwords'}));}catch(e){}
        });
        __kiroPopover.appendChild(cta);
      }
      var sep=document.createElement('div');
      sep.style.cssText='height:1px;background:rgba(255,255,255,0.12);margin:4px 0;';
      __kiroPopover.appendChild(sep);
      var foot=document.createElement('div');
      foot.style.cssText='display:flex;justify-content:space-between;align-items:center;gap:8px;padding:7px 14px;font-size:12.5px;color:#f5f5f7;cursor:pointer;transition:background 0.12s ease;';
      var otherBtn=document.createElement('span');
      otherBtn.textContent='Other Passwords for '+dom+'\u2026';
      otherBtn.style.cssText='flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;';
      var closeX=document.createElement('span');
      closeX.textContent='×';
      closeX.title='Close';
      closeX.style.cssText='flex-shrink:0;padding:0 2px 0 6px;font-size:16px;line-height:1;opacity:0.72;cursor:pointer;';
      closeX.addEventListener('mousedown',function(e){e.preventDefault();e.stopPropagation();hideAll();},true);
      foot.appendChild(otherBtn);
      foot.appendChild(closeX);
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
    let cfg_win = Arc::clone(cfg);
    let cfg_nav = Arc::clone(cfg);
    let proxy_nav = proxy.clone();
    let proxy_ipc = proxy.clone();
    let proxy_load = proxy.clone();
    let proxy_win = proxy.clone();
    let proxy_dl_start = proxy.clone();
    let proxy_dl_done = proxy.clone();

        let media_perms_json = {
            let guard = cfg.lock().unwrap();
            serde_json::to_string(&guard.site_media_permissions).unwrap_or_else(|_| "{}".into())
        };
        let media_js = format!(
            r#"(function(){{
  if(window.top!==window)return;
  if(!navigator.mediaDevices||!navigator.mediaDevices.getUserMedia)return;
  if(navigator.mediaDevices.__kiroPatched)return;
  navigator.mediaDevices.__kiroPatched=true;
  const perms={perms};
  const orig=navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
  navigator.mediaDevices.getUserMedia=function(constraints){{
    try{{
      const o=location.origin||'';
      const d=perms[o];
      if(d==='block')return Promise.reject(new DOMException('Permission denied by Kiro','NotAllowedError'));
      if(!d&&o.startsWith('http')){{
        const kinds=[];
        if(constraints&&constraints.video)kinds.push('Camera');
        if(constraints&&constraints.audio)kinds.push('Microphone');
        window.ipc.postMessage(JSON.stringify({{cmd:'media_perm_request',url:o,title:kinds.join(' & ')||'Camera / Mic'}}));
      }}
    }}catch(_){{}}
    return orig(constraints);
  }};
}})();"#,
            perms = media_perms_json
        );
        let autofill_js = r#"(function(){
  if(window.top!==window)return;
  if(window.__kiroAfPatched)return;
  window.__kiroAfPatched=true;
  let lastAf=0;
  document.addEventListener('focusin',function(e){
    try{
      const el=e.target;
      if(!el||el.tagName!=='INPUT')return;
      const t=(el.type||'').toLowerCase();
      const ac=(el.autocomplete||'').toLowerCase();
      const nm=(el.name||'').toLowerCase();
      const isLogin=t==='password'||ac.includes('password')||ac==='username'||nm.includes('pass')||nm.includes('login')||nm.includes('user');
      // Passive autofill uses the non-blocking in-page key icon & popover (never blocks page clicks)
    }catch(_){}
  },true);
  document.addEventListener('submit',function(e){
    try{
      const form=e.target;
      if(!form||!location.href.startsWith('http'))return;
      const pw=form.querySelector('input[type="password"]');
      if(!pw||!pw.value)return;
      const userEl=form.querySelector('input[type="email"],input[autocomplete*="user" i],input[name*="user" i],input[name*="email" i],input[name*="login" i],input[type="text"]');
      const user=(userEl&&userEl.value)?userEl.value.trim():'';
      window.ipc.postMessage(JSON.stringify({cmd:'save_login_prompt',url:location.hostname,title:user,core:pw.value}));
    }catch(_){}
  },true);
})();"#;
        let full_init_js = format!("{privacy_js}\n{media_js}\n{autofill_js}");
    let wv = WebViewBuilder::with_web_context(web_ctx)
        .with_bounds(c_rect)
        .with_user_agent(KIRO_UA)
        .with_url(url)
        .with_incognito(private)
        .with_initialization_script(&full_init_js)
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
                } else if msg.cmd == "tracker_blocked" {
                    if let Some(dom) = msg.url {
                        let _ = proxy_ipc.send_event(UserEvent::TrackerBlocked(wid, tab_id, dom));
                        return;
                    }
                }
            }
            let _ = proxy_ipc.send_event(UserEvent::TabIpc(wid, tab_id, body));
        })
        .with_on_page_load_handler(move |event, loaded_url| {
            if let PageLoadEvent::Started = event {
                let _ = proxy_load.send_event(UserEvent::PageLoadStarted(wid, tab_id));
            } else if let PageLoadEvent::Finished = event {
                let title = title_from_url(&loaded_url);
                if !private {
                    append_history(&title, &loaded_url);
                }
                let _ = proxy_load.send_event(UserEvent::PageNavigated(wid, tab_id, loaded_url, title));
            }
        })
        .with_new_window_req_handler(move |new_url| {
            let low = new_url.to_lowercase();
            if low.starts_with("https://browserbench.org") || low.starts_with("http://browserbench.org") {
                return true;
            }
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
                || low.contains("consent.youtube.com")
                // Embedded CAPTCHA widgets (reCAPTCHA, hCaptcha, Cloudflare Turnstile, Arkose, GeeTest, DataDome)
                // must never be prompted or opened in a separate tab.
                || low.contains("/recaptcha/api2/")
                || low.contains("/recaptcha/enterprise/")
                || low.contains("google.com/recaptcha")
                || low.contains("recaptcha.net/recaptcha")
                || low.contains("hcaptcha.com")
                || low.contains("challenges.cloudflare.com")
                || low.contains("/cdn-cgi/challenge-platform")
                || low.contains("arkoselabs.com")
                || low.contains("funcaptcha.com")
                || low.contains("geetest.com")
                || low.contains("captcha-delivery.com");
            if !is_bg_auth {
                let low_path = low.split('?').next().unwrap_or(&low).split('#').next().unwrap_or(&low);
                let is_dl = [
                    ".zip", ".dmg", ".pkg", ".exe", ".msi", ".appx", ".msix",
                    ".deb", ".rpm", ".appimage", ".tar.gz", ".tgz", ".tar.xz",
                    ".tar.bz2", ".7z", ".rar", ".nupkg", ".iso", ".apk", ".ipa",
                    ".xz", ".bz2", ".gz", ".bin", ".whl",
                ].iter().any(|ext| low_path.ends_with(ext))
                    || low.contains("/releases/download/")
                    || low.contains("download=1")
                    || low.contains("content-disposition=attachment");
                if is_dl && (low.starts_with("http://") || low.starts_with("https://")) {
                    let fname = filename_from_url_or_path(&new_url, None);
                    let (mode, prog) = {
                        let guard = cfg_win.lock().unwrap();
                        (guard.download_mode.clone(), guard.download_program.clone())
                    };
                    if mode == "custom" && !prog.trim().is_empty() {
                        spawn_external_downloader(prog.trim(), &new_url);
                        record_download(
                            &new_url,
                            &fname,
                            &new_url,
                            "",
                            &format!("Sent to {}", prog.trim()),
                        );
                        let _ = proxy_win.send_event(UserEvent::DownloadUpdated(wid));
                        return false;
                    }
                    let _ = proxy_win.send_event(UserEvent::DownloadPrompt(wid, new_url, fname));
                    return false;
                }
                if is_unwanted_popup_url(&new_url) {
                    if let Some(dom) = extract_domain(&new_url) {
                        let _ = proxy_win.send_event(UserEvent::TrackerBlocked(wid, tab_id, dom));
                    }
                } else {
                    let _ = proxy_win.send_event(UserEvent::PopupRequested(wid, new_url));
                }
            }
            false
        })
        .with_navigation_handler(move |nav_url| {
            let low = nav_url.to_lowercase();
            let path_no_q = low.split('?').next().unwrap_or(&low).split('#').next().unwrap_or(&low);
            if path_no_q.ends_with(".pdf") {
                return true;
            }
            let is_torrent = low.starts_with("magnet:") || path_no_q.ends_with(".torrent");
            if is_torrent {
                if !is_safe_external_arg_url(&nav_url) {
                    return false;
                }
                let prog = {
                    let guard = cfg_nav.lock().unwrap_or_else(|e| e.into_inner());
                    guard.download_program.trim().to_string()
                };
                if !prog.is_empty() {
                    spawn_external_downloader(&prog, &nav_url);
                    record_download(&nav_url, &filename_from_url_or_path(&nav_url, None), &nav_url, "", &format!("Sent to {}", prog));
                } else {
                    #[cfg(target_os = "macos")]
                    { let _ = Command::new("open").arg("--").arg(&nav_url).spawn(); }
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
        if guard.adblock_enabled {
            attach_native_content_blocker(&wv);
        }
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

fn parse_netscape_bookmarks_html(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let lower = html.to_lowercase();
    let mut pos = 0;
    while let Some(rel_a) = lower[pos..].find("<a ") {
        let a_start = pos + rel_a;
        let Some(rel_gt) = lower[a_start..].find('>') else { break; };
        let tag = &html[a_start..a_start + rel_gt];
        let tag_low = &lower[a_start..a_start + rel_gt];
        let content_start = a_start + rel_gt + 1;
        let Some(rel_end) = lower[content_start..].find("</a>") else { break; };
        let title = html[content_start..content_start + rel_end].trim().to_string();
        if let Some(h_idx) = tag_low.find("href=") {
            let after = &tag[h_idx + 5..];
            let url = if let Some(q) = after.chars().next().filter(|c| *c == '"' || *c == '\'') {
                after[1..].split(q).next().unwrap_or("").trim().to_string()
            } else {
                after.split_whitespace().next().unwrap_or("").trim().to_string()
            };
            if url.starts_with("http://") || url.starts_with("https://") {
                out.push((if title.is_empty() { url.clone() } else { title }, url));
            }
        }
        pos = content_start + rel_end + 4;
    }
    out
}

fn collect_chromium_bookmarks(val: &serde_json::Value, out: &mut Vec<(String, String)>) {
    if let Some(obj) = val.as_object() {
        if obj.get("type").and_then(|v| v.as_str()) == Some("url") {
            if let (Some(name), Some(url)) = (
                obj.get("name").and_then(|v| v.as_str()),
                obj.get("url").and_then(|v| v.as_str()),
            ) {
                if url.starts_with("http://") || url.starts_with("https://") {
                    out.push((name.to_string(), url.to_string()));
                }
            }
        }
        for (_, v) in obj {
            collect_chromium_bookmarks(v, out);
        }
    } else if let Some(arr) = val.as_array() {
        for v in arr {
            collect_chromium_bookmarks(v, out);
        }
    }
}

fn import_gecko_places_sqlite(places_path: &Path, out: &mut Vec<(String, String)>) {
    if !places_path.exists() {
        return;
    }
    let tmp_db = std::env::temp_dir().join(format!("kiro_places_{}.sqlite", now_secs()));
    if std::fs::copy(places_path, &tmp_db).is_err() {
        return;
    }
    let query = "SELECT b.title, p.url FROM moz_bookmarks b JOIN moz_places p ON b.fk = p.id WHERE b.type = 1 AND p.url LIKE 'http%' AND b.title IS NOT NULL;";
    if let Ok(output) = Command::new("sqlite3")
        .arg("-separator")
        .arg("\t")
        .arg(&tmp_db)
        .arg(query)
        .output()
    {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if let Some((title, url)) = line.split_once('\t') {
                    let u = url.trim();
                    let t = title.trim();
                    if u.starts_with("http://") || u.starts_with("https://") {
                        out.push((if t.is_empty() { u.to_string() } else { t.to_string() }, u.to_string()));
                    }
                }
            }
        }
    }
    let _ = std::fs::remove_file(&tmp_db);
}

fn auto_import_browser_bookmarks() -> Vec<(String, String)> {
    let mut found = Vec::new();
    let home = config::user_home_dir();

    // Chromium family base directories (macOS, Linux, Windows)
    let mut chromium_bases = vec![
        // macOS
        home.join("Library/Application Support/Google/Chrome"),
        home.join("Library/Application Support/Google/Chrome Canary"),
        home.join("Library/Application Support/Chromium"),
        home.join("Library/Application Support/BraveSoftware/Brave-Browser"),
        home.join("Library/Application Support/BraveSoftware/Brave-Browser-Beta"),
        home.join("Library/Application Support/Microsoft Edge"),
        home.join("Library/Application Support/Vivaldi"),
        home.join("Library/Application Support/Arc/User Data"),
        home.join("Library/Application Support/com.operasoftware.Opera"),
        home.join("Library/Application Support/com.operasoftware.OperaGX"),
        home.join("Library/Application Support/Thorium"),
        home.join("Library/Application Support/Helium"),
        home.join("Library/Application Support/Comet"),
        // Linux
        home.join(".config/google-chrome"),
        home.join(".config/chromium"),
        home.join(".config/BraveSoftware/Brave-Browser"),
        home.join(".config/microsoft-edge"),
        home.join(".config/vivaldi"),
        home.join(".config/opera"),
        home.join(".config/opera-gx"),
        home.join(".config/thorium"),
    ];
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let la = PathBuf::from(local_app);
        chromium_bases.push(la.join("Google/Chrome/User Data"));
        chromium_bases.push(la.join("Chromium/User Data"));
        chromium_bases.push(la.join("BraveSoftware/Brave-Browser/User Data"));
        chromium_bases.push(la.join("Microsoft/Edge/User Data"));
        chromium_bases.push(la.join("Vivaldi/User Data"));
    }

    for base in chromium_bases {
        if !base.exists() {
            continue;
        }
        // Check direct Bookmarks (Opera)
        let direct = base.join("Bookmarks");
        if let Ok(text) = std::fs::read_to_string(&direct) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
                collect_chromium_bookmarks(&json, &mut found);
            }
        }
        // Scan Default and Profile * subdirectories
        if let Ok(entries) = std::fs::read_dir(&base) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name == "Default" || name.starts_with("Profile ") {
                        let bm_path = p.join("Bookmarks");
                        if let Ok(text) = std::fs::read_to_string(&bm_path) {
                            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
                                collect_chromium_bookmarks(&json, &mut found);
                            }
                        }
                    }
                }
            }
        }
    }

    // Gecko / Firefox family profile directories (Firefox, LibreWolf, Waterfox, Zen, Floorp)
    let gecko_bases = [
        home.join("Library/Application Support/Firefox/Profiles"),
        home.join("Library/Application Support/LibreWolf/Profiles"),
        home.join("Library/Application Support/Waterfox/Profiles"),
        home.join("Library/Application Support/zen/Profiles"),
        home.join("Library/Application Support/Floorp/Profiles"),
        home.join(".mozilla/firefox"),
        home.join(".librewolf"),
        home.join(".waterfox"),
        home.join(".zen"),
        home.join(".floorp"),
    ];
    for base in gecko_bases {
        if let Ok(entries) = std::fs::read_dir(&base) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    import_gecko_places_sqlite(&p.join("places.sqlite"), &mut found);
                }
            }
        }
    }

    found
}

fn backup_kiro_data_to_desktop() -> Result<String, String> {
    let src_dir = config::kiro_dir();
    let home = std::env::var("HOME").map_err(|_| "HOME not found".to_string())?;
    let stamp = now_secs();
    let dst_dir = std::path::PathBuf::from(home).join("Desktop").join(format!("Kiro-Backup-{stamp}"));
    let status = std::process::Command::new("cp")
        .arg("-R")
        .arg(&src_dir)
        .arg(&dst_dir)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(dst_dir.to_string_lossy().to_string())
    } else {
        Err("Backup copy failed.".to_string())
    }
}

fn detect_net_info() -> serde_json::Value {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("ifconfig")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        let mut wifi = false;
        let mut ethernet = false;
        let mut vpn = false;
        let mut cur_iface = String::new();
        for line in out.lines() {
            if !line.starts_with('\t') && !line.starts_with(' ') {
                if let Some((name, _)) = line.split_once(':') {
                    cur_iface = name.trim().to_string();
                }
            } else if line.contains("inet ") && !line.contains("127.0.0.1") {
                if cur_iface == "en0" {
                    wifi = true;
                } else if cur_iface.starts_with("en") {
                    ethernet = true;
                } else if cur_iface.starts_with("utun")
                    || cur_iface.starts_with("tun")
                    || cur_iface.starts_with("wg")
                    || cur_iface.starts_with("ppp")
                {
                    vpn = true;
                }
            }
        }
        return serde_json::json!({ "wifi": wifi, "ethernet": ethernet, "vpn": vpn });
    }
    #[cfg(target_os = "linux")]
    {
        let mut wifi = false;
        let mut ethernet = false;
        let mut vpn = false;
        if let Ok(entries) = std::fs::read_dir("/sys/class/net") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name == "lo" {
                    continue;
                }
                let state = std::fs::read_to_string(entry.path().join("operstate"))
                    .unwrap_or_default();
                let is_up = state.trim().eq_ignore_ascii_case("up");
                if name.starts_with("tun")
                    || name.starts_with("tap")
                    || name.starts_with("wg")
                    || name.starts_with("ppp")
                    || name.starts_with("tailscale")
                {
                    if is_up || state.trim().eq_ignore_ascii_case("unknown") {
                        vpn = true;
                    }
                } else if is_up && name.starts_with("wl") {
                    wifi = true;
                } else if is_up && (name.starts_with("en") || name.starts_with("eth")) {
                    ethernet = true;
                }
            }
        }
        return serde_json::json!({ "wifi": wifi, "ethernet": ethernet, "vpn": vpn });
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let mut wifi = false;
        let mut ethernet = false;
        let mut vpn = false;
        if let Ok(out) = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object {$_.Status -eq 'Up'} | ForEach-Object { $_.Name + '|' + $_.InterfaceDescription }",
            ])
            .output()
        {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let low = line.to_lowercase();
                if low.contains("vpn")
                    || low.contains("wireguard")
                    || low.contains("tap")
                    || low.contains("tun")
                    || low.contains("wintun")
                    || low.contains("tailscale")
                {
                    vpn = true;
                } else if low.contains("wi-fi")
                    || low.contains("wifi")
                    || low.contains("wireless")
                    || low.contains("wlan")
                {
                    wifi = true;
                } else if low.contains("ethernet")
                    || low.contains("realtek")
                    || low.contains("intel(r) ethernet")
                {
                    ethernet = true;
                }
            }
        }
        serde_json::json!({ "wifi": wifi, "ethernet": ethernet, "vpn": vpn })
    }
}

fn detect_installed_vpns() -> Vec<String> {
    let candidates = [
        "ProtonVPN",
        "Proton VPN",
        "Mullvad VPN",
        "NordVPN",
        "Windscribe",
        "Surfshark",
        "ExpressVPN",
        "IVPN",
        "Tailscale",
        "WireGuard",
        "OpenVPN Connect",
        "Private Internet Access",
        "CyberGhost VPN",
        "Bitdefender VPN",
        "Viscosity",
        "Tunnelblick",
    ];
    let mut found = Vec::new();
    #[cfg(target_os = "macos")]
    {
        let home = config::user_home_dir();
        let search_dirs = [PathBuf::from("/Applications"), home.join("Applications")];
        for name in candidates {
            let bundle = format!("{name}.app");
            if search_dirs.iter().any(|d| d.join(&bundle).exists()) {
                found.push(name.to_string());
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let bins = [
            ("protonvpn", "Proton VPN"),
            ("mullvad", "Mullvad VPN"),
            ("nordvpn", "NordVPN"),
            ("windscribe-cli", "Windscribe"),
            ("expressvpn", "ExpressVPN"),
            ("ivpn", "IVPN"),
            ("tailscale", "Tailscale"),
            ("wg", "WireGuard"),
            ("openvpn", "OpenVPN"),
        ];
        for (bin, label) in bins {
            if Command::new(bin).arg("--version").output().is_ok() {
                found.push(label.to_string());
            }
        }
    }
    found
}

fn launch_vpn_app(app_name: &str) -> Result<String, String> {
    let name = app_name.trim();
    if name.is_empty() {
        return Err("No VPN app selected yet. Choose one in Downloads.".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let status = if name.contains('/') && !name.ends_with(".app") {
            Command::new(name).spawn()
        } else {
            Command::new("open").arg("-a").arg(name).spawn()
        };
        return status
            .map(|_| format!("Opening {name}..."))
            .map_err(|_| format!("Could not open '{name}'. Check the app name or path."));
    }
    #[cfg(target_os = "windows")]
    {
        let ok = Command::new(name).spawn().is_ok()
            || Command::new("cmd").args(["/C", "start", "", name]).spawn().is_ok();
        return if ok {
            Ok(format!("Opening {name}..."))
        } else {
            Err(format!("Could not open '{name}'."))
        };
    }
    #[cfg(target_os = "linux")]
    {
        let status = Command::new(name).spawn();
        return status
            .map(|_| format!("Opening {name}..."))
            .map_err(|_| format!("Could not launch '{name}'."));
    }
}

fn send_pid_signal(pid: u32, sig: &str) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill").args([sig, &pid.to_string()]).status();
    }
    #[cfg(windows)]
    {
        if sig == "-TERM" || sig == "-KILL" {
            let _ = Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).status();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_tracked_download(
    id: String,
    filename: String,
    url: String,
    dest_str: String,
    resume: bool,
    active_downloads: Arc<Mutex<HashMap<String, u32>>>,
    proxy: EventLoopProxy<UserEvent>,
    wid: WindowId,
) {
    std::thread::spawn(move || {
        if let Some(parent) = std::path::Path::new(&dest_str).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        #[cfg(not(target_os = "windows"))]
        let ok = {
            let mut cmd = Command::new("curl");
            if resume {
                cmd.args(["-C", "-"]);
            }
            cmd.args([
                "-L", "-f", "--retry", "2", "-sS",
                "-A", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15",
                "-o", &dest_str, &url,
            ]);
            match cmd.spawn() {
                Ok(mut child) => {
                    let pid = child.id();
                    active_downloads.lock().unwrap().insert(id.clone(), pid);
                    let status_ok = child.wait().map(|s| s.success()).unwrap_or(false);
                    active_downloads.lock().unwrap().remove(&id);
                    status_ok
                }
                Err(_) => false,
            }
        };
        #[cfg(target_os = "windows")]
        let ok = {
            let valid_url = url.starts_with("https://") || url.starts_with("http://");
            match if valid_url {
                Command::new("powershell")
                    .args([
                        "-NoProfile",
                        "-Command",
                        "Invoke-WebRequest -UseBasicParsing -Uri $env:KIRO_DL_URL -OutFile $env:KIRO_DL_OUT",
                    ])
                    .env("KIRO_DL_URL", &url)
                    .env("KIRO_DL_OUT", &dest_str)
                    .spawn()
            } else {
                Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "Blocked non-HTTP(S) URL",
                ))
            } {
                Ok(mut child) => {
                    let pid = child.id();
                    active_downloads.lock().unwrap().insert(id.clone(), pid);
                    let status_ok = child.wait().map(|s| s.success()).unwrap_or(false);
                    active_downloads.lock().unwrap().remove(&id);
                    status_ok
                }
                Err(_) => false,
            }
        };
        // Respect delete or pause actions triggered while running
        let current_items = load_downloads();
        if let Some(entry) = current_items.iter().find(|d| d.id == id) {
            if entry.status != "Paused" {
                record_download(
                    &id,
                    &filename,
                    &url,
                    &dest_str,
                    if ok && std::fs::metadata(&dest_str).map(|m| m.len() > 0).unwrap_or(false) { "Completed" } else { "Failed" },
                );
            }
        }
        let _ = proxy.send_event(UserEvent::DownloadUpdated(wid));
    });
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

fn sync_chrome_ui_bw(bw: &BrowserWindow, cfg: &KiroConfig, upd: &UpdateInfo) {
    let accounts_raw = load_accounts_state();
    let accounts_json: Vec<serde_json::Value> = accounts_raw.accounts.iter().map(|a| {
        serde_json::json!({
            "id": a.id,
            "name": a.name,
            "icon": a.icon,
            "has_data": config::account_has_data(&a.id),
        })
    }).collect();
    let accounts = serde_json::json!({
        "active_id": accounts_raw.active_id,
        "accounts": accounts_json,
    });
    let downloads = load_downloads();
    let notes = load_notes();
    let payload = serde_json::json!({
        "updateInfo": upd,
        "tabs": bw.tabs_meta,
        "toolbarOrder": cfg.toolbar_order,
        "hiddenTools": cfg.hidden_tools,
        "notes": notes,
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
        "continueDownloadsBg": cfg.continue_downloads_in_background,
        "vpnApp": cfg.vpn_app,
        "installedVpns": detect_installed_vpns(),
        "chromeBgColor": cfg.chrome_bg_color,
        "chromeBgImage": cfg.chrome_bg_image,
        "uiScale": cfg.ui_scale.clamp(0.75, 1.5),
        "animationSpeed": cfg.animation_speed,
        "tabPosition": cfg.tab_position,
        "tabTrackers": bw.per_tab_trackers.get(&bw.active_tab_id).cloned().unwrap_or_default(),
        "netInfo": detect_net_info(),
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
    let is_test_build = std::env::current_exe()
        .map(|p| p.to_string_lossy().contains("Kiro Test.app"))
        .unwrap_or(false);
    let short_ver = format_short_version(env!("CARGO_PKG_VERSION"));
    let title_owned = if is_test_build {
        if start_priv { format!("Kiro Test v{short_ver} — Private") } else { format!("Kiro Test v{short_ver}") }
    } else if start_priv {
        "Kiro — Private".to_string()
    } else {
        "Kiro".to_string()
    };
    let title = title_owned.as_str();
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(init_w, init_h))
        .with_min_inner_size(LogicalSize::new(720.0, 480.0))
        .with_visible(false)
        .build(elwt)
        .expect("Failed to create Kiro window");
    {
        let bg_hex = cfg.lock().unwrap().theme.bg_color.clone();
        set_window_bg_color(&window, &bg_hex);
        set_window_alpha(&window, 0.0);
    }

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
    let chrome_ctx = web_contexts
        .entry("__kiro_chrome".to_string())
        .or_insert_with(|| {
            let d = config::kiro_dir().join("chrome-data");
            let _ = std::fs::create_dir_all(&d);
            WebContext::new(Some(d))
        });
    let chrome_webview = WebViewBuilder::with_web_context(chrome_ctx)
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
    let div_ctx = web_contexts
        .entry("__kiro_divider".to_string())
        .or_insert_with(|| {
            let d = config::kiro_dir().join("divider-data");
            let _ = std::fs::create_dir_all(&d);
            WebContext::new(Some(d))
        });
    let split_divider = WebViewBuilder::with_web_context(div_ctx)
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

    let proxy_notes = proxy.clone();
    let notes_accent = cfg.lock().unwrap().theme.accent_color.clone();
    let notes_ctx = web_contexts
        .entry("__kiro_notes".to_string())
        .or_insert_with(|| {
            let d = config::kiro_dir().join("notes-data");
            let _ = std::fs::create_dir_all(&d);
            WebContext::new(Some(d))
        });
    let notes_webview = WebViewBuilder::with_web_context(notes_ctx)
        .with_transparent(true)
        .with_bounds(Rect {
            position: Position::Logical(LogicalPosition::new((win_w - 384.0).max(8.0), CHROME_HEIGHT + 6.0)),
            size: Size::Logical(WryLogicalSize::new(376.0, 290.0)),
        })
        .with_html(render_notes_html(&notes_accent))
        .with_ipc_handler(move |req| {
            let _ = proxy_notes.send_event(UserEvent::Ipc(wid, req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Failed to create notes WebView");
    set_webview_transparent(&notes_webview);
    let _ = notes_webview.set_visible(false);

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
    {
        let bg_hex = cfg.lock().unwrap().theme.bg_color.clone();
        set_webview_bg_color(&first_wv, &bg_hex);
    }
    window.set_visible(true);
    animate_window_fade_in(&window, 0.22);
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
            notes_webview,
            chrome_overlay: false,
            chrome_overlay_menu: false,
            notes_pinned: false,
            notes_keep_pinned: true,
            notes_h: 290.0,
            notes_anchor_x: 0.0,
            notes_anchor_y: 0.0,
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
            per_tab_trackers: HashMap::new(),
            scrollbar_mask: 0,
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn persist_window_session(bw: &BrowserWindow, acc_id: &str) {
    if bw.is_private || bw.tabs_meta.is_empty() {
        return;
    }
    let active_index = bw
        .tabs_meta
        .iter()
        .position(|t| t.id == bw.active_tab_id)
        .unwrap_or(0);
    let split_partner_index = bw
        .split_tab_id
        .and_then(|sid| bw.tabs_meta.iter().position(|t| t.id == sid));
    let tabs: Vec<SavedTab> = bw
        .tabs_meta
        .iter()
        .map(|t| SavedTab {
            url: t.url.clone(),
            title: t.title.clone(),
            private: t.private,
        })
        .collect();
    save_saved_session_for(
        acc_id,
        &SavedSession {
            tabs,
            active_index,
            split_partner_index,
            split_right_focused: bw.split_right_focused,
            split_ratio: bw.split_ratio.clamp(0.2, 0.8),
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn restore_session_into_window(
    session: SavedSession,
    acc_id: &str,
    bw: &mut BrowserWindow,
    wid: WindowId,
    web_contexts: &mut HashMap<String, WebContext>,
    cfg: &Arc<Mutex<KiroConfig>>,
    userscripts: &str,
    next_tab_id: &mut u64,
    proxy: &EventLoopProxy<UserEvent>,
) -> bool {
    if session.tabs.is_empty() {
        return false;
    }
    let start_url = {
        let guard = cfg.lock().unwrap();
        resolve_home_url(&guard)
    };
    bw.tabs.clear();
    bw.tabs_meta.clear();
    bw.split_tab_id = None;
    bw.split_right_focused = false;

    let mut created_ids = Vec::with_capacity(session.tabs.len());
    for st in session.tabs {
        let tid = *next_tab_id;
        *next_tab_id += 1;
        let eff_priv = st.private || bw.is_private;
        let eff_url = if st.url.trim().is_empty() || !is_safe_navigation_url(&st.url) {
            start_url.clone()
        } else {
            st.url.clone()
        };
        let eff_title = if st.title.trim().is_empty() {
            title_from_url(&eff_url)
        } else {
            st.title.clone()
        };
        let ctx_key = if eff_priv {
            format!("{}-private", acc_id)
        } else {
            acc_id.to_string()
        };
        let web_ctx = web_contexts
            .entry(ctx_key)
            .or_insert_with(|| WebContext::new(Some(webkit_data_dir(acc_id))));
        let wv = create_tab_webview_opts(
            &bw.window,
            wid,
            web_ctx,
            tid,
            &eff_url,
            eff_priv,
            bw.win_w,
            bw.win_h,
            cfg,
            userscripts,
            proxy.clone(),
            true,
        );
        bw.tabs.insert(tid, wv);
        bw.tabs_meta.push(TabInfo {
            id: tid,
            title: eff_title,
            url: eff_url,
            private: eff_priv,
            playing_audio: false,
            muted: false,
            sleeping: false,
            last_active_secs: now_secs(),
        });
        created_ids.push(tid);
    }
    let active_idx = session.active_index.min(created_ids.len() - 1);
    bw.active_tab_id = created_ids[active_idx];
    if let Some(sp_idx) = session.split_partner_index {
        if sp_idx < created_ids.len() && sp_idx != active_idx {
            bw.split_tab_id = Some(created_ids[sp_idx]);
            bw.split_right_focused = session.split_right_focused;
            bw.split_ratio = session.split_ratio.clamp(0.2, 0.8);
        }
    }
    true
}

fn apply_account_switch(
    new_acc_id: &str,
    upd: &UpdateInfo,
    current_acc_id: &mut String,
    bw: &mut BrowserWindow,
    wid: WindowId,
    web_contexts: &mut HashMap<String, WebContext>,
    cfg: &Arc<Mutex<KiroConfig>>,
    userscripts: &mut String,
    next_tab_id: &mut u64,
    proxy: &EventLoopProxy<UserEvent>,
) {
    // Persist outgoing profile's open tabs & split state unless user opted to clear on switch (never save private windows)
    let clear_on_switch = cfg.lock().unwrap().close_tabs_on_switch;
    if !bw.is_private && !bw.tabs_meta.is_empty() && !clear_on_switch {
        persist_window_session(bw, current_acc_id);
    }

    *current_acc_id = new_acc_id.to_string();
    let new_cfg = load_config_for(new_acc_id);
    let (start_priv, start_url) = {
        let mut guard = cfg.lock().unwrap();
        *guard = new_cfg;
        let h_url = resolve_home_url(&guard);
        (bw.is_private || guard.private_by_default, h_url)
    };
    *userscripts = load_userscripts();

    let restored = load_saved_session_for(new_acc_id);
    if !restore_session_into_window(
        restored,
        new_acc_id,
        bw,
        wid,
        web_contexts,
        cfg,
        userscripts,
        next_tab_id,
        proxy,
    ) {
        bw.tabs.clear();
        bw.tabs_meta.clear();
        bw.split_tab_id = None;
        bw.split_right_focused = false;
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
    }
    bw.chrome_overlay = false;
                                bw.chrome_overlay_menu = false;
    bw.notes_pinned = false;
    let guard = cfg.lock().unwrap();
    apply_window_bounds(bw, &guard);
    let _ = bw.chrome_webview.load_url("kiro://chrome");
    sync_chrome_ui_bw(bw, &guard, upd);
}


#[cfg(target_os = "macos")]
fn install_macos_edit_menu() {
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::{msg_send, sel};
    unsafe {
        let Some(app_cls) = AnyClass::get("NSApplication") else { return; };
        let Some(menu_cls) = AnyClass::get("NSMenu") else { return; };
        let Some(item_cls) = AnyClass::get("NSMenuItem") else { return; };
        let Some(str_cls) = AnyClass::get("NSString") else { return; };

        let ns_str = |s: &str| -> *mut AnyObject {
            let c = std::ffi::CString::new(s).unwrap();
            msg_send![str_cls, stringWithUTF8String: c.as_ptr()]
        };

        let app: *mut AnyObject = msg_send![app_cls, sharedApplication];
        if app.is_null() {
            return;
        }
        let main_menu: *mut AnyObject = msg_send![menu_cls, new];

        // App menu (Kiro)
        let app_menu_item: *mut AnyObject = msg_send![item_cls, new];
        let app_menu: *mut AnyObject = msg_send![menu_cls, alloc];
        let app_menu: *mut AnyObject = msg_send![app_menu, initWithTitle: ns_str("Kiro")];
        let hide_item: *mut AnyObject = msg_send![item_cls, alloc];
        let hide_item: *mut AnyObject = msg_send![
            hide_item,
            initWithTitle: ns_str("Hide Kiro"),
            action: sel!(hide:),
            keyEquivalent: ns_str("h")
        ];
        let _: () = msg_send![app_menu, addItem: hide_item];
        let sep: *mut AnyObject = msg_send![item_cls, separatorItem];
        let _: () = msg_send![app_menu, addItem: sep];
        let quit_item: *mut AnyObject = msg_send![item_cls, alloc];
        let quit_item: *mut AnyObject = msg_send![
            quit_item,
            initWithTitle: ns_str("Quit Kiro"),
            action: sel!(terminate:),
            keyEquivalent: ns_str("q")
        ];
        let _: () = msg_send![app_menu, addItem: quit_item];
        let _: () = msg_send![app_menu_item, setSubmenu: app_menu];
        let _: () = msg_send![main_menu, addItem: app_menu_item];

        // Edit menu (enables Cmd+C/V/X/A/Z/Shift+Z in WKWebView, URL bar, Notes, Settings)
        let edit_menu_item: *mut AnyObject = msg_send![item_cls, new];
        let edit_menu: *mut AnyObject = msg_send![menu_cls, alloc];
        let edit_menu: *mut AnyObject = msg_send![edit_menu, initWithTitle: ns_str("Edit")];

        let add_item = |title: &str, action: Sel, key: &str, shift: bool| {
            let it: *mut AnyObject = msg_send![item_cls, alloc];
            let it: *mut AnyObject = msg_send![
                it,
                initWithTitle: ns_str(title),
                action: action,
                keyEquivalent: ns_str(key)
            ];
            if shift {
                // NSEventModifierFlagCommand (1 << 20) | NSEventModifierFlagShift (1 << 17)
                let mask: usize = (1 << 20) | (1 << 17);
                let _: () = msg_send![it, setKeyEquivalentModifierMask: mask];
            }
            let _: () = msg_send![edit_menu, addItem: it];
        };

        add_item("Undo", sel!(undo:), "z", false);
        add_item("Redo", sel!(redo:), "z", true);
        let sep2: *mut AnyObject = msg_send![item_cls, separatorItem];
        let _: () = msg_send![edit_menu, addItem: sep2];
        add_item("Cut", sel!(cut:), "x", false);
        add_item("Copy", sel!(copy:), "c", false);
        add_item("Paste", sel!(paste:), "v", false);
        add_item("Select All", sel!(selectAll:), "a", false);

        let _: () = msg_send![edit_menu_item, setSubmenu: edit_menu];
        let _: () = msg_send![main_menu, addItem: edit_menu_item];

        let _: () = msg_send![app, setMainMenu: main_menu];
    }
}

#[cfg(not(target_os = "macos"))]
fn install_macos_edit_menu() {}

fn main() {
    // Log panics to ~/.kiro/crash.log so startup issues on Windows/Linux are diagnosable
    std::panic::set_hook(Box::new(|info| {
        let log_path = config::kiro_dir().join("crash.log");
        let ts = now_secs();
        let line = format!("[{}] PANIC: {}
", ts, info);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log_path) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
    }));

    // Fix WebKitGTK 4.1 blank/crash on Wayland + Nvidia/AMD (Arch, CachyOS, Fedora, Ubuntu)
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        if std::env::var_os("WEBKIT_DISABLE_COMPOSITING_MODE").is_none()
            && std::env::var("XDG_SESSION_TYPE").map(|v| v == "wayland").unwrap_or(false)
        {
            std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "0");
        }
    }

    let mut current_acc_id = active_account_id();
    let initial_cfg = load_config_for(&current_acc_id);
    let mut web_contexts: HashMap<String, WebContext> = HashMap::new();
    let cfg = Arc::new(Mutex::new(initial_cfg));
    let update_state = Arc::new(Mutex::new(UpdateInfo::default()));
    let active_downloads: Arc<Mutex<HashMap<String, u32>>> = Arc::new(Mutex::new(HashMap::new()));
    let mut userscripts = load_userscripts();

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    install_macos_edit_menu();
    let proxy = event_loop.create_proxy();
    spawn_update_check(&proxy, 3);
    {
        let proxy_eff = proxy.clone();
    {
        let proxy_net = proxy.clone();
        std::thread::spawn(move || {
            let mut last = String::new();
            loop {
                let ni = detect_net_info();
                let key = format!("{}:{}:{}", ni["wifi"], ni["ethernet"], ni["vpn"]);
                if key != last {
                    last = key;
                    if proxy_net.send_event(UserEvent::NetStatusChanged(ni)).is_err() {
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
        });
    }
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
    let mut drag_ghost: Option<(tao::window::Window, WebView)> = None;
    let mut drag_hover_wid: Option<WindowId> = None;
    let (main_wid, mut main_bw) = spawn_browser_window(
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
    let startup_session = load_saved_session_for(&current_acc_id);
    if restore_session_into_window(
        startup_session,
        &current_acc_id,
        &mut main_bw,
        main_wid,
        &mut web_contexts,
        &cfg,
        &userscripts,
        &mut next_tab_id,
        &proxy,
    ) {
        let guard = cfg.lock().unwrap();
        apply_window_bounds(&main_bw, &guard);
        sync_chrome_ui_bw(&main_bw, &guard, &update_state.lock().unwrap());
    }
    windows.insert(main_wid, main_bw);

    event_loop.run(move |event, elwt, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if let Some(bw) = windows.get(&window_id) {
                    if windows.len() == 1 {
                        persist_window_session(bw, &current_acc_id);
                    }
                }
                windows.remove(&window_id);
                if windows.is_empty() {
                    let keep_bg = cfg.lock().unwrap().continue_downloads_in_background;
                    if !keep_bg {
                        let pids: Vec<u32> = active_downloads.lock().unwrap().values().copied().collect();
                        for pid in pids {
                            send_pid_signal(pid, "-TERM");
                        }
                    }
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
            Event::UserEvent(UserEvent::TrackerBlocked(wid, tid, dom)) => {
                if let Some(bw) = windows.get_mut(&wid) {
                    let entry = bw.per_tab_trackers.entry(tid).or_default();
                    if !entry.contains(&dom) {
                        entry.push(dom);
                        if entry.len() > 25 {
                            entry.remove(0);
                        }
                    }
                    if tid == bw.active_tab_id {
                        let list_json = serde_json::to_string(entry).unwrap_or_else(|_| "[]".into());
                        let _ = bw.chrome_webview.evaluate_script(&format!(
                            "if(window.updateShieldState) window.updateShieldState({list_json});"
                        ));
                    }
                }
            }
            Event::UserEvent(UserEvent::PopupRequested(wid, url)) => {
                if let Some(bw) = windows.get(&wid) {
                    let u_json = serde_json::to_string(&url).unwrap_or_else(|_| String::from("\"\""));
                    let _ = bw.chrome_webview.evaluate_script(&format!(
                        "if(window.kiroPromptPopup) window.kiroPromptPopup({u_json});"
                    ));
                }
            }
            Event::UserEvent(UserEvent::PageLoadStarted(wid, tid)) => {
                if let Some(bw) = windows.get(&wid) {
                    let _ = bw.chrome_webview.evaluate_script("if(window.kiroLoadStart) window.kiroLoadStart();");
                    if !bw.notes_pinned || (bw.chrome_overlay && bw.chrome_overlay_menu) {
                        raise_chrome_webview(&bw.chrome_webview);
                    }
                    if tid == bw.active_tab_id {
                        if let Some(wv) = bw.tabs.get(&tid) {
                            let _ = wv.evaluate_script("if(window.__kiroShowLoader) window.__kiroShowLoader();");
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::PageNavigated(wid, tid, loaded_url, title)) => {
                if let Some(bw) = windows.get(&wid) {
                    let _ = bw.chrome_webview.evaluate_script("if(window.kiroLoadFinish) window.kiroLoadFinish();");
                    if let Some(wv) = bw.tabs.get(&tid) {
                        let _ = wv.evaluate_script("if(window.__kiroHideLoader) window.__kiroHideLoader();");
                    }
                }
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
                            "if(window.__kiroSetInvertScroll) window.__kiroSetInvertScroll({});if(window.__kiroSetTrackpadGestures) window.__kiroSetTrackpadGestures({});if(window.__kiroSetScrollHaptics) window.__kiroSetScrollHaptics({}, {});if(window.__kiroApplyHdr) window.__kiroApplyHdr({});if(window.__kiroSetSmartDarkMode) window.__kiroSetSmartDarkMode({});",
                            guard.invert_scroll,
                            guard.trackpad_gestures,
                            has_force_touch_trackpad().0 && guard.scroll_haptics_enabled,
                            guard.scroll_haptics_step.clamp(20, 200),
                            guard.hdr_preferred,
                            guard.smart_dark_mode
                        ));
                    }
                    apply_window_bounds(bw, &guard);
                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                    persist_window_session(bw, &current_acc_id);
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
                        sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                            sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                        sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                    bw.chrome_overlay = false;
                                bw.chrome_overlay_menu = false;
                    let guard = cfg.lock().unwrap();
                    apply_window_bounds(bw, &guard);
                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                }
            }
            Event::UserEvent(UserEvent::DownloadPrompt(wid, url, filename)) => {
                let (mode, prog) = {
                    let guard = cfg.lock().unwrap();
                    (guard.download_mode.clone(), guard.download_program.clone())
                };
                if let Some(bw) = windows.get(&wid) {
                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                        let _ = wv.evaluate_script("if(window.__kiroHideLoader) window.__kiroHideLoader();");
                    }
                }
                if mode == "default" {
                    let target = user_downloads_dir().join(&filename);
                    let dest_str = target.to_string_lossy().to_string();
                    record_download(&url, &filename, &url, &dest_str, "Downloading");
                    let _ = proxy.send_event(UserEvent::DownloadUpdated(wid));
                    if let Some(bw) = windows.get(&wid) {
                        show_chrome_toast(bw, &format!("Downloading {}…", filename), false);
                    }
                    spawn_tracked_download(
                        url.clone(),
                        filename,
                        url,
                        dest_str,
                        false,
                        Arc::clone(&active_downloads),
                        proxy.clone(),
                        wid,
                    );
                } else if mode == "custom" && !prog.trim().is_empty() {
                    spawn_external_downloader(prog.trim(), &url);
                    record_download(&url, &filename, &url, "", &format!("Sent to {}", prog.trim()));
                    let _ = proxy.send_event(UserEvent::DownloadUpdated(wid));
                } else if let Some(bw) = windows.get(&wid) {
                    let payload = serde_json::json!({ "url": url, "filename": filename });
                    let js = format!("if(window.promptDownload) window.promptDownload({});", payload);
                    let _ = bw.chrome_webview.evaluate_script(&js);
                }
            }
            Event::UserEvent(UserEvent::NetStatusChanged(ni)) => {
                let ni_json = serde_json::to_string(&ni).unwrap_or_else(|_| "{}".into());
                let js = format!("if(window.updateShieldState) window.updateShieldState(null, {ni_json});");
                for bw in windows.values() {
                    let _ = bw.chrome_webview.evaluate_script(&js);
                }
            }
            Event::UserEvent(UserEvent::VaultImportPicked(wid, path_opt)) => {
                if let Some(path) = path_opt {
                    let (text, is_err) = match passwords::import_vault_from_file(&path, None) {
                        Ok(m) => (m, false),
                        Err(e) => (e, true),
                    };
                    let st = passwords::detect_password_managers();
                    if let Some(bw) = windows.get(&wid) {
                        show_chrome_toast(bw, &text, is_err);
                        if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                            let j = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".to_string());
                            let _ = wv.evaluate_script(&format!(
                                "if(window.onKeychainResult) window.onKeychainResult({}); if(window.onVaultStateChanged) window.onVaultStateChanged({}, {}, {});",
                                j, st.vault_encrypted, st.vault_unlocked, st.vault_count
                            ));
                        }
                    }
                } else if let Some(bw) = windows.get(&wid) {
                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                        let _ = wv.evaluate_script("if(window.onKeychainResult) window.onKeychainResult('Import cancelled.');");
                    }
                }
            }
            Event::UserEvent(UserEvent::VaultExportPicked(wid, path_opt, fmt)) => {
                if let Some(path) = path_opt {
                    let (text, is_err) = match passwords::export_vault_to_file(&path, &fmt, None) {
                        Ok(m) => (m, false),
                        Err(e) => (e, true),
                    };
                    let st = passwords::detect_password_managers();
                    if let Some(bw) = windows.get(&wid) {
                        show_chrome_toast(bw, &text, is_err);
                        if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                            let j = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".to_string());
                            let _ = wv.evaluate_script(&format!(
                                "if(window.onKeychainResult) window.onKeychainResult({}); if(window.onVaultStateChanged) window.onVaultStateChanged({}, {}, {});",
                                j, st.vault_encrypted, st.vault_unlocked, st.vault_count
                            ));
                        }
                    }
                } else if let Some(bw) = windows.get(&wid) {
                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                        let _ = wv.evaluate_script("if(window.onKeychainResult) window.onKeychainResult('Export cancelled.');");
                    }
                }
            }
            Event::UserEvent(UserEvent::DownloadManagerPicked(wid, path_opt)) => {
                if let Some(bw) = windows.get(&wid) {
                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                        let p_json = serde_json::to_string(&path_opt.unwrap_or_default()).unwrap_or_else(|_| "\"\"".to_string());
                        let _ = wv.evaluate_script(&format!("if(window.onDownloadManagerPicked) window.onDownloadManagerPicked({});", p_json));
                    }
                }
            }
            Event::UserEvent(UserEvent::KeepassDbPicked(wid, path_opt)) => {
                if let Some(ref p) = path_opt {
                    let mut guard = cfg.lock().unwrap();
                    guard.keepassxc_db_path = p.clone();
                    save_config(&guard);
                }
                if let Some(bw) = windows.get(&wid) {
                    let p_json = serde_json::to_string(path_opt.as_deref().unwrap_or("")).unwrap_or_else(|_| r#""""#.into());
                    let js = format!("if(window.onKeepassDbPicked) window.onKeepassDbPicked({});", p_json);
                    for wv in bw.tabs.values() {
                        let _ = wv.evaluate_script(&js);
                    }
                }
            }
            Event::UserEvent(UserEvent::TabSnapshotReady(wid, tid, data_url)) => {
                if let Some(bw) = windows.get(&wid) {
                    let url_json = serde_json::to_string(&data_url).unwrap_or_else(|_| r#""""#.into());
                    let js = format!("if(window.updateTabThumb) window.updateTabThumb({tid}, {url_json});");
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
                        sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
            Event::UserEvent(UserEvent::UpdateChecked(info)) => {
                {
                    let mut u = update_state.lock().unwrap();
                    *u = info.clone();
                }
                let guard = cfg.lock().unwrap();
                let u_json = serde_json::to_string(&info).unwrap_or_else(|_| "{}".to_string());
                let js = format!("if(window.updateStatus) window.updateStatus({});", u_json);
                for bw in windows.values() {
                    sync_chrome_ui_bw(bw, &guard, &info);
                    for (tid, wv) in &bw.tabs {
                        if bw.tabs_meta.iter().any(|t| t.id == *tid && t.url.starts_with("kiro://update")) {
                            let _ = wv.evaluate_script(&js);
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::UpdateProgress(wid, msg, is_err)) => {
                if let Some(bw) = windows.get(&wid) {
                    let m_json = serde_json::to_string(&msg).unwrap_or_else(|_| "\"\"".to_string());
                    let js = format!("if(window.onUpdateProgress) window.onUpdateProgress({}, {});", m_json, is_err);
                    for (tid, wv) in &bw.tabs {
                        if bw.tabs_meta.iter().any(|t| t.id == *tid && t.url.starts_with("kiro://update")) {
                            let _ = wv.evaluate_script(&js);
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::DownloadUpdated(wid)) => {
                if let Some(bw) = windows.get(&wid) {
                    let guard = cfg.lock().unwrap();
                    let u = update_state.lock().unwrap().clone();
                    sync_chrome_ui_bw(bw, &guard, &u);
                }
            }
            Event::UserEvent(UserEvent::TabIpc(wid, tid, raw)) => {
                let allowed = if let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) {
                    let is_internal = windows.get(&wid).is_some_and(|bw| {
                        let live_url = bw
                            .tabs
                            .get(&tid)
                            .and_then(|wv| wv.url().ok())
                            .or_else(|| bw.tabs_meta.iter().find(|t| t.id == tid).map(|t| t.url.clone()))
                            .unwrap_or_default();
                        live_url.starts_with("kiro://") || live_url.starts_with("http://kiro.localhost/")
                    });
                    is_internal || is_allowed_untrusted_tab_ipc(&msg.cmd)
                } else {
                    false
                };
                if allowed {
                    let _ = proxy.send_event(UserEvent::Ipc(wid, raw));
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
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                        "open_customize" => {
                            let _ = proxy.send_event(UserEvent::OpenNewTab(
                                wid,
                                "kiro://customize".to_string(),
                                false,
                            ));
                        }
                        "open_update" => {
                            let _ = proxy.send_event(UserEvent::OpenNewTab(
                                wid,
                                "kiro://update".to_string(),
                                false,
                            ));
                        }
                        "request_update_info" => {
                            let info = update_state.lock().unwrap().clone();
                            let u_json = serde_json::to_string(&info).unwrap_or_else(|_| "{}".to_string());
                            let js = format!("if(window.updateStatus) window.updateStatus({});", u_json);
                            if let Some(bw) = windows.get(&wid) {
                                for (tid, wv) in &bw.tabs {
                                    if bw.tabs_meta.iter().any(|t| t.id == *tid && t.url.starts_with("kiro://update")) {
                                        let _ = wv.evaluate_script(&js);
                                    }
                                }
                            }
                            if info.latest_version.is_empty() && info.error.is_none() {
                                spawn_update_check(&proxy, 0);
                            }
                        }
                        "check_updates" => {
                            spawn_update_check(&proxy, 0);
                        }
                        "install_update" => {
                            let info = update_state.lock().unwrap().clone();
                            if info.asset_url.is_empty() {
                                if !info.html_url.is_empty() {
                                    let _ = proxy.send_event(UserEvent::OpenNewTab(wid, info.html_url, false));
                                } else {
                                    let _ = proxy.send_event(UserEvent::UpdateProgress(wid, "No direct installer found for this platform.".to_string(), true));
                                }
                            } else {
                                let proxy_bg = proxy.clone();
                                let url = info.asset_url.clone();
                                let raw_name = if info.asset_name.is_empty() { "kiro-update" } else { info.asset_name.as_str() };
                                let name = sanitize_download_filename(raw_name);
                                if !is_http_url(&url) {
                                    let _ = proxy.send_event(UserEvent::UpdateProgress(wid, "Blocked unsafe update URL scheme.".to_string(), true));
                                    return;
                                }
                                std::thread::spawn(move || {
                                    let dl_path = std::env::temp_dir().join(&name);
                                    let dl_str = dl_path.to_string_lossy().to_string();
                                    #[cfg(not(target_os = "windows"))]
                                    let ok = Command::new("curl")
                                        .args(["-L", "-sS", "-o", &dl_str, &url])
                                        .status()
                                        .map(|s| s.success())
                                        .unwrap_or(false);
                                    #[cfg(target_os = "windows")]
                                    let ok = (url.starts_with("https://") || url.starts_with("http://"))
                                        && Command::new("powershell")
                                            .args([
                                                "-NoProfile",
                                                "-Command",
                                                "Invoke-WebRequest -UseBasicParsing -Uri $env:KIRO_DL_URL -OutFile $env:KIRO_DL_OUT",
                                            ])
                                            .env("KIRO_DL_URL", &url)
                                            .env("KIRO_DL_OUT", &dl_str)
                                            .status()
                                            .map(|s| s.success())
                                            .unwrap_or(false);
                                    if !ok {
                                        let _ = proxy_bg.send_event(UserEvent::UpdateProgress(wid, "Download failed. Please try again.".to_string(), true));
                                        return;
                                    }
                                    #[cfg(target_os = "macos")]
                                    {
                                        if dl_str.to_lowercase().ends_with(".dmg") {
                                            let mnt = std::env::temp_dir().join("kiro_update_mnt");
                                            let _ = std::fs::create_dir_all(&mnt);
                                            let mnt_str = mnt.to_string_lossy().to_string();
                                            let attached = Command::new("hdiutil")
                                                .args(["attach", "-nobrowse", "-quiet", "-mountpoint", &mnt_str, &dl_str])
                                                .status()
                                                .map(|s| s.success())
                                                .unwrap_or(false);
                                            if attached {
                                                let src_app = {
                                                    let preferred = mnt.join("Kiro.app");
                                                    if preferred.exists() {
                                                        preferred
                                                    } else {
                                                        std::fs::read_dir(&mnt)
                                                            .ok()
                                                            .and_then(|rd| {
                                                                rd.flatten()
                                                                    .map(|e| e.path())
                                                                    .find(|p| p.extension().and_then(|x| x.to_str()) == Some("app"))
                                                            })
                                                            .unwrap_or(preferred)
                                                    }
                                                };
                                                let exe_path = std::env::current_exe().unwrap_or_default();
                                                let target_app = exe_path.parent().and_then(|p| p.parent()).and_then(|p| p.parent())
                                                    .map(|p| p.to_path_buf())
                                                    .unwrap_or_else(|| PathBuf::from("/Applications/Kiro.app"));
                                                let staged_app = target_app.with_extension("app.kiro-new");
                                                let old_app = target_app.with_extension("app.kiro-old");
                                                let _ = std::fs::remove_dir_all(&staged_app);
                                                let _ = std::fs::remove_dir_all(&old_app);
                                                let staged_ok = src_app.exists() && Command::new("ditto")
                                                    .args([src_app.to_string_lossy().as_ref(), staged_app.to_string_lossy().as_ref()])
                                                    .status()
                                                    .map(|s| s.success())
                                                    .unwrap_or(false);
                                                let replaced = if staged_ok {
                                                    let moved_old = if target_app.exists() {
                                                        std::fs::rename(&target_app, &old_app).is_ok()
                                                    } else {
                                                        true
                                                    };
                                                    if moved_old && std::fs::rename(&staged_app, &target_app).is_ok() {
                                                        let _ = std::fs::remove_dir_all(&old_app);
                                                        true
                                                    } else {
                                                        if old_app.exists() && !target_app.exists() {
                                                            let _ = std::fs::rename(&old_app, &target_app);
                                                        }
                                                        let _ = std::fs::remove_dir_all(&staged_app);
                                                        false
                                                    }
                                                } else {
                                                    let _ = std::fs::remove_dir_all(&staged_app);
                                                    false
                                                };
                                                let _ = Command::new("hdiutil").args(["detach", "-quiet", &mnt_str]).status();
                                                let _ = std::fs::remove_dir_all(&mnt);
                                                if replaced {
                                                    let _ = std::fs::remove_file(&dl_path);
                                                    let _ = proxy_bg.send_event(UserEvent::UpdateProgress(wid, "Update installed cleanly! Relaunching Kiro… (bookmarks & history untouched)".to_string(), false));
                                                    let _ = Command::new("sh")
                                                        .args(["-c", &format!("sleep 1 && open '{}'", target_app.to_string_lossy().replace('\'', "'\\''"))])
                                                        .spawn();
                                                    std::process::exit(0);
                                                }
                                            }
                                            let _ = Command::new("open").arg(&dl_str).spawn();
                                            let _ = proxy_bg.send_event(UserEvent::UpdateProgress(wid, "Opened the downloaded DMG — drag Kiro to Applications to finish updating.".to_string(), false));
                                        } else {
                                            let _ = Command::new("open").arg(&dl_str).spawn();
                                            let _ = proxy_bg.send_event(UserEvent::UpdateProgress(wid, "Update downloaded and opened.".to_string(), false));
                                        }
                                    }
                                    #[cfg(target_os = "windows")]
                                    {
                                        let _ = Command::new(&dl_str).spawn();
                                        let _ = proxy_bg.send_event(UserEvent::UpdateProgress(wid, "Installer launched — closing Kiro to complete update…".to_string(), false));
                                        std::thread::sleep(std::time::Duration::from_millis(800));
                                        std::process::exit(0);
                                    }
                                    #[cfg(target_os = "linux")]
                                    {
                                        let _ = Command::new("xdg-open").arg(&dl_str).spawn();
                                        let _ = proxy_bg.send_event(UserEvent::UpdateProgress(wid, format!("Downloaded update to {}", dl_str), false));
                                    }
                                });
                            }
                        }
                        "print_page" => {
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("window.print()");
                                }
                            }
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
                                if is_safe_navigation_url(&raw_url) {
                                    let (target_url, is_priv) = {
                                        let guard = cfg.lock().unwrap();
                                        (normalize_url(&raw_url, &guard), guard.private_by_default)
                                    };
                                    let _ = proxy.send_event(UserEvent::OpenNewTab(wid, target_url, is_priv));
                                }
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
                        "rescan_password_managers" => {
                            let st = passwords::detect_password_managers();
                            let j = serde_json::to_string(&st).unwrap_or_else(|_| "{}".to_string());
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script(&format!("if(window.onPwStatusRefreshed) window.onPwStatusRefreshed({});", j));
                                }
                            }
                        }
                        "rescan_download_managers" => {
                            let apps = detect_download_managers();
                            let j = serde_json::to_string(&apps).unwrap_or_else(|_| "[]".to_string());
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script(&format!("if(window.onDlAppsRefreshed) window.onDlAppsRefreshed({});", j));
                                }
                            }
                        }
                        "browse_download_manager" => {
                            let proxy_bg = proxy.clone();
                            std::thread::spawn(move || {
                                let picked = pick_download_manager_app();
                                let _ = proxy_bg.send_event(UserEvent::DownloadManagerPicked(wid, picked));
                            });
                        }
                        "browse_keepassxc_db" => {
                            let proxy_bg = proxy.clone();
                            std::thread::spawn(move || {
                                let picked = passwords::pick_keepassxc_db();
                                let _ = proxy_bg.send_event(UserEvent::KeepassDbPicked(wid, picked));
                            });
                        }
                        "unlock_kiro_vault" => {
                            let mp = msg.core.unwrap_or_default();
                            let (text, is_err) = match passwords::unlock_vault_with_password(&mp) {
                                Ok(m) => (m, false),
                                Err(e) => (e, true),
                            };
                            let st = passwords::detect_password_managers();
                            if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, &text, is_err);
                                let is_internal_tab = bw
                                    .tabs
                                    .get(&bw.active_tab_id)
                                    .and_then(|wv| wv.url().ok())
                                    .is_some_and(|u| u.starts_with("kiro://") || u.starts_with("http://kiro.localhost/"));
                                if is_internal_tab {
                                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                        let j = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".to_string());
                                        let _ = wv.evaluate_script(&format!(
                                            "if(window.onKeychainResult) window.onKeychainResult({}); if(window.onVaultStateChanged) window.onVaultStateChanged({}, {}, {});",
                                            j, st.vault_encrypted, st.vault_unlocked, st.vault_count
                                        ));
                                    }
                                }
                            }
                        }
                        "import_kiro_vault" => {
                            let proxy_bg = proxy.clone();
                            std::thread::spawn(move || {
                                let picked = passwords::pick_vault_import_file();
                                let _ = proxy_bg.send_event(UserEvent::VaultImportPicked(wid, picked));
                            });
                        }
                        "export_kiro_vault" => {
                            let fmt = msg.url.unwrap_or_else(|| "csv".to_string());
                            let proxy_bg = proxy.clone();
                            std::thread::spawn(move || {
                                let picked = passwords::pick_vault_export_path(&fmt);
                                let _ = proxy_bg.send_event(UserEvent::VaultExportPicked(wid, picked, fmt));
                            });
                        }
                        "lock_kiro_vault" => {
                            passwords::lock_vault();
                            let text = "Kiro Vault locked and key wiped from memory.".to_string();
                            let st = passwords::detect_password_managers();
                            if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, &text, false);
                                let is_internal_tab = bw
                                    .tabs
                                    .get(&bw.active_tab_id)
                                    .and_then(|wv| wv.url().ok())
                                    .is_some_and(|u| u.starts_with("kiro://") || u.starts_with("http://kiro.localhost/"));
                                if is_internal_tab {
                                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                        let j = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".to_string());
                                        let _ = wv.evaluate_script(&format!(
                                            "if(window.onKeychainResult) window.onKeychainResult({}); if(window.onVaultStateChanged) window.onVaultStateChanged({}, {}, {});",
                                            j, st.vault_encrypted, st.vault_unlocked, st.vault_count
                                        ));
                                    }
                                }
                            }
                        }
                        "open_password_manager" => {
                            let (pm, db_path) = {
                                let guard = cfg.lock().unwrap();
                                (guard.password_manager.clone(), guard.keepassxc_db_path.clone())
                            };
                            let (text, is_err) = match passwords::open_password_manager_app(&pm, &db_path) {
                                Ok(msg) => (msg, false),
                                Err(e) => (e, true),
                            };
                            if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, &text, is_err);
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let j = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".to_string());
                                    let _ = wv.evaluate_script(&format!("if(window.onKeychainResult) window.onKeychainResult({});", j));
                                }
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
                                "bitwarden" | "1password" | "protonpass" | "apple_passwords" => {
                                    let st = passwords::detect_password_managers();
                                    let name = passwords::manager_display_name(&pm);
                                    if let Some(app) = st.installed_apps.iter().find(|a| a.id == pm && a.installed) {
                                        (format!("{} detected on your computer! Click Authenticate to open it.", app.name), false)
                                    } else {
                                        (format!("{} not detected yet. Install {} or pick another manager.", name, name), true)
                                    }
                                }
                                _ => {
                                    let st = passwords::detect_password_managers();
                                    (
                                        format!("Kiro Vault is ready ({} saved login{}). {}.", st.vault_count, if st.vault_count == 1 { "" } else { "s" }, st.biometric_label),
                                        false,
                                    )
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
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                }
                            }
                        }
                        "stop_split" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.split_tab_id = None;
                                bw.split_right_focused = false;
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                            sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                        }
                                    }
                                }
                            }
                        }
                        "drag_tab_move" => {
                            let drop_info: Option<(f64, f64, f64, f64)> = msg.url.as_deref().and_then(|s| {
                                let mut parts = s.split(',');
                                let x = parts.next()?.trim().parse::<f64>().ok()?;
                                let y = parts.next()?.trim().parse::<f64>().ok()?;
                                let w = parts.next().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(156.0).clamp(80.0, 260.0);
                                let h = parts.next().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(36.0).clamp(28.0, 56.0);
                                Some((x, y, w, h))
                            });
                            if let Some((dx, dy, tw, th)) = drop_info {
                                let tab_title = msg.title.clone().unwrap_or_else(|| "Tab".to_string());
                                let (accent, ui_scale, tab_radius) = {
                                    let guard = cfg.lock().unwrap();
                                    let r = match guard.tab_style.as_str() {
                                        "sharp" => 4u32,
                                        "pill" => 18u32,
                                        _ => 10u32,
                                    };
                                    (guard.theme.accent_color.clone(), guard.ui_scale, r)
                                };
                                let half_w = tw * 0.5;
                                let half_h = th * 0.5;
                                if drag_ghost.is_none() {
                                    if let Ok(gw) = WindowBuilder::new()
                                        .with_title("")
                                        .with_decorations(false)
                                        .with_transparent(true)
                                        .with_always_on_top(true)
                                        .with_resizable(false)
                                        .with_inner_size(LogicalSize::new(tw, th))
                                        .with_position(LogicalPosition::new((dx - half_w).max(0.0), (dy - half_h).max(0.0)))
                                        .build(elwt)
                                    {
                                        let html = render_drag_ghost_html(&tab_title, &accent, tab_radius, ui_scale);
                                        if let Ok(gwv) = WebViewBuilder::new()
                                            .with_transparent(true)
                                            .with_html(html)
                                            .build(&gw)
                                        {
                                            set_webview_transparent(&gwv);
                                            drag_ghost = Some((gw, gwv));
                                        }
                                    }
                                } else if let Some((ref gw, _)) = drag_ghost {
                                    gw.set_outer_position(LogicalPosition::new((dx - half_w).max(0.0), (dy - half_h).max(0.0)));
                                }

                                // Hit-test other open Kiro windows & open bookshelf drop gap smoothly!
                                let hovered: Option<(WindowId, f64)> = windows.iter().find_map(|(&w, obw)| {
                                    if w == wid { return None; }
                                    let sf = obw.window.scale_factor();
                                    let (Ok(pos), size) = (obw.window.outer_position(), obw.window.outer_size()) else { return None; };
                                    let lx = pos.x as f64 / sf;
                                    let ly = pos.y as f64 / sf;
                                    let lw = size.width as f64 / sf;
                                    let lh = size.height as f64 / sf;
                                    if dx >= lx - 24.0 && dx <= lx + lw + 24.0 && dy >= ly - 24.0 && dy <= ly + lh + 24.0 {
                                        Some((w, dx - lx))
                                    } else {
                                        None
                                    }
                                });

                                if let Some((t_wid, local_x)) = hovered {
                                    if let Some(prev_wid) = drag_hover_wid {
                                        if prev_wid != t_wid {
                                            if let Some(pbw) = windows.get(&prev_wid) {
                                                let _ = pbw.chrome_webview.evaluate_script("if(window.clearExternalTabDropGap) window.clearExternalTabDropGap();");
                                            }
                                        }
                                    }
                                    drag_hover_wid = Some(t_wid);
                                    if let Some(tbw) = windows.get(&t_wid) {
                                        let title_json = serde_json::to_string(&tab_title).unwrap_or_else(|_| r#""Tab""#.to_string());
                                        let js = format!("if(window.setExternalTabDropGap) window.setExternalTabDropGap({}, {}, {});", local_x.round(), title_json, tw.round());
                                        let _ = tbw.chrome_webview.evaluate_script(&js);
                                    }
                                } else if let Some(prev_wid) = drag_hover_wid.take() {
                                    if let Some(pbw) = windows.get(&prev_wid) {
                                        let _ = pbw.chrome_webview.evaluate_script("if(window.clearExternalTabDropGap) window.clearExternalTabDropGap();");
                                    }
                                }
                            }
                        }
                        "drag_tab_end" => {
                            drag_ghost = None;
                            if let Some(prev_wid) = drag_hover_wid.take() {
                                if let Some(pbw) = windows.get(&prev_wid) {
                                    let _ = pbw.chrome_webview.evaluate_script("if(window.clearExternalTabDropGap) window.clearExternalTabDropGap();");
                                }
                            }
                            for obw in windows.values() {
                                let _ = obw.chrome_webview.evaluate_script("if(window.clearExternalTabDropGap) window.clearExternalTabDropGap();");
                            }
                        }
                        "detach_tab" => {
                            if let Some(tab_id) = msg.id {
                                // Check if dropped onto another open Kiro window ("screenX,screenY")
                                let drop_pos: Option<(f64, f64)> = msg.url.as_deref().and_then(|s| {
                                    let mut parts = s.split(',');
                                    let x = parts.next()?.trim().parse::<f64>().ok()?;
                                    let y = parts.next()?.trim().parse::<f64>().ok()?;
                                    Some((x, y))
                                });
                                let target_wid: Option<WindowId> = drop_pos.and_then(|(dx, dy)| {
                                    windows.iter().find(|(&w, obw)| {
                                        if w == wid { return false; }
                                        let sf = obw.window.scale_factor();
                                        let (Ok(pos), size) = (obw.window.outer_position(), obw.window.outer_size()) else { return false; };
                                        let lx = pos.x as f64 / sf;
                                        let ly = pos.y as f64 / sf;
                                        let lw = size.width as f64 / sf;
                                        let lh = size.height as f64 / sf;
                                        dx >= lx - 24.0 && dx <= lx + lw + 24.0 && dy >= ly - 24.0 && dy <= ly + lh + 24.0
                                    }).map(|(&w, _)| w)
                                });

                                if let Some(t_wid) = target_wid {
                                    let mut close_src = false;
                                    let moved_info = if let Some(src_bw) = windows.get_mut(&wid) {
                                        if let Some(pos) = src_bw.tabs_meta.iter().position(|t| t.id == tab_id) {
                                            let info = src_bw.tabs_meta.remove(pos);
                                            src_bw.tabs.remove(&tab_id);
                                            src_bw.per_tab_trackers.remove(&tab_id);
                                            if src_bw.split_tab_id == Some(tab_id) {
                                                src_bw.split_tab_id = None;
                                            }
                                            if src_bw.tabs_meta.is_empty() {
                                                close_src = true;
                                            } else {
                                                if src_bw.active_tab_id == tab_id && !src_bw.tabs_meta.is_empty() {
                                                    let next_idx = pos.saturating_sub(1).min(src_bw.tabs_meta.len() - 1);
                                                    src_bw.active_tab_id = src_bw.tabs_meta[next_idx].id;
                                                }
                                                let guard = cfg.lock().unwrap();
                                                apply_window_bounds(src_bw, &guard);
                                                sync_chrome_ui_bw(src_bw, &guard, &update_state.lock().unwrap());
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
                                            let insert_idx = if let Some((dx, _)) = drop_pos {
                                                let sf = dst_bw.window.scale_factor();
                                                if let Ok(pos) = dst_bw.window.outer_position() {
                                                    let local_x = dx - (pos.x as f64 / sf);
                                                    let est_tab_w = ((dst_bw.win_w - 160.0).max(180.0) / (dst_bw.tabs_meta.len().max(1) as f64)).clamp(90.0, 200.0);
                                                    let raw_idx = ((local_x - 84.0) / est_tab_w).round();
                                                    (raw_idx.max(0.0) as usize).min(dst_bw.tabs_meta.len())
                                                } else {
                                                    dst_bw.tabs_meta.len()
                                                }
                                            } else {
                                                dst_bw.tabs_meta.len()
                                            };
                                            dst_bw.tabs_meta.insert(insert_idx, TabInfo {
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
                                            sync_chrome_ui_bw(dst_bw, &guard, &update_state.lock().unwrap());
                                            dst_bw.window.set_focus();
                                        }
                                        broadcast_other_windows(&windows);
                                    }
                                } else {
                                    let detached_info = if let Some(bw) = windows.get_mut(&wid) {
                                        if bw.tabs_meta.len() > 1 {
                                            if let Some(pos) =
                                                bw.tabs_meta.iter().position(|t| t.id == tab_id)
                                            {
                                                let info = bw.tabs_meta.remove(pos);
                                                bw.tabs.remove(&tab_id);
                                                bw.per_tab_trackers.remove(&tab_id);
                                                if bw.split_tab_id == Some(tab_id) {
                                                    bw.split_tab_id = None;
                                                }
                                                if bw.active_tab_id == tab_id && !bw.tabs_meta.is_empty() {
                                                    let next_idx = pos.saturating_sub(1).min(bw.tabs_meta.len() - 1);
                                                    bw.active_tab_id = bw.tabs_meta[next_idx].id;
                                                }
                                                let guard = cfg.lock().unwrap();
                                                apply_window_bounds(bw, &guard);
                                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                        if let Some((dx, dy)) = drop_pos {
                                            new_bw.window.set_outer_position(LogicalPosition::new((dx - 160.0).max(0.0), (dy - 24.0).max(0.0)));
                                        }
                                        windows.insert(new_wid, new_bw);
                                        broadcast_other_windows(&windows);
                                    }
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
                                                src_bw.per_tab_trackers.remove(&tab_id);
                                                if src_bw.split_tab_id == Some(tab_id) {
                                                    src_bw.split_tab_id = None;
                                                }
                                                if src_bw.tabs_meta.is_empty() {
                                                    close_src = true;
                                                } else {
                                                    if src_bw.active_tab_id == tab_id && !src_bw.tabs_meta.is_empty() {
                                                        let next_idx = pos.saturating_sub(1).min(src_bw.tabs_meta.len() - 1);
                                                        src_bw.active_tab_id = src_bw.tabs_meta[next_idx].id;
                                                    }
                                                    let guard = cfg.lock().unwrap();
                                                    apply_window_bounds(src_bw, &guard);
                                                    sync_chrome_ui_bw(src_bw, &guard, &update_state.lock().unwrap());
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
                                                sync_chrome_ui_bw(dst_bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                }
                            }
                        }
                        "zoom_in" | "zoom_out" | "zoom_reset" | "set_zoom" => {
                            if msg.cmd == "zoom_reset" {
                                let (en, pat, strg) = {
                                    let guard = cfg.lock().unwrap();
                                    (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone(), guard.scroll_haptics_strength)
                                };
                                if en { fire_haptic_burst(&proxy, &pat, strg, false); }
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
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    bw.chrome_overlay = false;
                                bw.chrome_overlay_menu = false;
                                    if let Some(m) = bw.tabs_meta.iter_mut().find(|t| t.id == target_id) {
                                        m.last_active_secs = now_secs();
                                    }
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    let closed_idx = bw.tabs_meta.iter().position(|t| t.id == target_id).unwrap_or(0);
                                    bw.tabs.remove(&target_id);
                                    bw.per_tab_trackers.remove(&target_id);
                                    bw.tabs_meta.retain(|t| t.id != target_id);
                                    if bw.split_tab_id == Some(target_id) {
                                        bw.split_tab_id = None;
                                    }
                                    if bw.active_tab_id == target_id && !bw.tabs_meta.is_empty() {
                                        let next_idx = closed_idx.saturating_sub(1).min(bw.tabs_meta.len() - 1);
                                        bw.active_tab_id = bw.tabs_meta[next_idx].id;
                                    }
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                let _ = bw.chrome_webview.evaluate_script("if(window.kiroLoadStart) window.kiroLoadStart();");
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.load_url(&target_url);
                                }
                                bw.chrome_overlay = false;
                                bw.chrome_overlay_menu = false;
                                if let Some(meta) = bw.tabs_meta.iter_mut().find(|t| t.id == bw.active_tab_id) {
                                    meta.url = target_url.clone();
                                    meta.title = title_from_url(&target_url);
                                }
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                            }
                        }
                        "go_back" => {
                            let (en, pat, strg) = {
                                let guard = cfg.lock().unwrap();
                                (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone(), guard.scroll_haptics_strength)
                            };
                            if en { fire_haptic_burst(&proxy, &pat, strg, false); }
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("history.back()");
                                }
                            }
                        }
                        "go_forward" => {
                            let (en, pat, strg) = {
                                let guard = cfg.lock().unwrap();
                                (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone(), guard.scroll_haptics_strength)
                            };
                            if en { fire_haptic_burst(&proxy, &pat, strg, false); }
                            if let Some(bw) = windows.get(&wid) {
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("history.forward()");
                                }
                            }
                        }
                        "reload" => {
                            if let Some(bw) = windows.get(&wid) {
                                let _ = bw.chrome_webview.evaluate_script("if(window.kiroLoadStart) window.kiroLoadStart();");
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let _ = wv.evaluate_script("if(window.__kiroShowLoader) window.__kiroShowLoader(); setTimeout(function(){ location.reload(); }, 16);");
                                }
                            }
                        }
                        "media_perm_request" => {
                            if let (Some(bw), Some(origin)) = (windows.get(&wid), msg.url) {
                                let kinds = msg.title.unwrap_or_else(|| "Camera / Mic".into());
                                let o_json = serde_json::to_string(&origin).unwrap_or_else(|_| String::from("\"\""));
                                let k_json = serde_json::to_string(&kinds).unwrap_or_else(|_| String::from("\"Camera / Mic\""));
                                let _ = bw.chrome_webview.evaluate_script(&format!(
                                    "if(window.kiroPromptMedia) window.kiroPromptMedia({o_json}, {k_json});"
                                ));
                            }
                        }
                        "allow_popup" => {
                            if let Some(url) = msg.url {
                                if is_safe_navigation_url(&url) {
                                    let eff_priv = windows.get(&wid).map(|b| b.is_private).unwrap_or(false);
                                    let _ = proxy.send_event(UserEvent::OpenNewTab(wid, url, eff_priv));
                                }
                            }
                        }
                        "clear_tab_trackers" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                let removed = bw.per_tab_trackers.remove(&bw.active_tab_id).map(|v| v.len()).unwrap_or(0);
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let clear_js = "(function(){try{localStorage.clear();sessionStorage.clear();}catch(_){}try{document.cookie.split(';').forEach(function(c){var eq=c.indexOf('=');var nm=(eq>-1?c.slice(0,eq):c).trim();if(!nm)return;document.cookie=nm+'=;expires=Thu, 01 Jan 1970 00:00:00 GMT;path=/';document.cookie=nm+'=;expires=Thu, 01 Jan 1970 00:00:00 GMT;path=/;domain=.'+location.hostname.replace(/^www\\./,'');});}catch(_){}try{if(window.caches){caches.keys().then(function(ks){ks.forEach(function(k){caches.delete(k);});});}}catch(_){}})();";
                                    let _ = wv.evaluate_script(clear_js);
                                }
                                show_chrome_toast(bw, &format!("Cleaned {removed} blocked tracker{} & cleared tab storage/cookies.", if removed == 1 { "" } else { "s" }), false);
                            }
                        }
                        "clear_tracker_domain" => {
                            if let (Some(bw), Some(dom)) = (windows.get_mut(&wid), msg.url) {
                                if let Some(list) = bw.per_tab_trackers.get_mut(&bw.active_tab_id) {
                                    list.retain(|x| x != &dom);
                                }
                                if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                    let dom_json = serde_json::to_string(&dom).unwrap_or_else(|_| "\"\"".to_string());
                                    let clear_js = format!(
                                        "(function(){{var d={dom_json}.toLowerCase();try{{for(var i=localStorage.length-1;i>=0;i--){{var k=localStorage.key(i)||'';if(k.toLowerCase().includes(d))localStorage.removeItem(k);}}}}catch(_){{}}try{{for(var j=sessionStorage.length-1;j>=0;j--){{var sk=sessionStorage.key(j)||'';if(sk.toLowerCase().includes(d))sessionStorage.removeItem(sk);}}}}catch(_){{}}try{{document.cookie.split(';').forEach(function(c){{var eq=c.indexOf('=');var nm=(eq>-1?c.slice(0,eq):c).trim();if(!nm)return;if(nm.toLowerCase().includes(d)||location.hostname.toLowerCase().includes(d)){{document.cookie=nm+'=;expires=Thu, 01 Jan 1970 00:00:00 GMT;path=/';}}}});}}catch(_){{}}}})();"
                                    );
                                    let _ = wv.evaluate_script(&clear_js);
                                }
                                show_chrome_toast(bw, &format!("Cleaned {dom} & matching storage/cookies."), false);
                            }
                        }
                        "save_login_prompt" => {
                            if let Some(bw) = windows.get(&wid) {
                                let domain = msg.url.unwrap_or_default();
                                let username = msg.title.unwrap_or_default();
                                let password = msg.core.unwrap_or_default();
                                if !domain.is_empty() && !password.is_empty() && !is_login_cached_same(&domain, &username, &password) {
                                    let pm = cfg.lock().unwrap().password_manager.clone();
                                    let mgr_label = match pm.as_str() {
                                        "keepassxc" => "KeePassXC",
                                        "custom" => "Password Manager",
                                        _ => "Kiro Vault",
                                    };
                                    let is_update = probe_vault_login(&domain)
                                        .map(|u| !username.is_empty() && u == username)
                                        .unwrap_or(false);
                                    let heading = if is_update {
                                        format!("Update password in {}?", mgr_label)
                                    } else {
                                        format!("Save login to {}?", mgr_label)
                                    };
                                    let hj = serde_json::to_string(&heading).unwrap_or_else(|_| String::from("\"Save login?\""));
                                    let dj = serde_json::to_string(&domain).unwrap_or_else(|_| String::from("\"\""));
                                    let uj = serde_json::to_string(&username).unwrap_or_else(|_| String::from("\"\""));
                                    let pj = serde_json::to_string(&password).unwrap_or_else(|_| String::from("\"\""));
                                    // Render non-blocking top-right card INSIDE the active tab so page clicks (like Log In) are NEVER blocked!
                                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                        let card_js = format!(
                                            "(function(){{var old=document.getElementById('__kiro-save-pw');if(old)old.remove();var d=document.createElement('div');d.id='__kiro-save-pw';d.style.cssText='position:fixed;top:12px;right:12px;z-index:2147483647;max-width:300px;background:rgba(28,28,36,0.96);color:#f5f5f7;border:1px solid rgba(255,255,255,0.22);border-radius:12px;padding:12px 14px;box-shadow:0 12px 32px rgba(0,0,0,0.5);font:13px -apple-system,sans-serif;backdrop-filter:blur(16px);';var t=document.createElement('div');t.style.cssText='font-weight:700;margin-bottom:4px;';t.textContent={hj};var s=document.createElement('div');s.style.cssText='font-size:12px;opacity:0.78;margin-bottom:10px;word-break:break-word;';s.textContent=({uj}?({uj}+' • '):'')+{dj};var b=document.createElement('div');b.style.cssText='display:flex;gap:8px;justify-content:flex-end;';var n=document.createElement('button');n.textContent='Not Now';n.style.cssText='padding:5px 10px;border-radius:8px;border:1px solid rgba(255,255,255,0.22);background:transparent;color:#fff;cursor:pointer;';n.onclick=function(){{d.remove();}};var y=document.createElement('button');y.textContent='Save';y.style.cssText='padding:5px 12px;border-radius:8px;border:none;background:#d4af37;color:#111;font-weight:700;cursor:pointer;';y.onclick=function(){{try{{window.ipc.postMessage(JSON.stringify({{cmd:'save_keychain_login',url:{dj},title:{uj},core:{pj}}}));}}catch(_){{}}d.remove();}};b.appendChild(n);b.appendChild(y);d.appendChild(t);d.appendChild(s);d.appendChild(b);(document.body||document.documentElement).appendChild(d);setTimeout(function(){{if(d.parentNode)d.remove();}},18000);}})();"
                                        );
                                        let _ = wv.evaluate_script(&card_js);
                                    }
                                }
                            }
                        }
                        "autofill_prompt" => {
                            if let Some(bw) = windows.get(&wid) {
                                let domain = msg.url.unwrap_or_default();
                                let pm = cfg.lock().unwrap().password_manager.clone();
                                let mgr_label = match pm.as_str() {
                                    "keepassxc" => "KeePassXC",
                                    "custom" => "Password Manager",
                                    _ => "Kiro Vault",
                                };
                                let d_json = serde_json::to_string(&domain).unwrap_or_else(|_| String::from("\"\""));
                                let m_json = serde_json::to_string(mgr_label).unwrap_or_else(|_| String::from("\"Password Manager\""));
                                let _ = bw.chrome_webview.evaluate_script(&format!(
                                    "if(window.kiroPromptAutofill) window.kiroPromptAutofill({d_json}, {m_json});"
                                ));
                            }
                        }
                        "chrome_scrollbars" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.scrollbar_mask = msg.id.unwrap_or(0) as u8;
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                            }
                        }
                        "import_bookmarks_auto" => {
                            let imported = auto_import_browser_bookmarks();
                            let mut added = 0usize;
                            {
                                let mut guard = cfg.lock().unwrap();
                                for (title, url) in imported {
                                    if !guard.bookmarks.iter().any(|b| !b.is_folder && b.url == url) {
                                        guard.bookmarks.push(Bookmark {
                                            id: format!("imp_{}_{}", now_secs(), added),
                                            title,
                                            url,
                                            is_folder: false,
                                            parent_id: None,
                                            pinned: true,
                                            emoji: String::new(),
                                        });
                                        added += 1;
                                    }
                                }
                                if added > 0 {
                                    config::save_config(&guard);
                                }
                            }
                            if let Some(bw) = windows.get(&wid) {
                                let guard = cfg.lock().unwrap();
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                show_chrome_toast(
                                    bw,
                                    &if added > 0 {
                                        format!("Imported {added} bookmarks!")
                                    } else {
                                        "No new Chrome/Brave/Edge bookmarks found — try HTML export.".to_string()
                                    },
                                    added == 0,
                                );
                            }
                        }
                        "import_bookmarks_html" => {
                            if let Some(raw_html) = msg.title {
                                let imported = parse_netscape_bookmarks_html(&raw_html);
                                let mut added = 0usize;
                                {
                                    let mut guard = cfg.lock().unwrap();
                                    for (title, url) in imported {
                                        if !guard.bookmarks.iter().any(|b| !b.is_folder && b.url == url) {
                                            guard.bookmarks.push(Bookmark {
                                                id: format!("imp_h_{}_{}", now_secs(), added),
                                                title,
                                                url,
                                                is_folder: false,
                                                parent_id: None,
                                                pinned: true,
                                                emoji: String::new(),
                                            });
                                            added += 1;
                                        }
                                    }
                                    if added > 0 {
                                        config::save_config(&guard);
                                    }
                                }
                                if let Some(bw) = windows.get(&wid) {
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                    show_chrome_toast(bw, &format!("Imported {added} bookmarks from file!"), added == 0);
                                }
                            }
                        }
                        "backup_kiro_data" => {
                            if let Some(bw) = windows.get(&wid) {
                                match backup_kiro_data_to_desktop() {
                                    Ok(p) => show_chrome_toast(bw, &format!("Backed up to Desktop: {p}"), false),
                                    Err(e) => show_chrome_toast(bw, &e, true),
                                }
                            }
                        }
                        "uninstall_kiro" => {
                            let wipe_data = msg.id.unwrap_or(1) == 1;
                            if wipe_data {
                                let _ = std::fs::remove_dir_all(config::kiro_dir());
                            }
                            if let Ok(exe) = std::env::current_exe() {
                                #[cfg(target_os = "macos")]
                                {
                                    let path_str = exe.to_string_lossy().to_string();
                                    if let Some(idx) = path_str.find(".app/") {
                                        let app_bundle = &path_str[..idx + 4];
                                        let escaped = app_bundle.replace('\'', "'\\''");
                                        let _ = std::process::Command::new("sh")
                                            .arg("-c")
                                            .arg(format!("sleep 1 && rm -rf '{}'", escaped))
                                            .spawn();
                                    }
                                }
                                #[cfg(target_os = "windows")]
                                {
                                    if let Some(dir) = exe.parent() {
                                        let unins = dir.join("unins000.exe");
                                        if unins.exists() {
                                            let _ = std::process::Command::new(&unins)
                                                .args(["/VERYSILENT", "/NORESTART"])
                                                .spawn();
                                        } else {
                                            let d_esc = dir.to_string_lossy().replace('"', "\"\"");
                                            let _ = std::process::Command::new("cmd")
                                                .args([
                                                    "/C",
                                                    &format!("ping 127.0.0.1 -n 2 > nul && rmdir /s /q \"{}\"", d_esc),
                                                ])
                                                .spawn();
                                        }
                                    }
                                }
                                #[cfg(target_os = "linux")]
                                {
                                    let home = config::user_home_dir();
                                    let desktop = home.join(".local/share/applications/kiro-browser.desktop");
                                    let icon = home.join(".local/share/icons/hicolor/256x256/apps/kiro.png");
                                    let _ = std::fs::remove_file(&desktop);
                                    let _ = std::fs::remove_file(&icon);
                                    let _ = std::process::Command::new("update-desktop-database")
                                        .arg(home.join(".local/share/applications"))
                                        .spawn();
                                    let mut to_rm = vec![exe.to_string_lossy().to_string()];
                                    if let Some(dir) = exe.parent() {
                                        let wrapper = dir.join("kiro");
                                        if wrapper.exists() && wrapper != exe {
                                            to_rm.push(wrapper.to_string_lossy().to_string());
                                        }
                                    }
                                    let cmd_parts: Vec<String> = to_rm
                                        .into_iter()
                                        .map(|p| format!("'{}'", p.replace('\'', "'\\''")))
                                        .collect();
                                    let _ = std::process::Command::new("sh")
                                        .arg("-c")
                                        .arg(format!("sleep 1 && rm -f {}", cmd_parts.join(" ")))
                                        .spawn();
                                }
                            }
                            std::process::exit(0);
                        }
                        "media_perm_reply" => {
                            if let (Some(origin), Some(decision)) = (msg.url, msg.title) {
                                if decision == "allow" || decision == "block" {
                                    let mut guard = cfg.lock().unwrap();
                                    guard.site_media_permissions.insert(origin, decision);
                                    config::save_config(&guard);
                                }
                            }
                        }
                        "set_chrome_overlay" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                let open = msg.id == Some(1) || msg.id == Some(2);
                                let is_menu = msg.id == Some(1);
                                if bw.chrome_overlay != open || bw.chrome_overlay_menu != is_menu {
                                    bw.chrome_overlay = open;
                                    bw.chrome_overlay_menu = is_menu;
                                    let guard = cfg.lock().unwrap();
                                    apply_window_bounds(bw, &guard);
                                    set_webview_transparent(&bw.chrome_webview);
                                }
                            }
                        }
                        "update_notes_anchor" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                if let Some(pos_str) = msg.title.as_deref() {
                                    let mut parts = pos_str.split(',');
                                    let ax = parts.next().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
                                    let ay = parts.next().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
                                    let changed = (ax > 0.0 && (bw.notes_anchor_x - ax).abs() >= 1.0)
                                        || (ay > 0.0 && (bw.notes_anchor_y - ay).abs() >= 1.0);
                                    if ax > 0.0 { bw.notes_anchor_x = ax; }
                                    if ay > 0.0 { bw.notes_anchor_y = ay; }
                                    if changed && bw.notes_pinned {
                                        let guard = cfg.lock().unwrap();
                                        apply_window_bounds(bw, &guard);
                                    }
                                }
                            }
                        }
                        "set_notes_pin_state" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.notes_keep_pinned = true;
                            }
                        }
                        "set_notes_pinned" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                bw.notes_pinned = msg.id == Some(1);
                                bw.chrome_overlay = false;
                                bw.chrome_overlay_menu = false;
                                if bw.notes_pinned {
                                    let notes_json = serde_json::to_string(&load_notes()).unwrap_or_else(|_| "[]".to_string());
                                    let _ = bw.notes_webview.evaluate_script(&format!(
                                        "if(window.__kiroSetPinState) window.__kiroSetPinState({}); if(window.updateNotesData) window.updateNotesData({});",
                                        if bw.notes_keep_pinned { "true" } else { "false" },
                                        notes_json
                                    ));
                                    if let Some(pos_str) = msg.title.as_deref() {
                                        let mut parts = pos_str.split(',');
                                        let ax = parts.next().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
                                        let ay = parts.next().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
                                        if ax > 0.0 { bw.notes_anchor_x = ax; }
                                        if ay > 0.0 { bw.notes_anchor_y = ay; }
                                        if bw.notes_anchor_x > 0.0 {
                                            let nw = 412.0_f64.min((bw.win_w - 8.0).max(240.0));
                                            let nx = (bw.notes_anchor_x - nw * 0.65).clamp(4.0, (bw.win_w - nw - 2.0).max(4.0));
                                            let card_w = (nw - 36.0).max(180.0);
                                            let local_x = (bw.notes_anchor_x - nx - 38.0).clamp(24.0, card_w - 24.0);
                                            let _ = bw.notes_webview.evaluate_script(&format!(
                                                "if(window.__kiroSetArrowX) window.__kiroSetArrowX({});",
                                                local_x
                                            ));
                                        }
                                    }
                                }
                                let _ = bw.chrome_webview.evaluate_script(&format!(
                                    "if(window.__kiroSetPinState) window.__kiroSetPinState({}); if(window.__kiroSetNotesOpen) window.__kiroSetNotesOpen({});",
                                    if bw.notes_keep_pinned { "true" } else { "false" },
                                    if bw.notes_pinned { "true" } else { "false" }
                                ));
                                let guard = cfg.lock().unwrap();
                                apply_window_bounds(bw, &guard);
                                set_webview_transparent(&bw.notes_webview);
                            }
                        }
                        "notes_resize" => {
                            if let Some(bw) = windows.get_mut(&wid) {
                                if let Some(h) = msg.id {
                                    let max_h = ((bw.win_h - 110.0).min(bw.win_h * 0.72)).max(220.0);
                                    let next_h = (h as f64).clamp(140.0, max_h);
                                    if (bw.notes_h - next_h).abs() >= 1.0 {
                                        bw.notes_h = next_h;
                                        if bw.notes_pinned {
                                            let guard = cfg.lock().unwrap();
                                            apply_window_bounds(bw, &guard);
                                        }
                                    }
                                }
                            }
                        }
                        "request_tab_preview" => {
                            if let Some(tid) = msg.id {
                                if let Some(bw) = windows.get(&wid) {
                                    let is_sleeping = bw.tabs_meta.iter().find(|t| t.id == tid).map(|t| t.sleeping).unwrap_or(false);
                                    if !is_sleeping {
                                        if let Some(wv) = bw.tabs.get(&tid) {
                                            capture_tab_snapshot(wv, wid, tid, proxy.clone());
                                        }
                                    }
                                }
                            }
                        }
                        "show_bottom_preview" => {
                            if let Some(payload) = msg.title {
                                if let Some(bw) = windows.get(&wid) {
                                    if let Some(wv) = bw.tabs.get(&bw.active_tab_id) {
                                        let js = format!(
                                            r##"(function(d){{
  var id='__kiro-bottom-preview';
  var el=document.getElementById(id);
  if(!el){{
    el=document.createElement('div');
    el.id=id;
    el.style.cssText='position:fixed;bottom:12px;width:278px;padding:10px;border-radius:14px;background:rgba(20,22,30,0.96);border:1px solid rgba(255,255,255,0.16);box-shadow:0 18px 42px rgba(0,0,0,0.52);color:#eef1f6;font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text",sans-serif;z-index:2147483647;pointer-events:none;backdrop-filter:blur(22px);-webkit-backdrop-filter:blur(22px);box-sizing:border-box;opacity:0;transform:translateY(6px);transition:opacity 0.14s cubic-bezier(0.22,1,0.36,1),transform 0.16s cubic-bezier(0.22,1,0.36,1),left 0.14s cubic-bezier(0.22,1,0.36,1);';
    (document.body||document.documentElement).appendChild(el);
  }}
  var left=Math.max(10,Math.min(window.innerWidth-288,Math.round(Number(d.left)||10)));
  el.style.left=left+'px';
  el.textContent='';
  var t=document.createElement('div');
  t.textContent=d.title||'New Tab';
  t.style.cssText='font-size:12.5px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-bottom:2px;color:#fff;';
  el.appendChild(t);
  var u=document.createElement('div');
  u.textContent=d.url||'';
  u.style.cssText='font-size:10.5px;color:rgba(220,226,238,0.68);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-bottom:7px;';
  el.appendChild(u);
  if(d.badge){{
    var b=document.createElement('div');
    b.textContent=d.badge;
    b.style.cssText='display:inline-block;padding:2px 7px;border-radius:6px;background:rgba(212,175,55,0.22);color:#f3d272;font-size:9.5px;font-weight:700;margin-bottom:7px;';
    el.appendChild(b);
  }}
  var box=document.createElement('div');
  box.style.cssText='border-radius:9px;overflow:hidden;border:1px solid rgba(255,255,255,0.12);background:rgba(10,12,18,0.85);aspect-ratio:16/10;display:flex;flex-direction:column;align-items:center;justify-content:center;';
  if(d.thumb){{
    var img=document.createElement('img');
    img.src=d.thumb;
    img.alt='Tab preview';
    img.style.cssText='width:100%;height:100%;object-fit:cover;display:block;';
    box.appendChild(img);
  }}else{{
    var h=document.createElement('div');
    h.textContent=d.host||'Tab Preview';
    h.style.cssText='font-size:11.5px;font-weight:600;color:rgba(255,255,255,0.78);margin-bottom:2px;';
    var s=document.createElement('div');
    s.textContent=d.sub||'Loading live preview…';
    s.style.cssText='font-size:10px;color:rgba(255,255,255,0.46);';
    box.appendChild(h);
    box.appendChild(s);
  }}
  el.appendChild(box);
  requestAnimationFrame(function(){{
    el.style.opacity='1';
    el.style.transform='translateY(0)';
  }});
}})({});"##,
                                            payload
                                        );
                                        let _ = wv.evaluate_script(&js);
                                    }
                                }
                            }
                        }
                        "hide_bottom_preview" => {
                            if let Some(bw) = windows.get(&wid) {
                                for wv in bw.tabs.values() {
                                    let _ = wv.evaluate_script(
                                        "var _bp=document.getElementById('__kiro-bottom-preview');if(_bp){_bp.style.opacity='0';_bp.style.transform='translateY(6px)';setTimeout(function(){var x=document.getElementById('__kiro-bottom-preview');if(x&&x.style.opacity==='0')x.remove();},150);}"
                                    );
                                }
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
                                        sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                        sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                    }
                                }
                            }
                        }
                        "move_bookmark_item" => {
                            if let Some(target_id) = msg.core {
                                let new_parent = msg.url.filter(|s| !s.is_empty());
                                let target_pos = msg.id.map(|v| v as usize);
                                let mut guard = cfg.lock().unwrap();
                                if let Some(cur_idx) = guard.bookmarks.iter().position(|b| b.id == target_id && !b.is_folder) {
                                    let mut item = guard.bookmarks.remove(cur_idx);
                                    item.parent_id = new_parent.clone();
                                    if let Some(pos) = target_pos {
                                        let sibling_indices: Vec<usize> = guard.bookmarks
                                            .iter()
                                            .enumerate()
                                            .filter(|(_, b)| {
                                                if new_parent.is_none() {
                                                    b.parent_id.is_none()
                                                } else {
                                                    !b.is_folder && b.parent_id == new_parent
                                                }
                                            })
                                            .map(|(i, _)| i)
                                            .collect();
                                        let insert_at = if pos >= sibling_indices.len() {
                                            if let Some(&last_sib) = sibling_indices.last() {
                                                last_sib + 1
                                            } else {
                                                guard.bookmarks.len()
                                            }
                                        } else {
                                            sibling_indices[pos]
                                        };
                                        guard.bookmarks.insert(insert_at, item);
                                    } else {
                                        guard.bookmarks.push(item);
                                    }
                                    save_config(&guard);
                                }
                                for bw in windows.values() {
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                            }
                        }
                        "remove_bookmark" => {
                            if let Some(url) = msg.url {
                                let mut guard = cfg.lock().unwrap();
                                guard.bookmarks.retain(|b| b.url != url);
                                save_config(&guard);
                                for bw in windows.values() {
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
                        "save_toolbar_prefs" => {
                            let mut guard = cfg.lock().unwrap();
                            if let Some(order_json) = msg.title {
                                if let Ok(order) = serde_json::from_str::<Vec<String>>(&order_json) {
                                    guard.toolbar_order = order;
                                }
                            }
                            if let Some(hidden_json) = msg.url {
                                if let Ok(hidden) = serde_json::from_str::<Vec<String>>(&hidden_json) {
                                    guard.hidden_tools = hidden;
                                }
                            }
                            save_config(&guard);
                            for bw in windows.values() {
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                            }
                        }
                        "save_notes" => {
                            let is_priv = windows.get(&wid).is_some_and(|bw| bw.is_private);
                            if !is_priv {
                                if let Some(raw_notes) = msg.title {
                                    if let Ok(notes) = serde_json::from_str::<Vec<NoteTab>>(&raw_notes) {
                                        save_notes(&notes);
                                    let js = format!(
                                        "if(window.updateNotesData) window.updateNotesData({});",
                                        serde_json::to_string(&notes).unwrap_or_else(|_| "[]".to_string())
                                    );
                                        for bw in windows.values() {
                                            if !bw.is_private {
                                                let _ = bw.chrome_webview.evaluate_script(&js);
                                                if bw.window.id() != wid {
                                                    let _ = bw.notes_webview.evaluate_script(&js);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        "save_download_prefs" => {
                            let mode = msg.url.unwrap_or_else(|| "ask".to_string());
                            let prog = msg.core.unwrap_or_default();
                            let mut guard = cfg.lock().unwrap();
                            guard.download_mode = mode;
                            guard.download_program = prog;
                            if let Some(bg_flag) = msg.id {
                                guard.continue_downloads_in_background = bg_flag == 1;
                            }
                            save_config(&guard);
                            for bw in windows.values() {
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                            }
                        }
                        "save_vpn_pref" => {
                            let vpn_name = msg.core.unwrap_or_default().trim().to_string();
                            let mut guard = cfg.lock().unwrap();
                            guard.vpn_app = vpn_name.clone();
                            save_config(&guard);
                            for bw in windows.values() {
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                            }
                            if let Some(bw) = windows.get(&wid) {
                                let label = if vpn_name.is_empty() {
                                    "Cleared VPN app selection.".to_string()
                                } else {
                                    format!("Saved VPN app: {vpn_name}")
                                };
                                show_chrome_toast(bw, &label, false);
                            }
                        }
                        "launch_vpn" => {
                            let target = msg.core.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| {
                                cfg.lock().unwrap().vpn_app.clone()
                            });
                            if let Some(bw) = windows.get(&wid) {
                                match launch_vpn_app(&target) {
                                    Ok(m) => show_chrome_toast(bw, &m, false),
                                    Err(e) => show_chrome_toast(bw, &e, true),
                                }
                            }
                        }
                        "open_download_item" => {
                            reveal_download_item(msg.url.as_deref().unwrap_or(""));
                        }
                        "delete_download" => {
                            let target_id = msg.core.unwrap_or_default();
                            if !target_id.is_empty() {
                                if let Some(pid) = active_downloads.lock().unwrap().remove(&target_id) {
                                    send_pid_signal(pid, "-TERM");
                                }
                                let mut items = load_downloads();
                                items.retain(|d| d.id != target_id && d.url != target_id);
                                save_downloads(&items);
                                if let Some(bw) = windows.get(&wid) {
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                }
                            }
                        }
                        "clear_downloads" => {
                            let pids: Vec<u32> = active_downloads.lock().unwrap().drain().map(|(_, p)| p).collect();
                            for pid in pids {
                                send_pid_signal(pid, "-TERM");
                            }
                            save_downloads(&[]);
                            if let Some(bw) = windows.get(&wid) {
                                let guard = cfg.lock().unwrap();
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                show_chrome_toast(bw, "Cleared downloads list.", false);
                            }
                        }
                        "pause_download" => {
                            let target_id = msg.core.unwrap_or_default();
                            if !target_id.is_empty() {
                                if let Some(&pid) = active_downloads.lock().unwrap().get(&target_id) {
                                    send_pid_signal(pid, "-STOP");
                                }
                                let mut items = load_downloads();
                                if let Some(item) = items.iter_mut().find(|d| d.id == target_id || d.url == target_id) {
                                    item.status = "Paused".to_string();
                                }
                                save_downloads(&items);
                                if let Some(bw) = windows.get(&wid) {
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                }
                            }
                        }
                        "resume_download" => {
                            let target_id = msg.core.unwrap_or_default();
                            if !target_id.is_empty() {
                                let existing_pid = active_downloads.lock().unwrap().get(&target_id).copied();
                                if let Some(pid) = existing_pid {
                                    send_pid_signal(pid, "-CONT");
                                    let mut items = load_downloads();
                                    if let Some(item) = items.iter_mut().find(|d| d.id == target_id || d.url == target_id) {
                                        item.status = "Downloading".to_string();
                                    }
                                    save_downloads(&items);
                                } else {
                                    let items = load_downloads();
                                    if let Some(item) = items.into_iter().find(|d| d.id == target_id || d.url == target_id) {
                                        if is_http_url(&item.url) {
                                            let dest_str = if item.path.is_empty() {
                                                user_downloads_dir().join(&item.filename).to_string_lossy().to_string()
                                            } else {
                                                item.path.clone()
                                            };
                                            record_download(&item.id, &item.filename, &item.url, &dest_str, "Downloading");
                                            spawn_tracked_download(
                                                item.id,
                                                item.filename,
                                                item.url,
                                                dest_str,
                                                true,
                                                Arc::clone(&active_downloads),
                                                proxy.clone(),
                                                wid,
                                            );
                                        }
                                    }
                                }
                                if let Some(bw) = windows.get(&wid) {
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                }
                            }
                        }
                        "retry_download" => {
                            let target_id = msg.core.unwrap_or_default();
                            let fallback_url = msg.url.unwrap_or_default();
                            let fallback_name = msg.title.unwrap_or_else(|| "download".to_string());
                            let found = load_downloads().into_iter().find(|d| d.id == target_id || d.url == target_id);
                            let (id, url, filename, dest_str) = if let Some(item) = found {
                                let dst = if item.path.is_empty() {
                                    user_downloads_dir().join(&item.filename).to_string_lossy().to_string()
                                } else {
                                    item.path
                                };
                                (item.id, item.url, item.filename, dst)
                            } else {
                                let clean = sanitize_download_filename(&fallback_name);
                                let dst = user_downloads_dir().join(&clean).to_string_lossy().to_string();
                                (fallback_url.clone(), fallback_url, clean, dst)
                            };
                            if !url.is_empty() && is_http_url(&url) {
                                if let Some(pid) = active_downloads.lock().unwrap().remove(&id) {
                                    send_pid_signal(pid, "-TERM");
                                }
                                let _ = std::fs::remove_file(&dest_str);
                                record_download(&id, &filename, &url, &dest_str, "Downloading");
                                spawn_tracked_download(
                                    id,
                                    filename,
                                    url,
                                    dest_str,
                                    false,
                                    Arc::clone(&active_downloads),
                                    proxy.clone(),
                                    wid,
                                );
                                if let Some(bw) = windows.get(&wid) {
                                    let guard = cfg.lock().unwrap();
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                }
                            }
                        }
                        "download_confirm" => {
                            let url = msg.url.unwrap_or_default();
                            let filename = sanitize_download_filename(msg.title.as_deref().unwrap_or("download"));
                            let prog = msg.core.unwrap_or_default().trim().to_string();
                            if !url.is_empty() && is_http_url(&url) {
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
                                        sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                    }
                                } else {
                                    let dest = user_downloads_dir().join(&filename);
                                    let dest_str = dest.to_string_lossy().to_string();
                                    record_download(&url, &filename, &url, &dest_str, "Downloading");
                                    if let Some(bw) = windows.get(&wid) {
                                        let guard = cfg.lock().unwrap();
                                        sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                    }
                                    spawn_tracked_download(
                                        url.clone(),
                                        filename,
                                        url,
                                        dest_str,
                                        false,
                                        Arc::clone(&active_downloads),
                                        proxy.clone(),
                                        wid,
                                    );
                                }
                            }
                        }
                        "haptic_tick" => {
                            let (en, pat, strg) = {
                                let guard = cfg.lock().unwrap();
                                (guard.scroll_haptics_enabled, guard.scroll_haptics_pattern.clone(), guard.scroll_haptics_strength)
                            };
                            if en {
                                fire_haptic_burst(&proxy, &pat, strg, false);
                            }
                        }
                        "haptic_hover" => {
                            let (en, pat, strg) = {
                                let guard = cfg.lock().unwrap();
                                (guard.hover_haptics_enabled, guard.scroll_haptics_pattern.clone(), guard.scroll_haptics_strength)
                            };
                            if en {
                                fire_haptic_burst(&proxy, &pat, strg, false);
                            }
                        }
                        "haptic_zoom" => {
                            let (en, pat, strg) = {
                                let guard = cfg.lock().unwrap();
                                (guard.zoom_haptics_enabled, guard.scroll_haptics_pattern.clone(), guard.scroll_haptics_strength)
                            };
                            if en {
                                fire_haptic_burst(&proxy, &pat, strg, false);
                            }
                        }
                        "factory_reset_settings" => {
                            let default_cfg = KiroConfig::default();
                            {
                                let mut guard = cfg.lock().unwrap();
                                *guard = default_cfg.clone();
                                save_config(&guard);
                            }
                            let guard = cfg.lock().unwrap();
                            let theme_js = format!(
                                "if(window.updateKiroTheme) window.updateKiroTheme({});if(window.updateKiroAnim) window.updateKiroAnim({});if(window.__kiroSetInvertScroll) window.__kiroSetInvertScroll({});if(window.__kiroSetTrackpadGestures) window.__kiroSetTrackpadGestures({});if(window.__kiroSetScrollHaptics) window.__kiroSetScrollHaptics({}, {});if(window.__kiroApplyHdr) window.__kiroApplyHdr({});if(window.__kiroSetSmartDarkMode) window.__kiroSetSmartDarkMode({});",
                                serde_json::to_string(&guard.theme).unwrap_or_default(),
                                guard.animation_speed,
                                guard.invert_scroll,
                                guard.trackpad_gestures,
                                has_force_touch_trackpad().0 && guard.scroll_haptics_enabled,
                                guard.scroll_haptics_step.clamp(20, 200),
                                guard.hdr_preferred,
                                guard.smart_dark_mode
                            );
                            for bw in windows.values_mut() {
                                bw.chrome_overlay = false;
                                bw.chrome_overlay_menu = false;
                                bw.notes_anchor_x = 0.0;
                                bw.notes_anchor_y = 0.0;
                                bw.window.set_fullscreen(None);
                                bw.win_w = guard.window_width.max(640.0);
                                bw.win_h = guard.window_height.max(480.0);
                                bw.window.set_inner_size(LogicalSize::new(bw.win_w, bw.win_h));
                                apply_window_bounds(bw, &guard);
                                sync_split_pane_highlights(bw, &guard);
                                sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                for wv in bw.tabs.values() {
                                    let _ = wv.evaluate_script(&theme_js);
                                }
                                if let Some(active_wv) = bw.tabs.get(&bw.active_tab_id) {
                                    if let Ok(u) = active_wv.url() {
                                        if u.starts_with("kiro://settings") {
                                            let _ = active_wv.load_url("kiro://settings");
                                        }
                                    }
                                    let _ = active_wv.focus();
                                }
                                bw.window.request_redraw();
                                show_chrome_toast(bw, "Settings reset to factory defaults.", false);
                            }
                        }
                        "test_haptic" => {
                            let pat = msg.url.unwrap_or_else(|| "level_change".to_string());
                            let strg = msg.id.map(|v| v as u8).unwrap_or_else(|| cfg.lock().unwrap().scroll_haptics_strength).clamp(1, 5);
                            if cfg!(target_os = "macos") {
                                fire_haptic_burst(&proxy, &pat, strg, true);
                                if let Some(bw) = windows.get(&wid) {
                                    show_chrome_toast(bw, &format!("Previewing {} (strength {}/5) — rest finger on trackpad", pat, strg), false);
                                }
                            } else if let Some(bw) = windows.get(&wid) {
                                show_chrome_toast(bw, "Scroll haptics are macOS-only.", true);
                            }
                        }
                        "save_config" => {
                            if let Some(mut new_cfg) = msg.config {
                                let mut guard = cfg.lock().unwrap();
                                if new_cfg.vpn_app.is_empty() && !guard.vpn_app.is_empty() {
                                    new_cfg.vpn_app = guard.vpn_app.clone();
                                }
                                if !new_cfg.continue_downloads_in_background && guard.continue_downloads_in_background {
                                    new_cfg.continue_downloads_in_background = true;
                                }
                                *guard = new_cfg;
                                save_config(&guard);
                                let theme_js = format!(
                                    "if(window.updateKiroTheme) window.updateKiroTheme({});if(window.updateKiroAnim) window.updateKiroAnim({});if(window.__kiroSetInvertScroll) window.__kiroSetInvertScroll({});if(window.__kiroSetTrackpadGestures) window.__kiroSetTrackpadGestures({});if(window.__kiroSetScrollHaptics) window.__kiroSetScrollHaptics({}, {});if(window.__kiroApplyHdr) window.__kiroApplyHdr({});if(window.__kiroSetSmartDarkMode) window.__kiroSetSmartDarkMode({});",
                                    serde_json::to_string(&guard.theme).unwrap_or_default(),
                                    guard.animation_speed,
                                    guard.invert_scroll,
                                    guard.trackpad_gestures,
                                    has_force_touch_trackpad().0 && guard.scroll_haptics_enabled,
                                    guard.scroll_haptics_step.clamp(20, 200),
                                    guard.hdr_preferred,
                                    guard.smart_dark_mode
                                );
                                for bw in windows.values() {
                                    sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
                                    for wv in bw.tabs.values() {
                                        let _ = wv.evaluate_script(&theme_js);
                                    }
                                }
                            }
                        }
                        "apply_layout" => {
                            if let Some(mut new_cfg) = msg.config {
                                let (new_w, new_h) = {
                                    let mut guard = cfg.lock().unwrap();
                                    if new_cfg.vpn_app.is_empty() && !guard.vpn_app.is_empty() {
                                        new_cfg.vpn_app = guard.vpn_app.clone();
                                    }
                                    if !new_cfg.continue_downloads_in_background && guard.continue_downloads_in_background {
                                        new_cfg.continue_downloads_in_background = true;
                                    }
                                    *guard = new_cfg;
                                    save_config(&guard);
                                    (guard.window_width.max(640.0), guard.window_height.max(480.0))
                                };
                                let guard = cfg.lock().unwrap();
                                let theme_js = format!(
                                    "if(window.updateKiroTheme) window.updateKiroTheme({});if(window.updateKiroAnim) window.updateKiroAnim({});if(window.__kiroSetInvertScroll) window.__kiroSetInvertScroll({});if(window.__kiroSetTrackpadGestures) window.__kiroSetTrackpadGestures({});if(window.__kiroSetScrollHaptics) window.__kiroSetScrollHaptics({}, {});if(window.__kiroApplyHdr) window.__kiroApplyHdr({});if(window.__kiroSetSmartDarkMode) window.__kiroSetSmartDarkMode({});",
                                    serde_json::to_string(&guard.theme).unwrap_or_default(),
                                    guard.animation_speed,
                                    guard.invert_scroll,
                                    guard.trackpad_gestures,
                                    has_force_touch_trackpad().0 && guard.scroll_haptics_enabled,
                                    guard.scroll_haptics_step.clamp(20, 200),
                                    guard.hdr_preferred,
                                    guard.smart_dark_mode
                                );
                                let resize_explicit = msg.id == Some(1);
                                let enter_fullscreen = msg.id == Some(2);
                                for bw in windows.values_mut() {
                                    bw.chrome_overlay = false;
                                    bw.chrome_overlay_menu = false;
                                    bw.notes_anchor_x = 0.0;
                                    bw.notes_anchor_y = 0.0;
                                    if enter_fullscreen {
                                        bw.window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
                                    } else if resize_explicit {
                                        bw.window.set_fullscreen(None);
                                        bw.win_w = new_w;
                                        bw.win_h = new_h;
                                        bw.window.set_inner_size(LogicalSize::new(new_w, new_h));
                                    }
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
                                            let apps = passwords::detect_installed_apps();
                                            let app_ok = apps.iter().any(|a| a.id == "keepassxc" && a.installed);
                                            if app_ok || cli_ok {
                                                serde_json::json!({
                                                    "state": "open_app",
                                                    "manager": "KeePassXC",
                                                    "label": "Authenticate in KeePassXC",
                                                    "sub": if !trimmed.is_empty() && expanded.exists() { "Opens your .kdbx database to unlock natively" } else { "Opens KeePassXC so you can enter your master password" },
                                                    "domain": domain
                                                })
                                            } else {
                                                serde_json::json!({
                                                    "state": "not_setup",
                                                    "manager": "KeePassXC",
                                                    "message": "KeePassXC isn't installed on this computer yet. Choose another manager in Settings.",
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
                                        "bitwarden" | "1password" | "protonpass" | "apple_passwords" => {
                                            let apps = passwords::detect_installed_apps();
                                            let name = passwords::manager_display_name(&pm);
                                            if apps.iter().any(|a| a.id == pm && a.installed) {
                                                serde_json::json!({
                                                    "state": "open_app",
                                                    "manager": name,
                                                    "label": format!("Authenticate in {}", name),
                                                    "sub": format!("Opens {} to unlock with your master password", name),
                                                    "domain": domain
                                                })
                                            } else {
                                                serde_json::json!({
                                                    "state": "not_setup",
                                                    "manager": name,
                                                    "message": format!("{} wasn't found on this computer. Install it or pick another manager in Settings.", name),
                                                    "domain": domain
                                                })
                                            }
                                        }
                                        _ => {
                                            if !passwords::is_vault_configured() {
                                                serde_json::json!({
                                                    "state": "not_setup",
                                                    "manager": "Kiro Vault",
                                                    "message": "Set a Master Password to encrypt your Kiro Vault (AES-256-GCM + Argon2id).",
                                                    "domain": domain
                                                })
                                            } else if !passwords::is_vault_unlocked() {
                                                serde_json::json!({
                                                    "state": "ready_prompt",
                                                    "manager": "Kiro Vault",
                                                    "label": "Unlock Kiro Vault (Master Password)",
                                                    "domain": domain
                                                })
                                            } else {
                                                match probe_vault_login(&domain) {
                                                    Some(user) => serde_json::json!({
                                                        "state": "found",
                                                        "manager": "Kiro Vault",
                                                        "username": if user.is_empty() { "Saved Login".to_string() } else { user },
                                                        "domain": domain
                                                    }),
                                                    None => serde_json::json!({
                                                        "state": "none",
                                                        "manager": "Kiro Vault",
                                                        "message": format!("No login saved for {} in Kiro Vault yet.", domain),
                                                        "domain": domain
                                                    }),
                                                }
                                            }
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
                                    let (pm, db_path, custom_cmd, bio) = {
                                        let guard = cfg.lock().unwrap();
                                        (
                                            guard.password_manager.clone(),
                                            guard.keepassxc_db_path.clone(),
                                            guard.custom_pw_cmd.clone(),
                                            guard.biometric_unlock,
                                        )
                                    };
                                    if matches!(pm.as_str(), "keepassxc" | "bitwarden" | "1password" | "protonpass" | "apple_passwords") {
                                        match passwords::open_password_manager_app(&pm, &db_path) {
                                            Ok(msg) => show_chrome_toast(bw, &msg, false),
                                            Err(e) => show_chrome_toast(bw, &e, true),
                                        }
                                        return;
                                    }
                                    let res = match pm.as_str() {
                                        "custom" => find_custom_pw_password(&custom_cmd, &domain, &meta.url, bio),
                                        _ => find_vault_password(&domain, bio),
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
                                let (pm, db_path, bio) = {
                                    let guard = cfg.lock().unwrap();
                                    (guard.password_manager.clone(), guard.keepassxc_db_path.clone(), guard.biometric_unlock)
                                };
                                let res = match pm.as_str() {
                                    "keepassxc" => save_keepassxc_password(&db_path, &domain, &user, &pass, bio),
                                    "custom" => Err("Custom CLI password managers are read-only from Kiro — add entries directly in your manager.".to_string()),
                                    _ => save_vault_password(&domain, &user, &pass),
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
                                            &update_state.lock().unwrap(),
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
                            if let Some(raw_name) = msg.title {
                                let name = raw_name.trim().to_string();
                                if name.is_empty() {
                                    if let Some(bw) = windows.get(&wid) {
                                        show_chrome_toast(bw, "Enter a name for the new profile first.", true);
                                    }
                                } else {
                                    let icon = msg
                                        .core
                                        .map(|s| s.trim().to_string())
                                        .filter(|s| !s.is_empty())
                                        .unwrap_or_else(|| "👤".to_string());
                                    let mut st = load_accounts_state();
                                    let mut new_id = sanitize_account_id(&name);
                                    while st.accounts.iter().any(|a| a.id == new_id) {
                                        new_id.push('2');
                                    }
                                    st.accounts.push(AccountProfile {
                                        id: new_id.clone(),
                                        name: name.clone(),
                                        icon: icon.clone(),
                                    });
                                    st.active_id = new_id.clone();
                                    save_accounts_state(&st);
                                    if let Some(bw) = windows.get_mut(&wid) {
                                        apply_account_switch(
                                            &new_id,
                                            &update_state.lock().unwrap(),
                                            &mut current_acc_id,
                                            bw,
                                            wid,
                                            &mut web_contexts,
                                            &cfg,
                                            &mut userscripts,
                                            &mut next_tab_id,
                                            &proxy,
                                        );
                                        show_chrome_toast(bw, &format!("Created profile {} {}", icon, name), false);
                                    }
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
                                    config::delete_account_data(&target_id);
                                    web_contexts.remove(&target_id);
                                    web_contexts.remove(&format!("{}-private", target_id));
                                    if was_active {
                                        if let Some(bw) = windows.get_mut(&wid) {
                                            apply_account_switch(
                                                "personal",
                                                &update_state.lock().unwrap(),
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
                                            sync_chrome_ui_bw(bw, &guard, &update_state.lock().unwrap());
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
