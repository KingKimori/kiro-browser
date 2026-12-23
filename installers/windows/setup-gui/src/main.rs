#![windows_subsystem = "windows"]

use eframe::egui::{
    self, Color32, Margin, RichText, Rounding, Stroke, TextureHandle, Vec2,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

// Embedded assets copied into ./assets/ by CI before building kiro-setup
const ICON_PNG: &[u8] = include_bytes!("../assets/kiro-icon.png");
const KIRO_ICO: &[u8] = include_bytes!("../assets/kiro.ico");
const KIRO_X64_EXE: &[u8] = include_bytes!("../assets/kiro-x64.exe");
const KIRO_ARM64_EXE: &[u8] = include_bytes!("../assets/kiro-arm64.exe");

const APP_VERSION: &str = "1.2";
const WEBVIEW2_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

// Kiro Gold palette (matching installers/Installer-Preview.html)
const BG_SURFACE: Color32 = Color32::from_rgb(23, 26, 35); // #171a23
const BG_SIDEBAR: Color32 = Color32::from_rgb(16, 18, 25); // #101219
const BG_FOOTER: Color32 = Color32::from_rgb(19, 22, 31); // #13161f
const BG_CARD: Color32 = Color32::from_rgb(13, 15, 22); // #0d0f16
const BG_INPUT: Color32 = Color32::from_rgb(16, 18, 26); // #10121a
const GOLD: Color32 = Color32::from_rgb(212, 175, 55); // #D4AF37
const GOLD_LIGHT: Color32 = Color32::from_rgb(242, 204, 102); // #F2CC66
const TEXT_MAIN: Color32 = Color32::from_rgb(244, 245, 248); // #f4f5f8
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 164, 181); // #9da4b5
const TEXT_BODY: Color32 = Color32::from_rgb(213, 217, 226); // #d5d9e2
const OK_GREEN: Color32 = Color32::from_rgb(52, 211, 153); // #34d399
const ERR_RED: Color32 = Color32::from_rgb(248, 113, 113); // #f87171

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Welcome,
    Location,
    Installing,
    Done,
}

#[derive(Clone)]
enum LogKind {
    Normal,
    Gold,
    Ok,
    Err,
}

enum InstallMsg {
    Progress(f32, String),
    Log(LogKind, String),
    Finished(Result<PathBuf, String>),
}

fn detect_windows_arm64() -> bool {
    let arch = std::env::var("PROCESSOR_ARCHITECTURE")
        .unwrap_or_default()
        .to_ascii_uppercase();
    let wow = std::env::var("PROCESSOR_ARCHITEW6432")
        .unwrap_or_default()
        .to_ascii_uppercase();
    arch.contains("ARM64") || wow.contains("ARM64")
}

fn is_webview2_installed() -> bool {
    #[cfg(target_os = "windows")]
    {
        let keys = [
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
            r"HKLM\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
            r"HKCU\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ];
        for key in keys {
            if let Ok(out) = Command::new("reg")
                .args(["query", key, "/v", "pv"])
                .output()
            {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout);
                    if s.contains("REG_SZ") && !s.contains("0.0.0.0") {
                        return true;
                    }
                }
            }
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

fn default_install_dir() -> String {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.is_empty() {
            return format!(r"{}\Programs\Kiro Web Browser", local);
        }
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        if !pf.is_empty() {
            return format!(r"{}\Kiro Web Browser", pf);
        }
    }
    r"C:\Program Files\Kiro Web Browser".to_string()
}

fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let img = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("kiro_logo", color_img, egui::TextureOptions::LINEAR))
}

struct KiroSetupApp {
    step: Step,
    logo: Option<TextureHandle>,
    is_arm64: bool,
    wv2_present: bool,
    install_dir: String,
    create_desktop_shortcut: bool,
    create_start_menu: bool,
    launch_after: bool,
    progress: f32,
    status_text: String,
    logs: Vec<(LogKind, String)>,
    rx: Option<Receiver<InstallMsg>>,
    install_result: Option<Result<PathBuf, String>>,
}

