use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use zeroize::{Zeroize, Zeroizing};

#[derive(Debug, Clone, Serialize)]
pub struct DetectedApp {
    pub id: String,
    pub name: String,
    pub installed: bool,
    pub launch_target: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PasswordManagerStatus {
    pub keepassxc_installed: bool,
    pub keepassxc_path: String,
    pub vault_ready: bool,
    pub vault_encrypted: bool,
    pub vault_unlocked: bool,
    pub vault_count: usize,
    pub biometric_available: bool,
    pub biometric_label: String,
    pub installed_apps: Vec<DetectedApp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct VaultEntry {
    domain: String,
    username: String,
    password: String,
    #[serde(default)]
    updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct EncryptedVaultFile {
    version: u32,
    kdf: String,
    salt: String,
    nonce: String,
    ciphertext: String,
}

struct VaultSession {
    key: Option<[u8; 32]>,
    salt: Option<Vec<u8>>,
    entries: Option<Vec<VaultEntry>>,
    verified_this_session: bool,
    failed_attempts: u32,
    lockout_until: Option<Instant>,
}

impl VaultSession {
    const fn new() -> Self {
        Self {
            key: None,
            salt: None,
            entries: None,
            verified_this_session: false,
            failed_attempts: 0,
            lockout_until: None,
        }
    }

    fn lock(&mut self) {
        if let Some(ref mut k) = self.key {
            k.zeroize();
        }
        if let Some(ref mut entries) = self.entries {
            for e in entries.iter_mut() {
                e.username.zeroize();
                e.password.zeroize();
            }
        }
        self.key = None;
        self.salt = None;
        self.entries = None;
        self.verified_this_session = false;
    }
}

fn vault_session() -> &'static Mutex<VaultSession> {
    static SESSION: OnceLock<Mutex<VaultSession>> = OnceLock::new();
    SESSION.get_or_init(|| Mutex::new(VaultSession::new()))
}

fn kiro_dir() -> PathBuf {
    crate::config::kiro_dir()
}

fn legacy_vault_path() -> PathBuf {
    kiro_dir().join("vault.json")
}

fn vault_enc_path() -> PathBuf {
    kiro_dir().join("vault.enc")
}

fn set_private_perms(path: &PathBuf) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(path) {
            let mut perms = meta.permissions();
            perms.set_mode(0o600);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

fn derive_key(master_password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(master_password.as_bytes(), salt, &mut key)
        .map_err(|e| format!("Key derivation failed: {}", e))?;
    Ok(key)
}

fn encrypt_entries(entries: &[VaultEntry], key: &[u8; 32], salt: &[u8]) -> Result<EncryptedVaultFile, String> {
    let mut nonce_bytes = [0u8; 12];
    getrandom::getrandom(&mut nonce_bytes)
        .map_err(|e| format!("Random nonce generation failed: {}", e))?;
    let plain = Zeroizing::new(
        serde_json::to_vec(entries)
            .map_err(|e| format!("Failed to serialize vault: {}", e))?,
    );
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| format!("Cipher init failed: {}", e))?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plain.as_ref())
        .map_err(|_| "Encryption failed.".to_string())?;
    Ok(EncryptedVaultFile {
        version: 1,
        kdf: "argon2id".to_string(),
        salt: B64.encode(salt),
        nonce: B64.encode(nonce_bytes),
        ciphertext: B64.encode(ciphertext),
    })
}

fn decrypt_entries(file: &EncryptedVaultFile, key: &[u8; 32]) -> Result<Vec<VaultEntry>, String> {
    let nonce_bytes = B64
        .decode(&file.nonce)
        .map_err(|_| "Corrupted vault nonce.".to_string())?;
    if nonce_bytes.len() != 12 {
        return Err("Invalid vault nonce length.".to_string());
    }
    let ct = B64
        .decode(&file.ciphertext)
        .map_err(|_| "Corrupted vault data.".to_string())?;
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| format!("Cipher init failed: {}", e))?;
    let plain = Zeroizing::new(
        cipher
            .decrypt(Nonce::from_slice(&nonce_bytes), ct.as_ref())
            .map_err(|_| "Incorrect master password.".to_string())?,
    );
    serde_json::from_slice::<Vec<VaultEntry>>(&plain)
        .map_err(|_| "Vault data could not be parsed.".to_string())
}

fn write_encrypted_file(enc: &EncryptedVaultFile) -> Result<(), String> {
    let p = vault_enc_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let data = serde_json::to_string_pretty(enc)
        .map_err(|e| format!("Failed to encode encrypted vault: {}", e))?;
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&p)
            .map_err(|e| format!("Failed to write vault.enc: {}", e))?;
        f.write_all(data.as_bytes())
            .map_err(|e| format!("Failed to write vault.enc: {}", e))?;
    }
    #[cfg(not(unix))]
    {
        std::fs::write(&p, data).map_err(|e| format!("Failed to write vault.enc: {}", e))?;
    }
    set_private_perms(&p);
    Ok(())
}

fn read_encrypted_file() -> Option<EncryptedVaultFile> {
    let raw = std::fs::read_to_string(vault_enc_path()).ok()?;
    serde_json::from_str::<EncryptedVaultFile>(&raw).ok()
}

fn load_legacy_vault() -> Vec<VaultEntry> {
    let p = legacy_vault_path();
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<VaultEntry>>(&raw).unwrap_or_default()
}

pub fn is_vault_configured() -> bool {
    vault_enc_path().exists()
}

pub fn is_vault_unlocked() -> bool {
    vault_session()
        .lock()
        .map(|s| s.verified_this_session && s.key.is_some())
        .unwrap_or(false)
}

pub fn lock_vault() {
    if let Ok(mut s) = vault_session().lock() {
        s.lock();
    }
    if let Ok(mut cache) = login_cache().lock() {
        cache.clear();
    }
}

fn check_lockout(s: &VaultSession) -> Result<(), String> {
    if let Some(until) = s.lockout_until {
        let now = Instant::now();
        if now < until {
            let secs = (until - now).as_secs().max(1);
            return Err(format!(
                "Too many wrong master password attempts. Try again in {}s.",
                secs
            ));
        }
    }
    Ok(())
}

fn record_failed_attempt(s: &mut VaultSession) -> String {
    s.failed_attempts = s.failed_attempts.saturating_add(1);
    if s.failed_attempts >= 5 {
        let step = (s.failed_attempts - 5).min(3);
        let secs = (30u64 << step).min(300);
        s.lockout_until = Some(Instant::now() + Duration::from_secs(secs));
        format!(
            "Incorrect master password ({} failed attempts). Vault locked for {}s.",
            s.failed_attempts, secs
        )
    } else {
        let left = 5 - s.failed_attempts;
        format!(
            "Incorrect master password. {} attempt{} remaining before cooldown.",
            left,
            if left == 1 { "" } else { "s" }
        )
    }
}

