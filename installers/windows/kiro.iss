; Kiro Web Browser v1.2 — Universal Windows Setup Wizard (Inno Setup 6)
; Online installer: small download, checks for Microsoft Edge WebView2 Runtime
; and automatically downloads & installs it if missing.
;
; Build:
;   iscc installers\windows\kiro.iss

#define MyAppName "Kiro Web Browser"
#define MyAppVersion "1.2"
#define MyAppPublisher "KingKimori"
#ifndef MyAppURL
  #define MyAppURL ""
#endif
#ifndef WebView2Url
  #define WebView2Url "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
#endif
#ifndef MyOutputName
  #define MyOutputName "Kiro-v1.2-Windows"
#endif
#define MyAppExeName "kiro.exe"

[Setup]
AppId={{8C52E14A-2A9F-4C62-A4F1-7B2B9E6D1200}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} v{#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
DisableDirPage=no
OutputDir=..\..\dist
OutputBaseFilename={#MyOutputName}
SetupIconFile=kiro.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible arm64
ArchitecturesInstallIn64BitMode=x64compatible arm64
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=yes
RestartApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\source\target\x86_64-pc-windows-msvc\release\kiro.exe"; DestDir: "{app}"; DestName: "kiro.exe"; Check: not IsArm64; Flags: ignoreversion
Source: "..\..\source\target\aarch64-pc-windows-msvc\release\kiro.exe"; DestDir: "{app}"; DestName: "kiro.exe"; Check: IsArm64; Flags: ignoreversion
Source: "kiro.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kiro.ico"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kiro.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
var
  WebView2Page: TOutputProgressWizardPage;

function IsArm64(): Boolean;
begin
  Result := ProcessorArchitecture = paARM64;
end;

function IsWebView2Installed(): Boolean;
var
  Version: String;
begin
  Result :=
    RegQueryStringValue(HKLM64, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0')
    or RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0')
    or RegQueryStringValue(HKCU, 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

procedure InitializeWizard();
begin
  WizardForm.WelcomeLabel1.Caption := 'Welcome to Kiro Setup';
  WizardForm.WelcomeLabel2.Caption :=
    'This will install Kiro Web Browser v{#MyAppVersion} on your computer.' + #13#10 + #13#10 +
    'Highlights:' + #13#10 +
    '  • Pure Rust Speed — native WebView2 engine, zero Chromium bloat' + #13#10 +
    '  • Ad & Tracker Shield — built in, no extensions required' + #13#10 +
    '  • Split Screen & Live Tab Previews' + #13#10 +
    '  • Smart Hardware Efficiency (adapts to your CPU & RAM)' + #13#10 + #13#10 +
    'Setup automatically checks for Microsoft Edge WebView2 Runtime and downloads it if needed.' + #13#10 +
    'Your bookmarks, history, and profiles in %USERPROFILE%\.kiro are always preserved during updates.';
  WebView2Page := CreateOutputProgressPage('Checking Runtime Requirements', 'Verifying Microsoft Edge WebView2 Runtime…');
end;

procedure DownloadAndInstallWebView2();
var
  BootstrapperPath: String;
  ResultCode: Integer;
  PsCmd: String;
  Wv2Url: String;
begin
  Wv2Url := '{#WebView2Url}';
  if Wv2Url = '' then
    Wv2Url := GetEnv('KIRO_WEBVIEW2_URL');
  if Wv2Url = '' then
  begin
    MsgBox('Microsoft Edge WebView2 Runtime was not detected on this PC.' + #13#10 +
           'Please install WebView2 Runtime from Microsoft before launching Kiro Web Browser.',
           mbInformation, MB_OK);
    Exit;
  end;

  BootstrapperPath := ExpandConstant('{tmp}\MicrosoftEdgeWebview2Setup.exe');
  WebView2Page.Show;
  try
    WebView2Page.SetText('Downloading Microsoft Edge WebView2 Evergreen Runtime…', 'This is only required once.');
    WebView2Page.SetProgress(25, 100);
    PsCmd := '-NoProfile -ExecutionPolicy Bypass -Command "$env:KIRO_DL_URL=''' + Wv2Url + '''; $env:KIRO_DL_OUT=''' + BootstrapperPath + '''; Invoke-WebRequest -Uri $env:KIRO_DL_URL -OutFile $env:KIRO_DL_OUT -UseBasicParsing"';
    if Exec('powershell.exe', PsCmd, '', SW_HIDE, ewWaitUntilTerminated, ResultCode) and (ResultCode = 0) and FileExists(BootstrapperPath) then
    begin
      WebView2Page.SetText('Installing Microsoft Edge WebView2 Runtime silently…', 'Almost ready…');
      WebView2Page.SetProgress(70, 100);
      Exec(BootstrapperPath, '/silent /install', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    end
    else
    begin
      MsgBox('Could not automatically download Microsoft Edge WebView2 Runtime.' + #13#10 +
             'Please check your internet connection and re-run Setup.',
             mbInformation, MB_OK);
    end;
    WebView2Page.SetProgress(100, 100);
  finally
    WebView2Page.Hide;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpReady) and (not IsWebView2Installed()) then
  begin
    DownloadAndInstallWebView2();
  end;
end;