impl KiroSetupApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = BG_SURFACE;
        visuals.panel_fill = BG_SURFACE;
        visuals.extreme_bg_color = BG_CARD;
        visuals.override_text_color = Some(TEXT_MAIN);
        visuals.widgets.inactive.bg_fill = BG_INPUT;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_MAIN);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 42, 56);
        visuals.selection.bg_fill = Color32::from_rgba_premultiplied(212, 175, 55, 65);
        visuals.selection.stroke = Stroke::new(1.0, GOLD_LIGHT);
        cc.egui_ctx.set_visuals(visuals);

        let logo = load_logo_texture(&cc.egui_ctx);
        let is_arm64 = detect_windows_arm64();
        let wv2_present = is_webview2_installed();

        Self {
            step: Step::Welcome,
            logo,
            is_arm64,
            wv2_present,
            install_dir: default_install_dir(),
            create_desktop_shortcut: true,
            create_start_menu: true,
            launch_after: true,
            progress: 0.0,
            status_text: "Preparing installer…".to_string(),
            logs: Vec::new(),
            rx: None,
            install_result: None,
        }
    }

    fn start_install(&mut self, ctx: egui::Context) {
        self.step = Step::Installing;
        self.progress = 0.05;
        self.status_text = "Starting installation…".to_string();
        self.logs.clear();
        self.install_result = None;

        let (tx, rx) = channel();
        self.rx = Some(rx);

        let dest = PathBuf::from(self.install_dir.trim());
        let is_arm64 = self.is_arm64;
        let wv2_present = self.wv2_present;
        let desktop = self.create_desktop_shortcut;
        let start_menu = self.create_start_menu;

        thread::spawn(move || {
            run_install(tx, ctx, dest, is_arm64, wv2_present, desktop, start_menu);
        });
    }

    fn poll_install(&mut self) {
        let mut finished = None;
        if let Some(rx) = &self.rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    InstallMsg::Progress(p, s) => {
                        self.progress = p;
                        self.status_text = s;
                    }
                    InstallMsg::Log(kind, line) => {
                        self.logs.push((kind, line));
                    }
                    InstallMsg::Finished(res) => {
                        finished = Some(res);
                    }
                }
            }
        }
        if let Some(res) = finished {
            self.install_result = Some(res);
            self.rx = None;
            self.step = Step::Done;
        }
    }
}

