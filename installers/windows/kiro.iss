; Kiro Web Browser v1.2 — Universal Windows Setup Wizard (Inno Setup 6)
; Online installer: detects CPU architecture (x64 vs ARM64), installs the matching
; binary, and checks/downloads Microsoft Edge WebView2 Runtime if missing.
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
WizardImageFile=wizard_sidebar.bmp
WizardSmallImageFile=wizard_small.bmp
WizardImageStretch=no
WizardImageBackColor=$00191210
WizardSmallImageBackColor=$001F1614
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

function GetArchLabel(): String;
begin
  if IsArm64() then
    Result := 'ARM64 (Windows on ARM)'
  else
    Result := 'x86_64 (64-bit Intel / AMD)';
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

function GetWebView2Status(): String;
begin
  if IsWebView2Installed() then
    Result := 'Detected (ready)'
  else
    Result := 'Not detected (will auto-download)';
end;

procedure InitializeWizard();
begin
  WizardForm.WelcomeLabel1.Caption := 'Welcome to Kiro Setup';
  WizardForm.WelcomeLabel2.Caption :=
    'This will install Kiro Web Browser v{#MyAppVersion} on your computer.' + #13#10 + #13#10 +
    'Detected System:' + #13#10 +
    '  • CPU Architecture: ' + GetArchLabel() + #13#10 +
    '  • WebView2 Runtime: ' + GetWebView2Status() + #13#10 + #13#10 +
    'Highlights:' + #13#10 +
    '  • Pure Rust Speed — native WebView2 engine, zero Chromium bloat' + #13#10 +
    '  • Ad & Tracker Shield — built in, no extensions required' + #13#10 +
    '  • Split Screen & Live Tab Previews' + #13#10 +
    '  • Smart Hardware Efficiency (adapts to your CPU & RAM)' + #13#10 + #13#10 +
    'Your bookmarks, history, and profiles in %USERPROFILE%\.kiro are always preserved.';
  WebView2Page := CreateOutputProgressPage('Checking Runtime Requirements', 'Verifying Microsoft Edge WebView2 Runtime…');
end;

function DownloadAndInstallWebView2(): Boolean;
var
  BootstrapperPath: String;
  ResultCode: Integer;
  PsCmd: String;
  Wv2Url: String;
begin
  Result := True;
  Wv2Url := '{#WebView2Url}';
  if Wv2Url = '' then
    Wv2Url := GetEnv('KIRO_WEBVIEW2_URL');
  if Wv2Url = '' then
  begin
    MsgBox('Microsoft Edge WebView2 Runtime was not detected on this PC.' + #13#10 +
           'Please install WebView2 Runtime from Microsoft before launching Kiro Web Browser.',
           mbError, MB_OK);
    Result := False;
    Exit;
  end;

  BootstrapperPath := ExpandConstant('{tmp}\MicrosoftEdgeWebview2Setup.exe');
  WebView2Page.Show;
  try
    WebView2Page.SetText('Downloading Microsoft Edge WebView2 Evergreen Runtime…', 'This is only required once.');
    WebView2Page.SetProgress(25, 100);
    PsCmd := '-NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference=''SilentlyContinue''; [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri ''' + Wv2Url + ''' -OutFile ''' + BootstrapperPath + ''' -UseBasicParsing"';
    if Exec('powershell.exe', PsCmd, '', SW_HIDE, ewWaitUntilTerminated, ResultCode) and (ResultCode = 0) and FileExists(BootstrapperPath) then
    begin
      WebView2Page.SetText('Installing Microsoft Edge WebView2 Runtime silently…', 'Almost ready…');
      WebView2Page.SetProgress(70, 100);
      if Exec(BootstrapperPath, '/silent /install', '', SW_HIDE, ewWaitUntilTerminated, ResultCode) and (ResultCode = 0) then
      begin
        WebView2Page.SetProgress(100, 100);
        Result := True;
      end
      else
      begin
        MsgBox('WebView2 Runtime installer exited with code ' + IntToStr(ResultCode) + '.' + #13#10 +
               'You can continue setup, or install WebView2 manually from Microsoft.',
               mbInformation, MB_OK);
      end;
    end
    else
    begin
      MsgBox('Could not download Microsoft Edge WebView2 Runtime.' + #13#10 +
             'Please check your internet connection and re-run Setup.',
             mbError, MB_OK);
      Result := False;
    end;
  finally
    WebView2Page.Hide;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpReady) and (not IsWebView2Installed()) then
  begin
    Result := DownloadAndInstallWebView2();
  end;
end;