pub fn setup_vault_master(master_password: &str) -> Result<String, String> {
    let mp = master_password;
    if mp.len() < 8 {
        return Err("Master password must be at least 8 characters.".to_string());
    }
    if is_vault_configured() {
        return Err("Kiro Vault already has a master password. Unlock it first.".to_string());
    }
    let mut salt = [0u8; 16];
    getrandom::getrandom(&mut salt).map_err(|e| format!("Random salt failed: {}", e))?;
    let key = derive_key(mp, &salt)?;
    let migrated = load_legacy_vault();
    let count = migrated.len();
    let enc = encrypt_entries(&migrated, &key, &salt)?;
    write_encrypted_file(&enc)?;

    // Remove legacy plaintext vault.json once migrated into AES-256-GCM vault.enc
    if legacy_vault_path().exists() {
        let _ = std::fs::remove_file(legacy_vault_path());
    }

    if let Ok(mut s) = vault_session().lock() {
        s.key = Some(key);
        s.salt = Some(salt.to_vec());
        s.entries = Some(migrated);
        s.verified_this_session = true;
        s.failed_attempts = 0;
        s.lockout_until = None;
    }
    Ok(if count > 0 {
        format!(
            "Encrypted Kiro Vault created (AES-256-GCM + Argon2id) and migrated {} saved login{}.",
            count,
            if count == 1 { "" } else { "s" }
        )
    } else {
        "Encrypted Kiro Vault created (AES-256-GCM + Argon2id) and unlocked for this session."
            .to_string()
    })
}

pub fn unlock_vault_with_password(master_password: &str) -> Result<String, String> {
    if !is_vault_configured() {
        return setup_vault_master(master_password);
    }
    {
        let s = vault_session().lock().map_err(|_| "Vault lock error.".to_string())?;
        check_lockout(&s)?;
    }
    let enc = read_encrypted_file()
        .ok_or_else(|| "Could not read ~/.kiro/vault.enc.".to_string())?;
    let salt = B64
        .decode(&enc.salt)
        .map_err(|_| "Corrupted vault salt.".to_string())?;
    let mut key = derive_key(master_password, &salt)?;
    match decrypt_entries(&enc, &key) {
        Ok(entries) => {
            let count = entries.len();
            if let Ok(mut s) = vault_session().lock() {
                s.key = Some(key);
                s.salt = Some(salt);
                s.entries = Some(entries);
                s.verified_this_session = true;
                s.failed_attempts = 0;
                s.lockout_until = None;
            }
            Ok(format!(
                "Kiro Vault unlocked ({} saved login{}). Touch ID / Windows Hello ready for this session.",
                count,
                if count == 1 { "" } else { "s" }
            ))
        }
        Err(_) => {
            key.zeroize();
            let msg = if let Ok(mut s) = vault_session().lock() {
                record_failed_attempt(&mut s)
            } else {
                "Incorrect master password.".to_string()
            };
            Err(msg)
        }
    }
}

fn ensure_vault_unlocked(reason: &str, biometric_unlock: bool) -> Result<(), String> {
    if !is_vault_configured() {
        let Some(mp) = prompt_master_password("Create a Master Password for your encrypted Kiro Vault:") else {
            return Err("Kiro Vault setup cancelled.".to_string());
        };
        let _ = setup_vault_master(&mp)?;
        return Ok(());
    }

    let already_verified = vault_session()
        .lock()
        .map(|s| s.verified_this_session && s.key.is_some())
        .unwrap_or(false);

    if already_verified {
        // After first master-password unlock of this browser session,
        // subsequent unlocks use Touch ID / Windows Hello (when enabled).
        if biometric_unlock {
            authenticate_biometric(reason)?;
        }
        return Ok(());
    }

    // First unlock after browser launch always requires master password
    {
        let s = vault_session().lock().map_err(|_| "Vault lock error.".to_string())?;
        check_lockout(&s)?;
    }
    let Some(mp) = prompt_master_password("Enter your Kiro Vault Master Password (required once per session):") else {
        return Err("Kiro Vault unlock cancelled.".to_string());
    };
    let _ = unlock_vault_with_password(&mp)?;
    Ok(())
}

pub fn extract_domain(url: &str) -> Option<String> {
    let clean = url
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let host = clean.split('/').next()?.split(':').next()?.trim();
    if host.is_empty() || host.starts_with("kiro") {
        None
    } else {
        Some(host.trim_start_matches("www.").to_lowercase())
    }
}

fn root_domain(domain: &str) -> Option<String> {
    let parts: Vec<&str> = domain.split('.').collect();
    if parts.len() > 2 {
        Some(parts[parts.len() - 2..].join("."))
    } else {
        None
    }
}

fn domain_candidates(clean: &str) -> Vec<String> {
    let mut out = vec![clean.to_string(), format!("www.{}", clean)];
    if let Some(root) = root_domain(clean) {
        if root != clean {
            out.push(root.clone());
            out.push(format!("www.{}", root));
        }
    }
    out
}

pub fn find_keepassxc_cli() -> Option<String> {
    let candidates: &[&str] = &[
        "keepassxc-cli",
        #[cfg(target_os = "macos")]
        "/Applications/KeePassXC.app/Contents/MacOS/keepassxc-cli",
        #[cfg(target_os = "macos")]
        "/opt/homebrew/bin/keepassxc-cli",
        #[cfg(target_os = "macos")]
        "/usr/local/bin/keepassxc-cli",
        #[cfg(target_os = "windows")]
        r"C:\Program Files\KeePassXC\keepassxc-cli.exe",
        #[cfg(target_os = "windows")]
        r"C:\Program Files (x86)\KeePassXC\keepassxc-cli.exe",
        #[cfg(target_os = "linux")]
        "/usr/bin/keepassxc-cli",
    ];
    for c in candidates {
        if c.contains('/') || c.contains('\\') {
            if PathBuf::from(c).exists() {
                return Some((*c).to_string());
            }
        } else if Command::new(c).arg("--version").output().is_ok() {
            return Some((*c).to_string());
        }
    }
    None
}

#[cfg(target_os = "macos")]
#[link(name = "LocalAuthentication", kind = "framework")]
extern "C" {}

