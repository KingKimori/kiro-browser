use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static BM_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub preset: String,
    pub accent_color: String,
    pub bg_color: String,
    pub surface_color: String,
    pub text_color: String,
    pub muted_color: String,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset: "kiro-gold".to_string(),
            accent_color: "#D4AF37".to_string(),
            bg_color: "#141418".to_string(),
            surface_color: "#1F1F26".to_string(),
            text_color: "#FBFBFE".to_string(),
            muted_color: "#9E9EA9".to_string(),
        }
    }
}

fn default_bm_id() -> String {
    let ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    let seq = BM_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("bm-{}-{}", ns, seq)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    #[serde(default = "default_bm_id")]
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub is_folder: bool,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default = "default_true")]
    pub pinned: bool,
    #[serde(default)]
    pub emoji: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinnedSite {
    pub title: String,
    pub url: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountProfile {
    pub id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountsState {
    pub active_id: String,
    pub accounts: Vec<AccountProfile>,
}

impl Default for AccountsState {
    fn default() -> Self {
        Self {
            active_id: "personal".to_string(),
            accounts: vec![AccountProfile {
                id: "personal".to_string(),
                name: "Personal".to_string(),
                icon: "🏠".to_string(),
            }],
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_top() -> String {
    "top".to_string()
}
fn default_rounded() -> String {
    "rounded".to_string()
}
fn default_one() -> f64 {
    1.0
}
fn default_win_w() -> f64 {
    1280.0
}
fn default_win_h() -> f64 {
    820.0
}
fn default_home_url() -> String {
    "kiro://newtab".to_string()
}
fn default_home_title() -> String {
    "Kiro Web Browser".to_string()
}
fn default_download_mode() -> String {
    "ask".to_string()
}
fn default_pw_manager() -> String {
    "kiro".to_string()
}
fn default_efficiency_mode() -> String {
    "auto".to_string()
}
fn default_haptics_pattern() -> String {
    "alignment".to_string()
}
fn default_haptics_step() -> u32 {
    48
}
fn default_haptics_strength() -> u8 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutsConfig {
    pub reload: String,
    pub new_tab: String,
    pub close_tab: String,
    pub focus_url: String,
    pub print: String,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        #[cfg(target_os = "macos")]
        let m = "Cmd";
        #[cfg(not(target_os = "macos"))]
        let m = "Ctrl";
        Self {
            reload: format!("{}+R", m),
            new_tab: format!("{}+T", m),
            close_tab: format!("{}+W", m),
            focus_url: format!("{}+L", m),
            print: format!("{}+P", m),
        }
    }
}

pub fn default_toolbar_order() -> Vec<String> {
    vec![
        "workspaces".to_string(),
        "split".to_string(),
        "notes".to_string(),
        "private".to_string(),
        "history".to_string(),
        "downloads".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteTab {
    pub id: String,
    pub title: String,
    #[serde(default = "default_note_mode")]
    pub mode: String, // "both", "tasks", "notes"
    #[serde(default)]
    pub tasks: Vec<TaskItem>,
    #[serde(default)]
    pub note: String,
}

fn default_note_mode() -> String {
    "both".to_string()
}

impl Default for NoteTab {
    fn default() -> Self {
        Self {
            id: "pad-1".to_string(),
            title: "Quick List".to_string(),
            mode: "both".to_string(),
            tasks: vec![
                TaskItem {
                    id: "t-1".to_string(),
                    text: "Check out Kiro v1.2".to_string(),
                    done: false,
                },
            ],
            note: String::new(),
        }
    }
}
fn default_pinned_sites() -> Vec<PinnedSite> {
    Vec::new()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KiroConfig {
    pub theme: ThemeConfig,
    pub search_engine: String,
    pub adblock_enabled: bool,
    pub https_only: bool,
    pub strict_privacy: bool,
    pub private_by_default: bool,
    pub bookmarks: Vec<Bookmark>,
    #[serde(default = "default_pinned_sites")]
    pub pinned_sites: Vec<PinnedSite>,
    #[serde(default = "default_top")]
    pub tab_position: String,
    #[serde(default = "default_rounded")]
    pub tab_style: String,
    #[serde(default = "default_one")]
    pub ui_scale: f64,
    #[serde(default = "default_one")]
    pub animation_speed: f64,
    #[serde(default = "default_win_w")]
    pub window_width: f64,
    #[serde(default = "default_win_h")]
    pub window_height: f64,
    #[serde(default = "default_true")]
    pub show_bookmarks_bar: bool,
    #[serde(default = "default_true")]
    pub show_private_btn: bool,
    #[serde(default = "default_true")]
    pub show_history_btn: bool,
    #[serde(default)]
    pub custom_css: String,
    #[serde(default = "default_home_url")]
    pub home_url: String,
    #[serde(default = "default_home_title")]
    pub home_title: String,
    #[serde(default = "default_true")]
    pub show_newtab_search: bool,
    #[serde(default = "default_true")]
    pub show_newtab_pins: bool,
    #[serde(default = "default_download_mode")]
    pub download_mode: String,
    #[serde(default)]
    pub download_program: String,
    #[serde(default)]
    pub continue_downloads_in_background: bool,
    #[serde(default)]
    pub vpn_app: String,
    #[serde(default)]
    pub chrome_bg_color: String,
    #[serde(default)]
    pub chrome_bg_image: String,
    #[serde(default)]
    pub invert_scroll: bool,
    #[serde(default = "default_pw_manager")]
    pub password_manager: String,
    #[serde(default = "default_true")]
    pub biometric_unlock: bool,
    #[serde(default = "default_true")]
    pub require_master_on_restart: bool,
    #[serde(default)]
    pub keepassxc_db_path: String,
    #[serde(default)]
    pub custom_pw_cmd: String,
    #[serde(default = "default_efficiency_mode")]
    pub efficiency_mode: String,
    #[serde(default = "default_true")]
    pub auto_sleep_tabs: bool,
    #[serde(default = "default_true")]
    pub strip_trackers: bool,
    #[serde(default = "default_true")]
    pub block_popups: bool,
    #[serde(default = "default_true")]
    pub trackpad_gestures: bool,
    #[serde(default)]
    pub scroll_haptics_enabled: bool,
    #[serde(default)]
    pub hover_haptics_enabled: bool,
    #[serde(default)]
    pub zoom_haptics_enabled: bool,
    #[serde(default = "default_haptics_pattern")]
    pub scroll_haptics_pattern: String,
    #[serde(default = "default_haptics_step")]
    pub scroll_haptics_step: u32,
    #[serde(default = "default_haptics_strength")]
    pub scroll_haptics_strength: u8,
    #[serde(default = "default_true")]
    pub hdr_preferred: bool,
    #[serde(default = "default_true")]
    pub adaptive_refresh_rate: bool,
    #[serde(default = "default_true")]
    pub smart_dark_mode: bool,
    #[serde(default = "default_toolbar_order")]
    pub toolbar_order: Vec<String>,
    #[serde(default)]
    pub hidden_tools: Vec<String>,
    #[serde(default)]
    pub close_tabs_on_switch: bool,
    #[serde(default)]
    pub shortcuts: ShortcutsConfig,
    #[serde(default)]
    pub default_mic: String,
    #[serde(default)]
    pub default_cam: String,
    #[serde(default)]
    pub default_speaker: String,
    #[serde(default)]
    pub site_media_permissions: std::collections::HashMap<String, String>,
}

impl Default for KiroConfig {
    fn default() -> Self {
        Self {
            theme: ThemeConfig::default(),
            search_engine: "https://www.startpage.com/sp/search?query=".to_string(),
            adblock_enabled: true,
            https_only: true,
            strict_privacy: true,
            private_by_default: false,
            bookmarks: Vec::new(),
            pinned_sites: default_pinned_sites(),
            tab_position: "top".to_string(),
            tab_style: "rounded".to_string(),
            ui_scale: 1.0,
            animation_speed: 1.0,
            window_width: 1280.0,
            window_height: 820.0,
            show_bookmarks_bar: true,
            show_private_btn: true,
            show_history_btn: true,
            custom_css: String::new(),
            home_url: "kiro://newtab".to_string(),
            home_title: "Kiro Web Browser".to_string(),
            show_newtab_search: true,
            show_newtab_pins: true,
            download_mode: "ask".to_string(),
            download_program: String::new(),
            continue_downloads_in_background: false,
            vpn_app: String::new(),
            chrome_bg_color: String::new(),
            chrome_bg_image: String::new(),
            invert_scroll: false,
            password_manager: "kiro".to_string(),
            biometric_unlock: true,
            require_master_on_restart: true,
            keepassxc_db_path: String::new(),
            custom_pw_cmd: String::new(),
            efficiency_mode: "auto".to_string(),
            auto_sleep_tabs: true,
            strip_trackers: true,
            block_popups: true,
            trackpad_gestures: true,
            scroll_haptics_enabled: false,
            hover_haptics_enabled: false,
            zoom_haptics_enabled: false,
            scroll_haptics_pattern: "alignment".to_string(),
            scroll_haptics_step: 48,
            scroll_haptics_strength: 3,
            hdr_preferred: true,
            adaptive_refresh_rate: true,
            smart_dark_mode: true,
            toolbar_order: default_toolbar_order(),
            hidden_tools: Vec::new(),
            close_tabs_on_switch: false,
            shortcuts: ShortcutsConfig::default(),
            default_mic: String::new(),
            default_cam: String::new(),
            default_speaker: String::new(),
            site_media_permissions: std::collections::HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub id: String,
    pub filename: String,
    pub url: String,
    pub path: String,
    pub status: String,
    pub timestamp: u64,
}

pub fn user_downloads_dir() -> PathBuf {
    let dir = user_home_dir().join("Downloads");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_downloads() -> Vec<DownloadEntry> {
    let path = kiro_dir().join("downloads.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(items) = serde_json::from_str::<Vec<DownloadEntry>>(&raw) {
            return items;
        }
    }
    Vec::new()
}

pub fn save_downloads(items: &[DownloadEntry]) {
    let path = kiro_dir().join("downloads.json");
    if let Ok(json) = serde_json::to_string_pretty(items) {
        let _ = fs::write(path, json);
    }
}

pub fn user_home_dir() -> PathBuf {
    if let Some(h) = env::var_os("HOME") {
        return PathBuf::from(h);
    }
    if let Some(up) = env::var_os("USERPROFILE") {
        return PathBuf::from(up);
    }
    env::temp_dir()
}

pub fn kiro_dir() -> PathBuf {
    let dir = user_home_dir().join(".kiro");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn sanitize_account_id(name: &str) -> String {
    let s: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = s.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "account".to_string()
    } else {
        trimmed
    }
}

pub fn load_accounts_state() -> AccountsState {
    let path = kiro_dir().join("accounts.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(st) = serde_json::from_str::<AccountsState>(&raw) {
            if !st.accounts.is_empty() {
                return st;
            }
        }
    }
    let st = AccountsState::default();
    save_accounts_state(&st);
    st
}

pub fn save_accounts_state(state: &AccountsState) {
    let path = kiro_dir().join("accounts.json");
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}

pub fn active_account_id() -> String {
    load_accounts_state().active_id
}

pub fn account_dir(id: &str) -> PathBuf {
    let safe_id = sanitize_account_id(id);
    let dir = kiro_dir().join("accounts").join(safe_id);
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn account_has_data(id: &str) -> bool {
    let safe_id = sanitize_account_id(id);
    let dir = kiro_dir().join("accounts").join(safe_id);
    if !dir.exists() {
        return false;
    }
    for name in ["history.json", "notes.json", "tabs.json"] {
        let p = dir.join(name);
        if let Ok(raw) = fs::read_to_string(&p) {
            let t = raw.trim();
            if !t.is_empty() && t != "[]" && t != "{}" {
                return true;
            }
        }
    }
    let wd = dir.join("web-data");
    if let Ok(entries) = fs::read_dir(wd) {
        if entries.flatten().next().is_some() {
            return true;
        }
    }
    false
}

pub fn delete_account_data(id: &str) {
    let safe_id = sanitize_account_id(id);
    if safe_id == "personal" || id.trim().is_empty() {
        return;
    }
    let dir = kiro_dir().join("accounts").join(safe_id);
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
}

pub fn active_account_dir() -> PathBuf {
    account_dir(&active_account_id())
}

pub fn webkit_data_dir(id: &str) -> PathBuf {
    let dir = account_dir(id).join("web-data");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn extensions_dir() -> PathBuf {
    let dir = active_account_dir().join("extensions");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_config_for(id: &str) -> KiroConfig {
    let path = account_dir(id).join("config.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<KiroConfig>(&raw) {
            if cfg.tab_position != "top" && cfg.tab_position != "bottom" {
                cfg.tab_position = "top".to_string();
                save_config_for(id, &cfg);
            }
            return cfg;
        }
    }
    let cfg = KiroConfig::default();
    save_config_for(id, &cfg);
    cfg
}

pub fn save_config_for(id: &str, cfg: &KiroConfig) {
    let path = account_dir(id).join("config.json");
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}

pub fn save_config(cfg: &KiroConfig) {
    save_config_for(&active_account_id(), cfg);
}

pub fn load_history() -> Vec<HistoryEntry> {
    let path = active_account_dir().join("history.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(items) = serde_json::from_str::<Vec<HistoryEntry>>(&raw) {
            return items;
        }
    }
    Vec::new()
}

pub fn append_history(title: &str, url: &str) {
    if url.starts_with("kiro://") || url.is_empty() || url == "about:blank" {
        return;
    }
    let mut items = load_history();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if items.first().map(|h| h.url.as_str()) != Some(url) {
        items.insert(
            0,
            HistoryEntry {
                title: title.to_string(),
                url: url.to_string(),
                timestamp: ts,
            },
        );
        items.truncate(300);
        if let Ok(json) = serde_json::to_string_pretty(&items) {
            let _ = fs::write(active_account_dir().join("history.json"), json);
        }
    }
}

pub fn clear_history() {
    let _ = fs::write(active_account_dir().join("history.json"), "[]");
}

pub fn load_userscripts() -> String {
    let dir = extensions_dir();
    let mut combined = String::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("js") {
                if let Ok(js) = fs::read_to_string(&path) {
                    combined.push_str(&js);
                    combined.push('\n');
                }
            }
        }
    }
    combined
}


pub fn load_notes() -> Vec<NoteTab> {
    let path = active_account_dir().join("notes.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(items) = serde_json::from_str::<Vec<NoteTab>>(&raw) {
            if !items.is_empty() {
                return items;
            }
        }
    }
    vec![NoteTab::default()]
}

pub fn save_notes(items: &[NoteTab]) {
    let path = active_account_dir().join("notes.json");
    if let Ok(json) = serde_json::to_string_pretty(items) {
        let _ = fs::write(path, json);
    }
}


fn default_half() -> f64 {
    0.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub private: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSession {
    #[serde(default)]
    pub tabs: Vec<SavedTab>,
    #[serde(default)]
    pub active_index: usize,
    #[serde(default)]
    pub split_partner_index: Option<usize>,
    #[serde(default)]
    pub split_right_focused: bool,
    #[serde(default = "default_half")]
    pub split_ratio: f64,
}

impl Default for SavedSession {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_index: 0,
            split_partner_index: None,
            split_right_focused: false,
            split_ratio: 0.5,
        }
    }
}

pub fn load_saved_session_for(id: &str) -> SavedSession {
    let path = account_dir(id).join("tabs.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(session) = serde_json::from_str::<SavedSession>(&raw) {
            if !session.tabs.is_empty() {
                return session;
            }
        }
        // Backward-compatibility with legacy Vec<SavedTab> tabs.json
        if let Ok(items) = serde_json::from_str::<Vec<SavedTab>>(&raw) {
            if !items.is_empty() {
                return SavedSession {
                    tabs: items,
                    ..Default::default()
                };
            }
        }
    }
    SavedSession::default()
}

pub fn save_saved_session_for(id: &str, session: &SavedSession) {
    let path = account_dir(id).join("tabs.json");
    if let Ok(json) = serde_json::to_string_pretty(session) {
        let _ = fs::write(path, json);
    }
}