fn create_shortcut_ps(lnk_path: &Path, target: &Path, icon: &Path) -> Result<(), String> {
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $sc = $ws.CreateShortcut('{}'); \
         $sc.TargetPath = '{}'; \
         $sc.WorkingDirectory = '{}'; \
         $sc.IconLocation = '{}'; \
         $sc.Save()",
        lnk_path.display().to_string().replace('\'', "''"),
        target.display().to_string().replace('\'', "''"),
        target
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .display()
            .to_string()
            .replace('\'', "''"),
        icon.display().to_string().replace('\'', "''"),
    );
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .output()
        .map_err(|e| format!("PowerShell error: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

fn run_install(
    tx: Sender<InstallMsg>,
    ctx: egui::Context,
    dest_dir: PathBuf,
    is_arm64: bool,
    wv2_present: bool,
    create_desktop: bool,
    create_start_menu: bool,
) {
    let send = |m: InstallMsg| {
        let _ = tx.send(m);
        ctx.request_repaint();
    };

    let arch_label = if is_arm64 { "ARM64" } else { "x86_64" };
    send(InstallMsg::Progress(0.15, "Detecting system architecture…".into()));
    send(InstallMsg::Log(
        LogKind::Gold,
        format!("[detect] Architecture: {arch_label} -> embedding matching kiro.exe"),
    ));

    // Step 1: WebView2 check/install
    if wv2_present {
        send(InstallMsg::Progress(0.42, "Verifying WebView2 Runtime…".into()));
        send(InstallMsg::Log(
            LogKind::Ok,
            "[ok] Microsoft Edge WebView2 Runtime already installed".into(),
        ));
    } else {
        send(InstallMsg::Progress(
            0.30,
            "Downloading Microsoft Edge WebView2 Runtime…".into(),
        ));
        send(InstallMsg::Log(
            LogKind::Normal,
            "[runtime] WebView2 missing — fetching official Microsoft bootstrapper…".into(),
        ));
        let tmp_exe = std::env::temp_dir().join("MicrosoftEdgeWebview2Setup.exe");
        let ps = format!(
            "$ProgressPreference='SilentlyContinue'; \
             [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -Uri '{WEBVIEW2_URL}' -OutFile '{}' -UseBasicParsing",
            tmp_exe.display().to_string().replace('\'', "''")
        );
        let dl = Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps])
            .output();
        match dl {
            Ok(out) if out.status.success() && tmp_exe.is_file() => {
                send(InstallMsg::Progress(
                    0.52,
                    "Installing WebView2 Runtime silently…".into(),
                ));
                match Command::new(&tmp_exe).args(["/silent", "/install"]).status() {
                    Ok(st) if st.success() => {
                        send(InstallMsg::Log(
                            LogKind::Ok,
                            "[ok] Microsoft Edge WebView2 Runtime installed".into(),
                        ));
                    }
                    Ok(st) => {
                        send(InstallMsg::Log(
                            LogKind::Err,
                            format!("[warn] WebView2 installer exited with status: {st}"),
                        ));
                    }
                    Err(e) => {
                        send(InstallMsg::Log(
                            LogKind::Err,
                            format!("[warn] Could not run WebView2 installer: {e}"),
                        ));
                    }
                }
            }
            _ => {
                send(InstallMsg::Log(
                    LogKind::Err,
                    "[error] Could not download WebView2 Runtime. Check your internet connection."
                        .into(),
                ));
                send(InstallMsg::Finished(Err(
                    "Microsoft Edge WebView2 Runtime could not be downloaded.\nPlease check your internet connection and try again.".into(),
                )));
                return;
            }
        }
    }

    // Step 2: Create destination folder and extract binary + icon
    send(InstallMsg::Progress(0.72, "Extracting Kiro binary & icon…".into()));
    if let Err(e) = std::fs::create_dir_all(&dest_dir) {
        send(InstallMsg::Log(
            LogKind::Err,
            format!("[error] Failed to create folder: {e}"),
        ));
        send(InstallMsg::Finished(Err(format!(
            "Could not create install folder:\n{}\n\n{e}",
            dest_dir.display()
        ))));
        return;
    }

    let exe_path = dest_dir.join("kiro.exe");
    let ico_path = dest_dir.join("kiro.ico");
    let bin_bytes = if is_arm64 { KIRO_ARM64_EXE } else { KIRO_X64_EXE };

    if let Err(e) = std::fs::write(&exe_path, bin_bytes) {
        send(InstallMsg::Log(
            LogKind::Err,
            format!("[error] Failed to write kiro.exe: {e}"),
        ));
        send(InstallMsg::Finished(Err(format!(
            "Could not write kiro.exe to:\n{}\n\nClose Kiro if it is running, or pick another folder.\n{e}",
            exe_path.display()
        ))));
        return;
    }
    let _ = std::fs::write(&ico_path, KIRO_ICO);
    send(InstallMsg::Log(
        LogKind::Normal,
        format!("[copy] {arch_label} kiro.exe -> {}", exe_path.display()),
    ));

    // Step 3: Shortcuts
    send(InstallMsg::Progress(0.90, "Creating shortcuts…".into()));
    if create_desktop {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let lnk = PathBuf::from(profile).join("Desktop").join("Kiro Web Browser.lnk");
            match create_shortcut_ps(&lnk, &exe_path, &ico_path) {
                Ok(_) => send(InstallMsg::Log(
                    LogKind::Normal,
                    "[shortcut] Created Desktop shortcut".into(),
                )),
                Err(e) => send(InstallMsg::Log(
                    LogKind::Err,
                    format!("[warn] Desktop shortcut skipped: {e}"),
                )),
            }
        }
    }
    if create_start_menu {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let sm_dir = PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs");
            let _ = std::fs::create_dir_all(&sm_dir);
            let lnk = sm_dir.join("Kiro Web Browser.lnk");
            match create_shortcut_ps(&lnk, &exe_path, &ico_path) {
                Ok(_) => send(InstallMsg::Log(
                    LogKind::Normal,
                    "[shortcut] Created Start Menu shortcut".into(),
                )),
                Err(e) => send(InstallMsg::Log(
                    LogKind::Err,
                    format!("[warn] Start Menu shortcut skipped: {e}"),
                )),
            }
        }
    }

    send(InstallMsg::Progress(1.0, "Installation complete!".into()));
    send(InstallMsg::Log(
        LogKind::Ok,
        "[done] User data in %USERPROFILE%\\.kiro preserved.".into(),
    ));
    send(InstallMsg::Finished(Ok(exe_path)));
}