#[cfg(target_os = "macos")]
fn check_macos_biometrics() -> (bool, String) {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    unsafe {
        let Some(cls) = AnyClass::get("LAContext") else {
            return (false, "Touch ID unavailable".to_string());
        };
        let ctx: *mut AnyObject = msg_send![cls, new];
        if ctx.is_null() {
            return (false, "Touch ID unavailable".to_string());
        }
        let mut err: *mut AnyObject = std::ptr::null_mut();
        let can_bio: bool = msg_send![ctx, canEvaluatePolicy: 1isize, error: &mut err];
        let _: () = msg_send![ctx, release];
        if can_bio {
            (true, "Touch ID Ready".to_string())
        } else {
            (true, "Device Password Auth Ready".to_string())
        }
    }
}

#[cfg(target_os = "macos")]
pub fn authenticate_biometric(reason: &str) -> Result<(), String> {
    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use std::ffi::CString;
    use std::sync::{Arc, Condvar, Mutex as StdMutex};

    let c_reason = CString::new(reason).unwrap_or_else(|_| CString::new("Unlock Kiro Vault").unwrap());
    let result = Arc::new((StdMutex::new(None::<Result<(), String>>), Condvar::new()));
    let result_cb = Arc::clone(&result);

    unsafe {
        let Some(la_cls) = AnyClass::get("LAContext") else {
            return Err("Touch ID framework unavailable.".to_string());
        };
        let Some(str_cls) = AnyClass::get("NSString") else {
            return Err("NSString unavailable.".to_string());
        };
        let ctx: *mut AnyObject = msg_send![la_cls, new];
        if ctx.is_null() {
            return Err("Could not initialize Touch ID context.".to_string());
        }
        let reason_ns: *mut AnyObject =
            msg_send![str_cls, stringWithUTF8String: c_reason.as_ptr()];

        let mut can_err: *mut AnyObject = std::ptr::null_mut();
        let can_eval: bool = msg_send![ctx, canEvaluatePolicy: 2isize, error: &mut can_err];
        if !can_eval {
            let _: () = msg_send![ctx, release];
            return Ok(());
        }

        let block = RcBlock::new(move |success: objc2::runtime::Bool, _err: *mut AnyObject| {
            let (lock, cvar) = &*result_cb;
            let mut guard = lock.lock().unwrap();
            *guard = Some(if success.as_bool() {
                Ok(())
            } else {
                Err("Authentication cancelled.".to_string())
            });
            cvar.notify_all();
        });

        let _: () = msg_send![
            ctx,
            evaluatePolicy: 2isize,
            localizedReason: reason_ns,
            reply: &*block
        ];

        let (lock, cvar) = &*result;
        let mut guard = lock.lock().unwrap();
        let waited = cvar
            .wait_timeout_while(guard, std::time::Duration::from_secs(60), |v| v.is_none())
            .unwrap();
        guard = waited.0;
        let out = guard
            .take()
            .unwrap_or_else(|| Err("Authentication timed out.".to_string()));
        let _: () = msg_send![ctx, release];
        out
    }
}

#[cfg(target_os = "windows")]
pub fn authenticate_biometric(reason: &str) -> Result<(), String> {
    let safe_reason = reason.replace('\'', "''");
    let script = format!(
        "[Windows.Security.Credentials.UI.UserConsentVerifier,Windows.Security.Credentials.UI,ContentType=WindowsRuntime]|Out-Null; \
         $avail=[Windows.Security.Credentials.UI.UserConsentVerifier]::CheckAvailabilityAsync().GetAwaiter().GetResult(); \
         if($avail -eq 'Available'){{ \
           $r=[Windows.Security.Credentials.UI.UserConsentVerifier]::RequestVerificationAsync('{}').GetAwaiter().GetResult(); \
           if($r -eq 'Verified'){{ 'OK' }} else {{ 'CANCEL' }} \
         }} else {{ 'UNAVAILABLE' }}",
        safe_reason
    );
    let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
    else {
        return Ok(());
    };
    let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if txt.contains("CANCEL") {
        Err("Windows Hello authentication cancelled.".to_string())
    } else {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
pub fn authenticate_biometric(_reason: &str) -> Result<(), String> {
    Ok(())
}

pub fn detect_password_managers() -> PasswordManagerStatus {
    let kp = find_keepassxc_cli();
    let installed_apps = detect_installed_apps();
    let kp_installed = kp.is_some()
        || installed_apps
            .iter()
            .any(|a| a.id == "keepassxc" && a.installed);
    let (unlocked, count) = vault_session()
        .lock()
        .map(|s| {
            let cnt = s
                .entries
                .as_ref()
                .map(|e| e.len())
                .unwrap_or_else(|| load_legacy_vault().len());
            (s.verified_this_session && s.key.is_some(), cnt)
        })
        .unwrap_or((false, 0));

    #[cfg(target_os = "macos")]
    let (bio_ok, bio_lbl) = check_macos_biometrics();
    #[cfg(target_os = "windows")]
    let (bio_ok, bio_lbl) = check_windows_biometrics();
    #[cfg(target_os = "linux")]
    let (bio_ok, bio_lbl) = (false, "Biometrics (macOS/Windows)".to_string());

    PasswordManagerStatus {
        keepassxc_installed: kp_installed,
        keepassxc_path: kp.unwrap_or_default(),
        vault_ready: true,
        vault_encrypted: is_vault_configured(),
        vault_unlocked: unlocked,
        vault_count: count,
        biometric_available: bio_ok,
        biometric_label: bio_lbl,
        installed_apps,
    }
}

fn login_cache() -> &'static Mutex<HashMap<String, (String, String)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (String, String)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn is_login_cached_same(domain: &str, username: &str, password: &str) -> bool {
    let clean = extract_domain(domain).unwrap_or_else(|| domain.trim().to_lowercase());
    let cands = domain_candidates(&clean);
    if let Ok(cache) = login_cache().lock() {
        for c in &cands {
            if let Some((u, p)) = cache.get(c) {
                if u == username && p == password {
                    return true;
                }
            }
        }
    }
    if let Ok(s) = vault_session().lock() {
        if let Some(ref entries) = s.entries {
            return entries.iter().any(|e| {
                cands.iter().any(|c| c == &e.domain)
                    && e.username == username
                    && e.password == password
            });
        }
    }
    false
}

pub fn probe_vault_login(domain: &str) -> Option<String> {
    let clean = extract_domain(domain).unwrap_or_else(|| domain.trim().to_lowercase());
    let cands = domain_candidates(&clean);
    if let Ok(s) = vault_session().lock() {
        if let Some(ref entries) = s.entries {
            for c in &cands {
                if let Some(hit) = entries.iter().find(|e| &e.domain == c) {
                    return Some(hit.username.clone());
                }
            }
        }
    }
    None
}

pub fn find_vault_password(
    domain: &str,
    biometric_unlock: bool,
) -> Result<Option<(String, String)>, String> {
    let clean = extract_domain(domain).unwrap_or_else(|| domain.trim().to_lowercase());
    ensure_vault_unlocked(
        &format!("Unlock Kiro Vault to autofill {}", clean),
        biometric_unlock,
    )?;

    let cands = domain_candidates(&clean);
    let hit = vault_session()
        .lock()
        .ok()
        .and_then(|s| {
            s.entries.as_ref().and_then(|entries| {
                cands
                    .iter()
                    .find_map(|c| entries.iter().find(|e| &e.domain == c))
                    .cloned()
            })
        });
    let Some(entry) = hit else {
        return Ok(None);
    };
    if let Ok(mut cache) = login_cache().lock() {
        cache.insert(clean, (entry.username.clone(), entry.password.clone()));
    }
    Ok(Some((entry.username, entry.password)))
}

pub fn save_vault_password(domain: &str, username: &str, password: &str) -> Result<String, String> {
    let clean = extract_domain(domain).unwrap_or_else(|| domain.trim().to_lowercase());
    if clean.is_empty() || password.is_empty() {
        return Err("Enter a website and password.".to_string());
    }
    ensure_vault_unlocked(&format!("Unlock Kiro Vault to save {}", clean), true)?;

    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let (entries_snapshot, key, salt) = {
        let mut s = vault_session()
            .lock()
            .map_err(|_| "Vault lock error.".to_string())?;
        let key = s.key.ok_or_else(|| "Kiro Vault is locked.".to_string())?;
        let salt = s
            .salt
            .clone()
            .ok_or_else(|| "Kiro Vault salt missing.".to_string())?;
        let entries = s.entries.get_or_insert_with(Vec::new);
        if let Some(existing) = entries.iter_mut().find(|e| e.domain == clean) {
            existing.username = username.to_string();
            existing.password = password.to_string();
            existing.updated_at = ts;
        } else {
            entries.push(VaultEntry {
                domain: clean.clone(),
                username: username.to_string(),
                password: password.to_string(),
                updated_at: ts,
            });
        }
        (entries.clone(), key, salt)
    };

    let enc = encrypt_entries(&entries_snapshot, &key, &salt)?;
    write_encrypted_file(&enc)?;

    if let Ok(mut cache) = login_cache().lock() {
        cache.insert(clean.clone(), (username.to_string(), password.to_string()));
    }
    Ok(format!("Encrypted & saved login for {} to Kiro Vault.", clean))
}

#[cfg(target_os = "macos")]
fn prompt_master_password(prompt: &str) -> Option<String> {
    let escaped = prompt.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "text returned of (display dialog \"{}\" default answer \"\" with hidden answer with title \"Kiro Vault\")",
        escaped
    );
    let out = Command::new("osascript")
        .args(["-e", &script])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string())
}

