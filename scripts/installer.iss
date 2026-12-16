; The Windows installer: puts EmberTeams into the user's own Programs folder, so updates
; need no administrator prompt. Setup offers an all-users install in Program Files as a choice.
; Built by build-windows.ps1 with
; Inno Setup 6, which passes AppVersion and SourceExe.
[Setup]
AppId={{B4A9C2E1-7F3D-4C58-9E21-6D0B8A5F1C47}
AppName=EmberTeams
AppVersion={#AppVersion}
AppPublisher=Tusivo
AppPublisherURL=https://github.com/tusivo/EmberTeams
DefaultDirName={autopf}\EmberTeams
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE
SetupIconFile=..\crates\app\assets\icon\emberteams.ico
UninstallDisplayIcon={app}\EmberTeams.exe
OutputDir=..\target\dist
OutputBaseFilename=EmberTeams-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "EmberTeams.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\EmberTeams"; Filename: "{app}\EmberTeams.exe"
Name: "{autodesktop}\EmberTeams"; Filename: "{app}\EmberTeams.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\EmberTeams.exe"; Description: "Start EmberTeams"; Flags: nowait postinstall skipifsilent runasoriginaluser

; The program and shortcuts from before the rename, when installing over that copy.
[InstallDelete]
Type: files; Name: "{app}\DreadFaction.exe"
Type: files; Name: "{app}\DreadFaction.old.exe"
Type: files; Name: "{autoprograms}\DreadFaction.lnk"
Type: files; Name: "{autodesktop}\DreadFaction.lnk"

; What updates leave behind. Accounts and settings in the user's AppData are kept.
[UninstallDelete]
Type: filesandordirs; Name: "{app}\update"
Type: files; Name: "{app}\EmberTeams.old.exe"
