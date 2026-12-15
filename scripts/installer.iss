; The Windows installer: puts DreadFaction into the user's own Programs folder, so updates
; need no administrator prompt. Setup offers an all-users install in Program Files as a choice.
; Built by build-windows.ps1 with
; Inno Setup 6, which passes AppVersion and SourceExe.
[Setup]
AppId={{B4A9C2E1-7F3D-4C58-9E21-6D0B8A5F1C47}
AppName=DreadFaction
AppVersion={#AppVersion}
AppPublisher=Tusivo
AppPublisherURL=https://github.com/tusivo/DreadFaction
DefaultDirName={autopf}\DreadFaction
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE
SetupIconFile=..\crates\app\assets\icon\dreadfaction.ico
UninstallDisplayIcon={app}\DreadFaction.exe
OutputDir=..\target\dist
OutputBaseFilename=DreadFaction-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "DreadFaction.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\DreadFaction"; Filename: "{app}\DreadFaction.exe"
Name: "{autodesktop}\DreadFaction"; Filename: "{app}\DreadFaction.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\DreadFaction.exe"; Description: "Start DreadFaction"; Flags: nowait postinstall skipifsilent runasoriginaluser

; What updates leave behind. Accounts and settings in the user's AppData are kept.
[UninstallDelete]
Type: filesandordirs; Name: "{app}\update"
Type: files; Name: "{app}\DreadFaction.old.exe"