#[cfg(target_os = "linux")]
fn prompt_master_password(prompt: &str) -> Option<String> {
    if let Ok(out) = Command::new("zenity")
        .args([
            "--password",
            "--title=Kiro Vault",
            &format!("--text={}", prompt.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")),
        ])
        .output()
    {
        if out.status.success() {
            return Some(
                String::from_utf8_lossy(&out.stdout)
                    .trim_end_matches('\n')
                    .to_string(),
            );
        }
        return None;
    }
    if let Ok(out) = Command::new("kdialog")
        .args(["--password", prompt, "--title", "Kiro Vault"])
        .output()
    {
        if out.status.success() {
            return Some(
                String::from_utf8_lossy(&out.stdout)
                    .trim_end_matches('\n')
                    .to_string(),
            );
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn prompt_master_password(prompt: &str) -> Option<String> {
    let safe_prompt = prompt.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $f = New-Object System.Windows.Forms.Form; $f.Text='Kiro Vault'; $f.Width=380; $f.Height=155; $f.StartPosition='CenterScreen'; \
         $l = New-Object System.Windows.Forms.Label; $l.Text='{}'; $l.Left=14; $l.Top=12; $l.Width=340; $l.Height=32; \
         $t = New-Object System.Windows.Forms.TextBox; $t.UseSystemPasswordChar=$true; $t.Left=14; $t.Top=48; $t.Width=335; \
         $b = New-Object System.Windows.Forms.Button; $b.Text='Unlock'; $b.Left=274; $b.Top=80; $b.DialogResult=[System.Windows.Forms.DialogResult]::OK; \
         $f.AcceptButton=$b; $f.Controls.AddRange(@($l,$t,$b)); \
         if ($f.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $t.Text }}",
        safe_prompt
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout)
        .trim_end_matches(['\r', '\n'])
        .to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn expand_tilde(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest).to_string_lossy().to_string();
        }
    }
    path.to_string()
}

pub fn save_keepassxc_password(
    db_path: &str,
    domain: &str,
    username: &str,
    password: &str,
    _biometric_unlock: bool,
) -> Result<String, String> {
    let cli = find_keepassxc_cli().ok_or_else(|| {
        "KeePassXC CLI not found. Install KeePassXC on this computer first.".to_string()
    })?;
    let db = expand_tilde(db_path.trim());
    if db.is_empty() {
        return Err("Enter your KeePassXC (.kdbx) database path first.".to_string());
    }
    if !PathBuf::from(&db).exists() {
        return Err(format!("KeePassXC database not found: {}", db));
    }
    let Some(master) = prompt_master_password(&format!("Unlock KeePassXC to save {}", domain)) else {
        return Err("KeePassXC unlock cancelled.".to_string());
    };

    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(&cli)
        .args([
            "add",
            "-u",
            username,
            "--url",
            &format!("https://{}", domain),
            "-p",
            &db,
            domain,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to run keepassxc-cli: {}", e))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{}\n{}", master, password);
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("KeePassXC error: {}", e))?;
    if out.status.success() {
        Ok(format!("Saved {} login to KeePassXC database.", domain))
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            "Could not save login to KeePassXC.".to_string()
        } else {
            format!("KeePassXC: {}", err)
        })
    }
}

