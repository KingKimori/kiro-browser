use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
pub struct PasswordManagerStatus {
    pub keepassxc_installed: bool,
    pub keepassxc_path: String,
    pub keychain_available: bool,
    pub keychain_label: String,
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

pub fn detect_password_managers() -> PasswordManagerStatus {
    let kp = find_keepassxc_cli();
    #[cfg(target_os = "macos")]
    let (kc_ok, kc_lbl) = (true, "macOS Keychain".to_string());
    #[cfg(target_os = "linux")]
    let (kc_ok, kc_lbl) = (
        Command::new("secret-tool").arg("--help").output().is_ok(),
        "Linux Secret Service (libsecret / KeePassXC)".to_string(),
    );
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let (kc_ok, kc_lbl) = (false, "Not available on Windows (use KeePassXC)".to_string());

    PasswordManagerStatus {
        keepassxc_installed: kp.is_some(),
        keepassxc_path: kp.unwrap_or_default(),
        keychain_available: kc_ok,
        keychain_label: kc_lbl,
    }
}

#[cfg(target_os = "macos")]
fn prompt_master_password(prompt: &str) -> Option<String> {
    let escaped = prompt.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "text returned of (display dialog \"{}\" default answer \"\" with hidden answer with title \"Kiro — KeePassXC\")",
        escaped
    );
    let out = Command::new("osascript").args(["-e", &script]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string())
}

#[cfg(target_os = "linux")]
fn prompt_master_password(prompt: &str) -> Option<String> {
    if let Ok(out) = Command::new("zenity")
        .args(["--password", "--title=Kiro — KeePassXC", &format!("--text={}", prompt)])
        .output()
    {
        if out.status.success() {
            return Some(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string());
        }
    }
    None
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn prompt_master_password(_prompt: &str) -> Option<String> {
    None
}

fn expand_tilde(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest).to_string_lossy().to_string();
        }
    }
    path.to_string()
}

pub fn find_keepassxc_password(
    db_path: &str,
    domain: &str,
) -> Result<Option<(String, String)>, String> {
    let cli = find_keepassxc_cli().ok_or_else(|| {
        "KeePassXC CLI not found. Install KeePassXC on this computer first.".to_string()
    })?;
    let db = expand_tilde(db_path.trim());
    if db.is_empty() {
        return Err(
            "Set your KeePassXC (.kdbx) database path in Settings → Advanced → Passwords.".to_string(),
        );
    }
    if !PathBuf::from(&db).exists() {
        return Err(format!("KeePassXC database not found: {}", db));
    }

    let Some(master) = prompt_master_password(&format!("Unlock database to autofill {}", domain))
    else {
        return Err("KeePassXC unlock cancelled.".to_string());
    };

    use std::io::Write;
    use std::process::Stdio;

    let mut search_domains = vec![domain.to_string()];
    if let Some(root) = root_domain(domain) {
        if root != domain {
            search_domains.push(root);
        }
    }

    for candidate in &search_domains {
        let mut child = Command::new(&cli)
            .args(["show", "-s", "-a", "UserName", "-a", "Password", "--", &db, candidate])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to run keepassxc-cli: {}", e))?;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = writeln!(stdin, "{}", master);
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("KeePassXC error: {}", e))?;
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let mut lines = text.lines();
            let user = lines.next().unwrap_or("").to_string();
            let pass = lines.next().unwrap_or("").to_string();
            if !pass.is_empty() {
                return Ok(Some((user, pass)));
            }
        }
        let stderr = String::from_utf8_lossy(&out.stderr);
        if stderr.to_lowercase().contains("invalid credentials")
            || stderr.to_lowercase().contains("hmac")
        {
            return Err("Incorrect KeePassXC master password.".to_string());
        }
    }

    // Fallback: search by keyword and show first matching entry
    for candidate in &search_domains {
        let mut child = Command::new(&cli)
            .args(["search", "-q", "--", &db, candidate])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to search KeePassXC: {}", e))?;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = writeln!(stdin, "{}", master);
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("KeePassXC search error: {}", e))?;
        if out.status.success() {
            if let Some(entry_path) = String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim())
                .find(|l| !l.is_empty())
            {
                let mut show = Command::new(&cli)
                    .args(["show", "-s", "-a", "UserName", "-a", "Password", "--", &db, entry_path])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("Failed to read KeePassXC entry: {}", e))?;
                if let Some(mut stdin) = show.stdin.take() {
                    let _ = writeln!(stdin, "{}", master);
                }
                let s_out = show
                    .wait_with_output()
                    .map_err(|e| format!("KeePassXC read error: {}", e))?;
                if s_out.status.success() {
                    let txt = String::from_utf8_lossy(&s_out.stdout);
                    let mut lines = txt.lines();
                    let user = lines.next().unwrap_or("").to_string();
                    let pass = lines.next().unwrap_or("").to_string();
                    if !pass.is_empty() {
                        return Ok(Some((user, pass)));
                    }
                }
            }
        }
    }

    Ok(None)
}