fn feat_card(ui: &mut egui::Ui, title: &str, desc: &str) {
    egui::Frame::none()
        .fill(Color32::from_rgba_premultiplied(255, 255, 255, 11))
        .stroke(Stroke::new(1.0, Color32::from_rgba_premultiplied(212, 175, 55, 60)))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_min_width(188.0);
            ui.label(RichText::new(title).size(12.0).strong().color(GOLD_LIGHT));
            ui.label(RichText::new(desc).size(11.0).color(TEXT_BODY));
        });
}

fn gold_button(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(text)
            .size(12.5)
            .strong()
            .color(Color32::from_rgb(17, 19, 24)),
    )
    .fill(if enabled {
        GOLD
    } else {
        Color32::from_rgba_premultiplied(212, 175, 55, 100)
    })
    .stroke(Stroke::new(1.0, GOLD_LIGHT))
    .rounding(Rounding::same(7.0))
    .min_size(Vec2::new(92.0, 30.0));
    ui.add_enabled(enabled, btn)
}

fn sec_button(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
    let btn = egui::Button::new(RichText::new(text).size(12.5).strong().color(TEXT_MAIN))
        .fill(Color32::from_rgba_premultiplied(255, 255, 255, 20))
        .stroke(Stroke::new(1.0, Color32::from_rgba_premultiplied(255, 255, 255, 52)))
        .rounding(Rounding::same(7.0))
        .min_size(Vec2::new(84.0, 30.0));
    ui.add_enabled(enabled, btn)
}