pub fn find_custom_pw_password(
    cmd_template: &str,
    domain: &str,
    url: &str,
    biometric_unlock: bool,
) -> Result<Option<(String, String)>, String> {
    let tmpl = cmd_template.trim();
    if tmpl.is_empty() {
        return Err("Set a custom password manager command in Settings → Passwords.".to_string());
    }
    if biometric_unlock {
        authenticate_biometric(&format!("Authenticate to autofill {}", domain))?;
    }
    let rendered = tmpl.replace("{domain}", domain).replace("{url}", url);
    let mut parts = rendered.split_whitespace();
    let Some(bin) = parts.next() else {
        return Err("Custom password manager command is empty.".to_string());
    };
    let args: Vec<&str> = parts.collect();
    let out = Command::new(bin)
        .args(&args)
        .output()
        .map_err(|e| format!("Could not run '{}': {} (make sure it is installed)", bin, e))?;
    if !out.status.success() {
        return Ok(None);
    }
    let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if txt.is_empty() {
        return Ok(None);
    }
    let lines: Vec<&str> = txt
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() >= 2 {
        Ok(Some((lines[1].to_string(), lines[0].to_string())))
    } else if let Some((u, p)) = lines[0].split_once(':') {
        Ok(Some((u.to_string(), p.to_string())))
    } else {
        Ok(Some((String::new(), lines[0].to_string())))
    }
}

pub fn build_autofill_js(username: &str, password: &str) -> String {
    let u = serde_json::to_string(username).unwrap_or_else(|_| "\"\"".to_string());
    let p = serde_json::to_string(password).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(function(){{
  const u = {u};
  const p = {p};
  const setVal = (el, val) => {{
    if (!el || !val) return;
    const proto = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value');
    if (proto && proto.set) proto.set.call(el, val);
    else el.value = val;
    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
  }};
  const pw = document.querySelector('input[type="password"]');
  const user = document.querySelector('input[type="email"], input[name*="user" i], input[name*="login" i], input[type="text"]');
  if (user && u) setVal(user, u);
  if (pw && p) setVal(pw, p);
}})();"#,
        u = u,
        p = p
    )
}

pub fn pick_keepassxc_db() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let script =
            r#"POSIX path of (choose file with prompt "Choose KeePassXC Database (.kdbx)")"#;
        let out = Command::new("osascript")
            .args(["-e", script])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
            $f = New-Object System.Windows.Forms.OpenFileDialog; \
            $f.Title = 'Choose KeePassXC Database (.kdbx)'; \
            $f.Filter = 'KeePassXC Database (*.kdbx)|*.kdbx|All Files (*.*)|*.*'; \
            if ($f.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { $f.FileName }";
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
            .args([
                "--file-selection",
                "--title=Choose KeePassXC Database (.kdbx)",
                "--file-filter=KeePassXC (*.kdbx) | *.kdbx",
                "--file-filter=All files | *",
            ])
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
            .args(["--getopenfilename", ".", "*.kdbx|KeePassXC Database"])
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

pub fn manager_display_name(id: &str) -> &'static str {
    match id {
        "keepassxc" => "KeePassXC",
        "bitwarden" => "Bitwarden",
        "1password" => "1Password",
        "protonpass" => "Proton Pass",
        "apple_passwords" => "Apple Passwords",
        "custom" => "Custom Manager",
        _ => "Kiro Vault",
    }
}

fn first_existing(paths: &[&str]) -> Option<String> {
    for p in paths {
        if PathBuf::from(p).exists() {
            return Some((*p).to_string());
        }
    }
    None
}

fn find_in_path(bins: &[&str]) -> Option<String> {
    for b in bins {
        if Command::new(b).arg("--version").output().is_ok() {
            return Some((*b).to_string());
        }
    }
    None
}

pub fn detect_installed_apps() -> Vec<DetectedApp> {
    let mut apps = Vec::new();

    #[cfg(target_os = "macos")]
    let kp_app = first_existing(&[
        "/Applications/KeePassXC.app",
        "/Applications/Utilities/KeePassXC.app",
    ])
    .or_else(find_keepassxc_cli);
    #[cfg(target_os = "windows")]
    let kp_app = first_existing(&[
        r"C:\Program Files\KeePassXC\KeePassXC.exe",
        r"C:\Program Files (x86)\KeePassXC\KeePassXC.exe",
    ])
    .or_else(find_keepassxc_cli);
    #[cfg(target_os = "linux")]
    let kp_app = find_in_path(&["keepassxc"]).or_else(find_keepassxc_cli);
    apps.push(DetectedApp {
        id: "keepassxc".to_string(),
        name: "KeePassXC".to_string(),
        installed: kp_app.is_some(),
        launch_target: kp_app.unwrap_or_default(),
    });

    #[cfg(target_os = "macos")]
    let bw_app = first_existing(&["/Applications/Bitwarden.app"]).or_else(|| find_in_path(&["bw"]));
    #[cfg(target_os = "windows")]
    let bw_app = first_existing(&[r"C:\Program Files\Bitwarden\Bitwarden.exe"])
        .or_else(|| {
            std::env::var("LOCALAPPDATA").ok().and_then(|la| {
                let p = PathBuf::from(la)
                    .join("Programs")
                    .join("Bitwarden")
                    .join("Bitwarden.exe");
                if p.exists() {
                    Some(p.to_string_lossy().to_string())
                } else {
                    None
                }
            })
        })
        .or_else(|| find_in_path(&["bw"]));
    #[cfg(target_os = "linux")]
    let bw_app = find_in_path(&["bitwarden", "bitwarden-desktop", "bw"]);
    apps.push(DetectedApp {
        id: "bitwarden".to_string(),
        name: "Bitwarden".to_string(),
        installed: bw_app.is_some(),
        launch_target: bw_app.unwrap_or_default(),
    });

    #[cfg(target_os = "macos")]
    let op_app = first_existing(&[
        "/Applications/1Password.app",
        "/Applications/1Password 7 - Password Manager.app",
    ])
    .or_else(|| find_in_path(&["op"]));
    #[cfg(target_os = "windows")]
    let op_app = std::env::var("LOCALAPPDATA")
        .ok()
        .and_then(|la| {
            let p = PathBuf::from(la)
                .join("1Password")
                .join("app")
                .join("8")
                .join("1Password.exe");
            if p.exists() {
                Some(p.to_string_lossy().to_string())
            } else {
                None
            }
        })
        .or_else(|| find_in_path(&["op"]));
    #[cfg(target_os = "linux")]
    let op_app = find_in_path(&["1password", "op"]);
    apps.push(DetectedApp {
        id: "1password".to_string(),
        name: "1Password".to_string(),
        installed: op_app.is_some(),
        launch_target: op_app.unwrap_or_default(),
    });

    #[cfg(target_os = "macos")]
    let pp_app = first_existing(&["/Applications/Proton Pass.app"]);
    #[cfg(target_os = "windows")]
    let pp_app = std::env::var("LOCALAPPDATA").ok().and_then(|la| {
        let p = PathBuf::from(la)
            .join("Programs")
            .join("ProtonPass")
            .join("Proton Pass.exe");
        if p.exists() {
            Some(p.to_string_lossy().to_string())
        } else {
            None
        }
    });
    #[cfg(target_os = "linux")]
    let pp_app = find_in_path(&["proton-pass", "protonpass"]);
    apps.push(DetectedApp {
        id: "protonpass".to_string(),
        name: "Proton Pass".to_string(),
        installed: pp_app.is_some(),
        launch_target: pp_app.unwrap_or_default(),
    });

    #[cfg(target_os = "macos")]
    {
        let ap_app = first_existing(&[
            "/System/Applications/Passwords.app",
            "/Applications/Passwords.app",
        ]);
        apps.push(DetectedApp {
            id: "apple_passwords".to_string(),
            name: "Apple Passwords".to_string(),
            installed: ap_app.is_some(),
            launch_target: ap_app.unwrap_or_default(),
        });
    }

    apps
}

