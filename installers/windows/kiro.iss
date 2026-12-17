; Kiro Web Browser v1.1.0 — Universal Windows Graphical Installer (x64 + ARM64)
#define MyAppName "Kiro Web Browser"
#define MyAppVersion "1.1.0"
#define MyAppPublisher "Kiro"
#define MyAppExeName "kiro.exe"

[Setup]
AppId={{8E4C7D2B-4B9A-4D2E-9F1A-6C2A8E0B1000}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
OutputDir=..\..\dist
OutputBaseFilename=Kiro-Web-Browser-v{#MyAppVersion}-Windows-Setup
SetupIconFile=kiro.ico
UninstallDisplayIcon={app}\kiro.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableDirPage=no
DisableWelcomePage=no
ArchitecturesAllowed=x64compatible arm64
ArchitecturesInstallIn64BitMode=x64compatible
InfoBeforeFile=..\..\installers\windows\features.txt

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional icons:"; Flags: unchecked

[Files]
Source: "..\..\source\target\x86_64-pc-windows-msvc\release\kiro.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: not IsArm64
Source: "..\..\source\target\aarch64-pc-windows-msvc\release\kiro.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: IsArm64
Source: "kiro.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kiro.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\kiro.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName} v{#MyAppVersion}"; Flags: nowait postinstall skipifsilent
