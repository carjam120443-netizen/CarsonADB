#define MyAppName "CarsonADB"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "CarsonADB Project"
#define MyAppExeName "carsonadb-app.exe"

[Setup]
AppId={{B04C8D1A-9C70-4E55-8A1E-8D1F5B9E2C31}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
; Install only for the current Windows user; no administrator approval required.
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\CarsonADB
DefaultGroupName=CarsonADB
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=CarsonADB-Setup-{#MyAppVersion}-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
UninstallDisplayIcon={app}\{#MyAppExeName}

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\carsonadb-app.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\CarsonADB"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\CarsonADB"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch CarsonADB"; Flags: postinstall nowait skipifsilent