pub fn open_password_manager_app(manager_id: &str, db_path: &str) -> Result<String, String> {
    let name = manager_display_name(manager_id);
    if manager_id == "kiro" || manager_id.is_empty() {
        return Ok("Kiro Vault is built-in — use the Master Password box above to unlock.".to_string());
    }
    let apps = detect_installed_apps();
    let app = apps.iter().find(|a| a.id == manager_id);

    #[cfg(target_os = "macos")]
    {
        let mac_app_name = match manager_id {
            "keepassxc" => "KeePassXC",
            "bitwarden" => "Bitwarden",
            "1password" => "1Password",
            "protonpass" => "Proton Pass",
            "apple_passwords" => "Passwords",
            _ => return Err("Use your custom CLI app directly to authenticate.".to_string()),
        };
        if let Some(a) = app {
            if !a.installed {
                return Err(format!("{} is not installed on this Mac.", name));
            }
        }
        let mut cmd = Command::new("open");
        cmd.arg("-a").arg(mac_app_name);
        if manager_id == "keepassxc" {
            let db = expand_tilde(db_path.trim());
            if !db.is_empty() && PathBuf::from(&db).exists() {
                cmd.arg(&db);
            }
        }
        let _ = cmd
            .spawn()
            .map_err(|e| format!("Could not open {}: {}", name, e))?;
        return Ok(format!(
            "Opened {} — unlock it with your master password / Touch ID.",
            name
        ));
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(a) = app {
            if !a.installed {
                return Err(format!("{} is not installed on this PC.", name));
            }
            if manager_id == "keepassxc" {
                let db = expand_tilde(db_path.trim());
                if !db.is_empty() && PathBuf::from(&db).exists() {
                    Command::new("cmd")
                        .args(["/C", "start", "", &db])
                        .spawn()
                        .map_err(|e| format!("Could not open KeePassXC database: {}", e))?;
                    return Ok("Opened KeePassXC database — unlock it with your master password / Windows Hello.".to_string());
                }
            }
            if !a.launch_target.is_empty() {
                Command::new("cmd")
                    .args(["/C", "start", "", &a.launch_target])
                    .spawn()
                    .map_err(|e| format!("Could not open {}: {}", name, e))?;
                return Ok(format!(
                    "Opened {} — unlock it with your master password / Windows Hello.",
                    name
                ));
            }
        }
        return Err(format!("Could not find {} on this PC.", name));
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(a) = app {
            if !a.installed {
                return Err(format!("{} is not installed on this system.", name));
            }
            if manager_id == "keepassxc" {
                let db = expand_tilde(db_path.trim());
                if !db.is_empty() && PathBuf::from(&db).exists() {
                    let bin = if a.launch_target.contains("keepassxc-cli") {
                        "keepassxc"
                    } else {
                        &a.launch_target
                    };
                    Command::new(bin)
                        .arg(&db)
                        .spawn()
                        .or_else(|_| Command::new("xdg-open").arg(&db).spawn())
                        .map_err(|e| format!("Could not open KeePassXC: {}", e))?;
                    return Ok("Opened KeePassXC — unlock it with your master password.".to_string());
                }
            }
            if !a.launch_target.is_empty() {
                Command::new(&a.launch_target)
                    .spawn()
                    .map_err(|e| format!("Could not open {}: {}", name, e))?;
                return Ok(format!(
                    "Opened {} — unlock it with your master password.",
                    name
                ));
            }
        }
        return Err(format!("Could not find {} on this system.", name));
    }
}


pub fn pick_vault_import_file() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let script = r#"POSIX path of (choose file with prompt "Import Passwords (.csv, .json, .1pux, .opvault, .kdb, .kdbx)")"#;
        let out = Command::new("osascript").args(["-e", script]).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
            $f = New-Object System.Windows.Forms.OpenFileDialog; \
            $f.Title = 'Import Passwords into Kiro Vault'; \
            $f.Filter = 'Password Exports (*.csv;*.json;*.1pux;*.opvault;*.kdb;*.kdbx)|*.csv;*.json;*.1pux;*.opvault;*.kdb;*.kdbx|All Files (*.*)|*.*'; \
            if ($f.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { $f.FileName }";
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
            .args([
                "--file-selection",
                "--title=Import Passwords into Kiro Vault",
                "--file-filter=Password files | *.csv *.json *.1pux *.opvault *.kdb *.kdbx",
                "--file-filter=All files | *",
            ])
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
            .args([
                "--getopenfilename",
                ".",
                "*.csv *.json *.1pux *.opvault *.kdb *.kdbx|Password Exports",
            ])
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

pub fn pick_vault_export_path(format: &str) -> Option<String> {
    let ext = if format == "json" { "json" } else { "csv" };
    let default_name = format!("kiro-vault-export.{}", ext);
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "POSIX path of (choose file name with prompt \"Export Kiro Vault (.{})\" default name \"{}\")",
            ext, default_name
        );
        let out = Command::new("osascript").args(["-e", &script]).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }
    #[cfg(target_os = "windows")]
    {
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $f = New-Object System.Windows.Forms.SaveFileDialog; \
             $f.Title = 'Export Kiro Vault'; \
             $f.FileName = '{}'; \
             $f.Filter = '{} (*.{})|*.{}|All Files (*.*)|*.*'; \
             if ($f.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $f.FileName }}",
            default_name,
            ext.to_uppercase(),
            ext,
            ext
        );
        let out = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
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
            .args([
                "--file-selection",
                "--save",
                "--confirm-overwrite",
                &format!("--filename={}", default_name),
                "--title=Export Kiro Vault",
            ])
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
            .args(["--getsavefilename", &default_name])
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