pub fn save_keepassxc_password(
    db_path: &str,
    domain: &str,
    username: &str,
    password: &str,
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
    let Some(master) = prompt_master_password(&format!("Unlock KeePassXC to save {}", domain))
    else {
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
) -> Result<Option<(String, String)>, String> {
    let tmpl = cmd_template.trim();
    if tmpl.is_empty() {
        return Err(
            "Set a custom password manager command in Settings → Advanced → Passwords.".to_string(),
        );
    }
    let rendered = tmpl
        .replace("{domain}", domain)
        .replace("{url}", url);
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
    let lines: Vec<&str> = txt.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    if lines.len() >= 2 {
        Ok(Some((lines[1].to_string(), lines[0].to_string())))
    } else if let Some((u, p)) = lines[0].split_once(':') {
        Ok(Some((u.to_string(), p.to_string())))
    } else {
        Ok(Some((String::new(), lines[0].to_string())))
    }
}

#[cfg(target_os = "macos")]
fn find_keychain_exact(domain: &str) -> Option<(String, String)> {
    let out = Command::new("security")
        .args(["find-internet-password", "-s", domain, "-g"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut username = String::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("\"acct\"<blob>=") {
            username = trimmed
                .trim_start_matches("\"acct\"<blob>=")
                .trim_matches('"')
                .to_string();
        }
    }
    let mut password = String::new();
    for line in stderr.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("password: ") {
            password = rest.trim_matches('"').to_string();
        }
    }
    if password.is_empty() {
        None
    } else {
        Some((username, password))
    }
}

#[cfg(target_os = "macos")]
pub fn find_keychain_password(domain: &str) -> Result<Option<(String, String)>, String> {
    if let Some(found) = find_keychain_exact(domain) {
        return Ok(Some(found));
    }
    if let Some(root) = root_domain(domain) {
        if let Some(found) = find_keychain_exact(&root) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

#[cfg(target_os = "linux")]
pub fn find_keychain_password(domain: &str) -> Result<Option<(String, String)>, String> {
    for candidate in std::iter::once(domain.to_string()).chain(root_domain(domain)) {
        let out = Command::new("secret-tool")
            .args(["lookup", "service", "kiro", "domain", &candidate])
            .output()
            .map_err(|_| "Install libsecret-tools (secret-tool) or enable KeePassXC Secret Service.".to_string())?;
        if out.status.success() {
            let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if let Some((u, p)) = raw.split_once('\n') {
                return Ok(Some((u.to_string(), p.to_string())));
            } else if !raw.is_empty() {
                return Ok(Some((String::new(), raw)));
            }
        }
    }
    Ok(None)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn find_keychain_password(_domain: &str) -> Result<Option<(String, String)>, String> {
    Err("OS Keychain is available on macOS and Linux. Switch to KeePassXC in Settings.".to_string())
}

#[cfg(target_os = "macos")]
pub fn save_keychain_password(domain: &str, username: &str, password: &str) -> Result<String, String> {
    let clean = extract_domain(domain).unwrap_or_else(|| domain.trim().to_lowercase());
    let status = Command::new("security")
        .args([
            "add-internet-password",
            "-U",
            "-s",
            &clean,
            "-a",
            username,
            "-w",
            password,
        ])
        .status()
        .map_err(|e| format!("Keychain error: {}", e))?;
    if status.success() {
        Ok(format!("Saved login for {} to macOS Keychain.", clean))
    } else {
        Err("Failed to save login to macOS Keychain.".to_string())
    }
}

#[cfg(target_os = "linux")]
pub fn save_keychain_password(domain: &str, username: &str, password: &str) -> Result<String, String> {
    use std::io::Write;
    use std::process::Stdio;
    let clean = extract_domain(domain).unwrap_or_else(|| domain.trim().to_lowercase());
    let mut child = Command::new("secret-tool")
        .args([
            "store",
            "--label",
            &format!("Kiro ({})", clean),
            "service",
            "kiro",
            "domain",
            &clean,
        ])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|_| "Install libsecret-tools (secret-tool) or KeePassXC Secret Service.".to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{}\n{}", username, password);
    }
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    if ok {
        Ok(format!("Saved login for {} to Linux Secret Service.", clean))
    } else {
        Err("Failed to save login to Linux Secret Service.".to_string())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn save_keychain_password(_domain: &str, _username: &str, _password: &str) -> Result<String, String> {
    Err("Keychain autofill is available on macOS and Linux (libsecret).".to_string())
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