impl eframe::App for KiroSetupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_install();

        // Bottom footer bar
        egui::TopBottomPanel::bottom("footer")
            .frame(
                egui::Frame::none()
                    .fill(BG_FOOTER)
                    .stroke(Stroke::new(1.0, Color32::from_rgba_premultiplied(212, 175, 55, 48)))
                    .inner_margin(Margin::symmetric(18.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match self.step {
                        Step::Welcome => {
                            if gold_button(ui, "Next →", true).clicked() {
                                self.step = Step::Location;
                            }
                            if sec_button(ui, "← Back", false).clicked() {}
                        }
                        Step::Location => {
                            if gold_button(ui, "Install →", !self.install_dir.trim().is_empty())
                                .clicked()
                            {
                                self.start_install(ctx.clone());
                            }
                            if sec_button(ui, "← Back", true).clicked() {
                                self.step = Step::Welcome;
                            }
                        }
                        Step::Installing => {
                            let _ = gold_button(ui, "Installing…", false);
                            let _ = sec_button(ui, "← Back", false);
                        }
                        Step::Done => {
                            if gold_button(ui, "Finish", true).clicked() {
                                if self.launch_after {
                                    if let Some(Ok(exe)) = &self.install_result {
                                        let _ = Command::new(exe).spawn();
                                    }
                                }
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        }
                    }
                });
            });

        // Left Kiro Gold sidebar (matching Installer-Preview.html)
        egui::SidePanel::left("sidebar")
            .exact_width(176.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0, Color32::from_rgba_premultiplied(212, 175, 55, 86)))
                    .inner_margin(Margin::symmetric(14.0, 24.0)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    if let Some(tex) = &self.logo {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::new(74.0, 74.0)));
                    }
                    ui.add_space(12.0);
                    ui.label(RichText::new("Kiro Browser").size(16.0).strong().color(GOLD_LIGHT));
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    for item in [
                        "Pure Rust Engine",
                        "Ad & Tracker Shield",
                        "Split Screen & Notes",
                        "Smart Efficiency",
                    ] {
                        ui.label(RichText::new(item).size(11.5).color(TEXT_MUTED));
                        ui.add_space(3.0);
                    }
                    ui.add_space(18.0);
                    egui::Frame::none()
                        .fill(Color32::from_rgba_premultiplied(212, 175, 55, 36))
                        .stroke(Stroke::new(1.0, GOLD))
                        .rounding(Rounding::same(12.0))
                        .inner_margin(Margin::symmetric(12.0, 4.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("v{APP_VERSION} · Universal"))
                                    .size(10.5)
                                    .strong()
                                    .color(GOLD_LIGHT),
                            );
                        });
                });
            });

        // Main panel
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG_SURFACE)
                    .inner_margin(Margin::symmetric(24.0, 22.0)),
            )
            .show(ctx, |ui| {
                let arch_label = if self.is_arm64 { "ARM64" } else { "x86_64" };
                let wv2_label = if self.wv2_present {
                    "Detected ✓"
                } else {
                    "Auto-downloads"
                };

                match self.step {
                    Step::Welcome => {
                        ui.label(
                            RichText::new("Welcome to Kiro Setup")
                                .size(19.0)
                                .strong()
                                .color(GOLD_LIGHT),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "Install Kiro Web Browser v{APP_VERSION} ({arch_label}) with automatic runtime detection."
                            ))
                            .size(12.5)
                            .color(TEXT_BODY),
                        );
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            feat_card(
                                ui,
                                "Pure Rust Speed",
                                "Native WebView2 engine — zero Chromium bloat.",
                            );
                            ui.add_space(8.0);
                            feat_card(
                                ui,
                                "Ad & Tracker Shield",
                                "Built in, zero extensions required.",
                            );
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            feat_card(
                                ui,
                                "Split Screen & Previews",
                                "Side-by-side browsing with hover previews.",
                            );
                            ui.add_space(8.0);
                            feat_card(
                                ui,
                                "Smart Efficiency",
                                "Adapts power & RAM to your hardware.",
                            );
                        });
                        ui.add_space(14.0);
                        egui::Frame::none()
                            .fill(BG_CARD)
                            .stroke(Stroke::new(
                                1.0,
                                Color32::from_rgba_premultiplied(212, 175, 55, 52),
                            ))
                            .rounding(Rounding::same(9.0))
                            .inner_margin(Margin::symmetric(13.0, 10.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new(format!(
                                        "• CPU Detected: {arch_label}  ·  WebView2: {wv2_label}"
                                    ))
                                    .size(12.0)
                                    .color(TEXT_MAIN),
                                );
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(
                                        "• Bookmarks, history & profiles in %USERPROFILE%\\.kiro stay untouched",
                                    )
                                    .size(11.5)
                                    .color(TEXT_MUTED),
                                );
                            });
                    }
                    Step::Location => {
                        ui.label(
                            RichText::new("Select Destination Location")
                                .size(19.0)
                                .strong()
                                .color(GOLD_LIGHT),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Install to the default folder or click Browse… to pick any drive or custom folder:",
                            )
                            .size(12.5)
                            .color(TEXT_BODY),
                        );
                        ui.add_space(14.0);
                        egui::Frame::none()
                            .fill(BG_CARD)
                            .stroke(Stroke::new(
                                1.0,
                                Color32::from_rgba_premultiplied(212, 175, 55, 55),
                            ))
                            .rounding(Rounding::same(9.0))
                            .inner_margin(Margin::symmetric(14.0, 12.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("Destination folder:")
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.install_dir)
                                            .desired_width(290.0),
                                    );
                                    let browse = egui::Button::new(
                                        RichText::new("Browse…")
                                            .size(12.0)
                                            .strong()
                                            .color(GOLD_LIGHT),
                                    )
                                    .fill(Color32::from_rgba_premultiplied(212, 175, 55, 36))
                                    .stroke(Stroke::new(1.0, GOLD))
                                    .rounding(Rounding::same(6.0))
                                    .min_size(Vec2::new(78.0, 26.0));
                                    if ui.add(browse).clicked() {
                                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                            self.install_dir = folder.display().to_string();
                                        }
                                    }
                                });
                            });
                        ui.add_space(14.0);
                        ui.checkbox(&mut self.create_desktop_shortcut, "Create a desktop shortcut");
                        ui.add_space(4.0);
                        ui.checkbox(&mut self.create_start_menu, "Create a Start Menu shortcut");
                    }
                    Step::Installing => {
                        ui.label(
                            RichText::new("Installing Kiro Web Browser…")
                                .size(19.0)
                                .strong()
                                .color(GOLD_LIGHT),
                        );
                        ui.add_space(4.0);
                        ui.label(RichText::new(&self.status_text).size(12.0).color(TEXT_MUTED));
                        ui.add_space(10.0);
                        let pb = egui::ProgressBar::new(self.progress)
                            .fill(GOLD)
                            .rounding(Rounding::same(6.0))
                            .animate(true);
                        ui.add(pb);
                        ui.add_space(12.0);
                        egui::Frame::none()
                            .fill(Color32::from_rgb(13, 15, 21))
                            .stroke(Stroke::new(
                                1.0,
                                Color32::from_rgba_premultiplied(255, 255, 255, 30),
                            ))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(12.0, 10.0))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(175.0)
                                    .stick_to_bottom(true)
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        for (kind, line) in &self.logs {
                                            let c = match kind {
                                                LogKind::Normal => Color32::from_rgb(203, 213, 225),
                                                LogKind::Gold => GOLD_LIGHT,
                                                LogKind::Ok => OK_GREEN,
                                                LogKind::Err => ERR_RED,
                                            };
                                            ui.label(
                                                RichText::new(line).monospace().size(11.0).color(c),
                                            );
                                        }
                                    });
                            });
                    }
                    Step::Done => match &self.install_result {
                        Some(Ok(exe)) => {
                            ui.label(
                                RichText::new("Setup Complete")
                                    .size(19.0)
                                    .strong()
                                    .color(OK_GREEN),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!(
                                    "Kiro Web Browser v{APP_VERSION} ({arch_label}) is ready to use."
                                ))
                                .size(12.5)
                                .color(TEXT_BODY),
                            );
                            ui.add_space(14.0);
                            egui::Frame::none()
                                .fill(BG_CARD)
                                .stroke(Stroke::new(
                                    1.0,
                                    Color32::from_rgba_premultiplied(52, 211, 153, 85),
                                ))
                                .rounding(Rounding::same(9.0))
                                .inner_margin(Margin::symmetric(14.0, 12.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        RichText::new("Installed to:")
                                            .size(11.5)
                                            .color(TEXT_MUTED),
                                    );
                                    ui.label(
                                        RichText::new(exe.display().to_string())
                                            .monospace()
                                            .size(11.5)
                                            .color(GOLD_LIGHT),
                                    );
                                });
                            ui.add_space(14.0);
                            ui.checkbox(
                                &mut self.launch_after,
                                format!("Launch Kiro Web Browser v{APP_VERSION}"),
                            );
                        }
                        Some(Err(err)) => {
                            ui.label(
                                RichText::new("Installation Failed")
                                    .size(19.0)
                                    .strong()
                                    .color(ERR_RED),
                            );
                            ui.add_space(8.0);
                            egui::Frame::none()
                                .fill(BG_CARD)
                                .stroke(Stroke::new(
                                    1.0,
                                    Color32::from_rgba_premultiplied(248, 113, 113, 95),
                                ))
                                .rounding(Rounding::same(9.0))
                                .inner_margin(Margin::symmetric(14.0, 12.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(RichText::new(err).size(12.0).color(TEXT_BODY));
                                });
                            self.launch_after = false;
                        }
                        None => {}
                    },
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([620.0, 420.0])
            .with_resizable(false)
            .with_title(format!(
                "Setup — Kiro Web Browser v{APP_VERSION} (Universal x64 + ARM64)"
            )),
        ..Default::default()
    };
    eframe::run_native(
        "Kiro Setup",
        options,
        Box::new(|cc| Ok(Box::new(KiroSetupApp::new(cc)))),
    )
}
