; What people get on Windows: starfall with its voice, for this person only, so Windows asks for no password.
; Made by package.ps1, which gives Version, From and To.
[Setup]
AppId=starfall
AppName=starfall
AppVersion={#Version}
AppPublisher=starfall contributors
AppPublisherURL=https://theskyfall.site
AppSupportURL=https://github.com/isonlycoolie/starfall/issues
VersionInfoVersion={#Version}
DefaultDirName={localappdata}\Programs\starfall
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
DisableProgramGroupPage=yes
DisableDirPage=yes
DisableReadyPage=yes
CloseApplications=force
RestartApplications=no
WizardStyle=modern
SetupIconFile=..\assets\star.ico
UninstallDisplayIcon={app}\starfall.exe
UninstallDisplayName=starfall
; The voice hardly gets smaller, so there is no point in making people wait for it.
Compression=lzma2/fast
OutputDir={#To}
OutputBaseFilename=starfall-setup

[Tasks]
Name: desktop; Description: "Put starfall on the desktop"; Flags: unchecked

[Files]
Source: "{#From}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{userprograms}\starfall"; Filename: "{app}\starfall.exe"
Name: "{userdesktop}\starfall"; Filename: "{app}\starfall.exe"; Tasks: desktop

[Run]
Filename: "{app}\starfall.exe"; Description: "Open starfall"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; Only this one: there may be another starfall elsewhere.
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -Command ""Get-Process starfall | Where-Object Path -eq '{app}\starfall.exe' | Stop-Process -Force"""; Flags: runhidden; RunOnceId: "stop"

; Nothing may start it any more.
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /TN starfall /F"; Flags: runhidden; RunOnceId: "alarm"

[UninstallDelete]
Type: files; Name: "{app}\starfall-old*.exe"
Type: filesandordirs; Name: "{userappdata}\starfall\update"