fn verify_master_password_direct(master_password: &str) -> Result<(), String> {
    if !is_vault_configured() {
        return Err("Set a Kiro Vault master password first.".to_string());
    }
    {
        let s = vault_session().lock().map_err(|_| "Vault lock error.".to_string())?;
        check_lockout(&s)?;
    }
    let enc = read_encrypted_file()
        .ok_or_else(|| "Could not read ~/.kiro/vault.enc.".to_string())?;
    let salt = B64
        .decode(&enc.salt)
        .map_err(|_| "Corrupted vault salt.".to_string())?;
    let mut key = derive_key(master_password, &salt)?;
    match decrypt_entries(&enc, &key) {
        Ok(entries) => {
            if let Ok(mut s) = vault_session().lock() {
                s.key = Some(key);
                s.salt = Some(salt);
                s.entries = Some(entries);
                s.verified_this_session = true;
                s.failed_attempts = 0;
                s.lockout_until = None;
            }
            Ok(())
        }
        Err(_) => {
            key.zeroize();
            let msg = if let Ok(mut s) = vault_session().lock() {
                record_failed_attempt(&mut s)
            } else {
                "Incorrect master password.".to_string()
            };
            Err(msg)
        }
    }
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
        } else if c == ',' {
            fields.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    fields.push(cur.trim().to_string());
    fields
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn parse_csv_entries(text: &str) -> Vec<VaultEntry> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let Some(header_line) = lines.next() else {
        return Vec::new();
    };
    let headers: Vec<String> = parse_csv_line(header_line)
        .into_iter()
        .map(|h| h.trim_start_matches('\u{feff}').to_lowercase())
        .collect();

    let find_col = |names: &[&str]| -> Option<usize> {
        headers.iter().position(|h| names.iter().any(|n| h == n || h.contains(n)))
    };

    let url_idx = find_col(&["url", "uri", "website", "domain", "login_uri"]);
    let user_idx = find_col(&["username", "login_username", "user", "email"]);
    let pass_idx = find_col(&["password", "login_password", "pass"]);
    let name_idx = find_col(&["name", "title"]);

    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut out = Vec::new();
    for line in lines {
        let cols = parse_csv_line(line);
        let raw_url = url_idx
            .and_then(|i| cols.get(i))
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| name_idx.and_then(|i| cols.get(i)).map(|s| s.as_str()))
            .unwrap_or("");
        let user = user_idx
            .and_then(|i| cols.get(i))
            .cloned()
            .unwrap_or_default();
        let pass = pass_idx
            .and_then(|i| cols.get(i))
            .cloned()
            .unwrap_or_default();
        if pass.is_empty() {
            continue;
        }
        let domain = extract_domain(raw_url)
            .unwrap_or_else(|| raw_url.trim().to_lowercase());
        if domain.is_empty() {
            continue;
        }
        out.push(VaultEntry {
            domain,
            username: user,
            password: pass,
            updated_at: ts,
        });
    }
    out
}

fn parse_json_entries(text: &str) -> Vec<VaultEntry> {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let Ok(val) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();

    // Case 1: Array of {domain/url, username, password} (Kiro Vault JSON export)
    if let Some(arr) = val.as_array() {
        for item in arr {
            let raw_u = item.get("domain").or_else(|| item.get("url")).and_then(|v| v.as_str()).unwrap_or("");
            let user = item.get("username").or_else(|| item.get("user")).and_then(|v| v.as_str()).unwrap_or("");
            let pass = item.get("password").or_else(|| item.get("pass")).and_then(|v| v.as_str()).unwrap_or("");
            let domain = extract_domain(raw_u).unwrap_or_else(|| raw_u.trim().to_lowercase());
            if !domain.is_empty() && !pass.is_empty() {
                out.push(VaultEntry { domain, username: user.to_string(), password: pass.to_string(), updated_at: ts });
            }
        }
        return out;
    }

    // Case 2: Bitwarden JSON ({ "items": [...] })
    if let Some(items) = val.get("items").and_then(|v| v.as_array()) {
        for item in items {
            let Some(login) = item.get("login") else { continue };
            let user = login.get("username").and_then(|v| v.as_str()).unwrap_or("");
            let pass = login.get("password").and_then(|v| v.as_str()).unwrap_or("");
            if pass.is_empty() { continue; }
            let raw_u = login
                .get("uris")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
                .and_then(|u| u.get("uri"))
                .and_then(|v| v.as_str())
                .or_else(|| item.get("name").and_then(|v| v.as_str()))
                .unwrap_or("");
            let domain = extract_domain(raw_u).unwrap_or_else(|| raw_u.trim().to_lowercase());
            if !domain.is_empty() {
                out.push(VaultEntry { domain, username: user.to_string(), password: pass.to_string(), updated_at: ts });
            }
        }
        return out;
    }

    // Case 3: 1Password .1pux export.data ({ "accounts": [ { "vaults": [ { "items": [...] } ] } ] })
    if let Some(accounts) = val.get("accounts").and_then(|v| v.as_array()) {
        for acc in accounts {
            if let Some(vaults) = acc.get("vaults").and_then(|v| v.as_array()) {
                for v in vaults {
                    if let Some(items) = v.get("items").and_then(|i| i.as_array()) {
                        for item in items {
                            let overview = item.get("overview");
                            let raw_u = overview
                                .and_then(|o| o.get("url"))
                                .and_then(|u| u.as_str())
                                .or_else(|| overview.and_then(|o| o.get("title")).and_then(|t| t.as_str()))
                                .unwrap_or("");
                            let mut user = String::new();
                            let mut pass = String::new();
                            if let Some(fields) = item
                                .get("details")
                                .and_then(|d| d.get("loginFields"))
                                .and_then(|f| f.as_array())
                            {
                                for f in fields {
                                    let desig = f.get("designation").and_then(|x| x.as_str()).unwrap_or("");
                                    let val_s = f.get("value").and_then(|x| x.as_str()).unwrap_or("");
                                    if desig == "username" && user.is_empty() {
                                        user = val_s.to_string();
                                    } else if desig == "password" && pass.is_empty() {
                                        pass = val_s.to_string();
                                    }
                                }
                            }
                            let domain = extract_domain(raw_u).unwrap_or_else(|| raw_u.trim().to_lowercase());
                            if !domain.is_empty() && !pass.is_empty() {
                                out.push(VaultEntry { domain, username: user, password: pass, updated_at: ts });
                            }
                        }
                    }
                }
            }
        }
    }

    out
}

