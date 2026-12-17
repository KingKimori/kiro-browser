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
    "keychain".to_string()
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
fn default_pinned_sites() -> Vec<PinnedSite> {
    vec![
        PinnedSite {
            title: "Startpage".to_string(),
            url: "https://www.startpage.com".to_string(),
            icon: "🛡️".to_string(),
        },
        PinnedSite {
            title: "YouTube".to_string(),
            url: "https://www.youtube.com".to_string(),
            icon: "▶️".to_string(),
        },
        PinnedSite {
            title: "GitHub".to_string(),
            url: "https://github.com".to_string(),
            icon: "💻".to_string(),
        },
    ]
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
    pub chrome_bg_color: String,
    #[serde(default)]
    pub chrome_bg_image: String,
    #[serde(default)]
    pub invert_scroll: bool,
    #[serde(default = "default_pw_manager")]
    pub password_manager: String,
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
            bookmarks: vec![
                Bookmark {
                    id: "bm-startpage".to_string(),
                    title: "Startpage".to_string(),
                    url: "https://www.startpage.com".to_string(),
                    is_folder: false,
                    parent_id: None,
                    pinned: true,
                    emoji: "🌐".to_string(),
                },
                Bookmark {
                    id: "bm-github".to_string(),
                    title: "GitHub".to_string(),
                    url: "https://github.com".to_string(),
                    is_folder: false,
                    parent_id: None,
                    pinned: true,
                    emoji: "💻".to_string(),
                },
            ],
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
            chrome_bg_color: String::new(),
            chrome_bg_image: String::new(),
            invert_scroll: false,
            password_manager: "keychain".to_string(),
            keepassxc_db_path: String::new(),
            custom_pw_cmd: String::new(),
            efficiency_mode: "auto".to_string(),
            auto_sleep_tabs: true,
            strip_trackers: true,
            block_popups: true,
            trackpad_gestures: true,
            scroll_haptics_enabled: false,
            scroll_haptics_pattern: "alignment".to_string(),
            scroll_haptics_step: 48,
            scroll_haptics_strength: 3,
            hdr_preferred: true,
            adaptive_refresh_rate: true,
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
    let dir = kiro_dir().join("accounts").join(id);
    let _ = fs::create_dir_all(&dir);
    dir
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
        if let Ok(cfg) = serde_json::from_str::<KiroConfig>(&raw) {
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