fn merge_and_save_entries(imported: Vec<VaultEntry>) -> Result<usize, String> {
    if imported.is_empty() {
        return Ok(0);
    }
    let count = imported.len();
    let (snapshot, key, salt) = {
        let mut s = vault_session().lock().map_err(|_| "Vault lock error.".to_string())?;
        let key = s.key.ok_or_else(|| "Kiro Vault is locked.".to_string())?;
        let salt = s.salt.clone().ok_or_else(|| "Kiro Vault salt missing.".to_string())?;
        let entries = s.entries.get_or_insert_with(Vec::new);
        for new_e in imported {
            if let Some(existing) = entries
                .iter_mut()
                .find(|e| e.domain == new_e.domain && e.username == new_e.username)
            {
                existing.password = new_e.password;
                existing.updated_at = new_e.updated_at;
            } else {
                entries.push(new_e);
            }
        }
        (entries.clone(), key, salt)
    };
    let enc = encrypt_entries(&snapshot, &key, &salt)?;
    write_encrypted_file(&enc)?;
    Ok(count)
}

pub fn import_vault_from_file(path: &str, master_password_opt: Option<&str>) -> Result<String, String> {
    // Require master password to unlock/verify before importing
    if let Some(mp) = master_password_opt.filter(|s| !s.is_empty()) {
        if !is_vault_configured() {
            let _ = setup_vault_master(mp)?;
        } else {
            verify_master_password_direct(mp)?;
        }
    } else {
        ensure_vault_unlocked("Unlock Kiro Vault to import passwords:", true)?;
    }

    let p = PathBuf::from(expand_tilde(path.trim()));
    if !p.exists() {
        return Err(format!("File not found: {}", p.display()));
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let entries = match ext.as_str() {
        "csv" => {
            let raw = std::fs::read_to_string(&p)
                .map_err(|e| format!("Could not read CSV file: {}", e))?;
            parse_csv_entries(&raw)
        }
        "json" => {
            let raw = std::fs::read_to_string(&p)
                .map_err(|e| format!("Could not read JSON file: {}", e))?;
            parse_json_entries(&raw)
        }
        "1pux" => {
            let out = Command::new("unzip")
                .args(["-p", &p.to_string_lossy(), "export.data"])
                .output()
                .map_err(|e| format!("Could not extract .1pux archive (requires unzip): {}", e))?;
            if !out.status.success() {
                return Err("Could not read export.data inside .1pux file. Try exporting as .csv from 1Password.".to_string());
            }
            let raw = String::from_utf8_lossy(&out.stdout);
            parse_json_entries(&raw)
        }
        "opvault" => {
            return Err("1Password .opvault uses 1Password's proprietary encryption. Open 1Password and export as .1pux or .csv, then import it here.".to_string());
        }
        "kdb" | "kdbx" => {
            let cli = find_keepassxc_cli().ok_or_else(|| {
                "Importing .kdb/.kdbx directly requires KeePassXC CLI. Install KeePassXC or export as .csv first.".to_string()
            })?;
            let Some(db_pass) = prompt_master_password(&format!("Enter database password for {}:", p.file_name().and_then(|n| n.to_str()).unwrap_or("KeePass"))) else {
                return Err("Database unlock cancelled.".to_string());
            };
            use std::io::Write;
            use std::process::Stdio;
            let mut child = Command::new(&cli)
                .args(["export", "-f", "csv", "--", &p.to_string_lossy()])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("Failed to run keepassxc-cli: {}", e))?;
            if let Some(mut stdin) = child.stdin.take() {
                let _ = writeln!(stdin, "{}", db_pass);
            }
            let out = child
                .wait_with_output()
                .map_err(|e| format!("KeePassXC export error: {}", e))?;
            if !out.status.success() {
                return Err("Could not decrypt KeePass database (check database password).".to_string());
            }
            let csv_txt = String::from_utf8_lossy(&out.stdout);
            parse_csv_entries(&csv_txt)
        }
        _ => {
            return Err(format!(
                "Unsupported file format '.{}'. Supported: .csv, .json, .1pux, .opvault, .kdb, .kdbx.",
                ext
            ));
        }
    };

    if entries.is_empty() {
        return Err("No valid logins found in that file.".to_string());
    }
    let count = merge_and_save_entries(entries)?;
    Ok(format!(
        "Imported & encrypted {} login{} into Kiro Vault.",
        count,
        if count == 1 { "" } else { "s" }
    ))
}

pub fn export_vault_to_file(path: &str, format: &str, master_password_opt: Option<&str>) -> Result<String, String> {
    // Always verify master password before exporting decrypted logins!
    let mp_owned = match master_password_opt.filter(|s| !s.is_empty()) {
        Some(s) => s.to_string(),
        None => {
            prompt_master_password("Enter your Kiro Vault Master Password to export:")
                .ok_or_else(|| "Export cancelled.".to_string())?
        }
    };
    verify_master_password_direct(&mp_owned)?;

    let entries = vault_session()
        .lock()
        .ok()
        .and_then(|s| s.entries.clone())
        .unwrap_or_default();

    let mut out_path = PathBuf::from(expand_tilde(path.trim()));
    if out_path.extension().is_none() {
        out_path.set_extension(if format == "json" { "json" } else { "csv" });
    }

    let content = if format == "json" {
        serde_json::to_string_pretty(&entries)
            .map_err(|e| format!("Failed to serialize JSON export: {}", e))?
    } else {
        let mut s = String::from("name,url,username,password\n");
        for e in &entries {
            let url = format!("https://{}", e.domain);
            s.push_str(&format!(
                "{},{},{},{}\n",
                csv_escape(&e.domain),
                csv_escape(&url),
                csv_escape(&e.username),
                csv_escape(&e.password)
            ));
        }
        s
    };

    std::fs::write(&out_path, content)
        .map_err(|e| format!("Failed to write export file: {}", e))?;
    set_private_perms(&out_path);
    Ok(format!(
        "Exported {} login{} to {} (keep this file safe — it is unencrypted).",
        entries.len(),
        if entries.len() == 1 { "" } else { "s" },
        out_path.display()
    ))
}


#[cfg(target_os = "windows")]
fn check_windows_biometrics() -> (bool, String) {
    let script = "[Windows.Security.Credentials.UI.UserConsentVerifier,Windows.Security.Credentials.UI,ContentType=WindowsRuntime]|Out-Null;                   [Windows.Security.Credentials.UI.UserConsentVerifier]::CheckAvailabilityAsync().GetAwaiter().GetResult()";
    let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
    else {
        return (false, "Windows Hello unavailable".to_string());
    };
    let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if txt.contains("Available") {
        (true, "Windows Hello Ready".to_string())
    } else if txt.contains("DeviceNotPresent") {
        (false, "Windows Hello: No sensor".to_string())
    } else {
        (false, "Windows Hello not set up".to_string())
    }
}
