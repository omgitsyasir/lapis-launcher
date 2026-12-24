; Inno Setup script for Lapis Launcher.
; It only ever writes the program folder. Libraries, settings, saves and installed extensions live in
; %LOCALAPPDATA%\dev.lapis.launcher-gpui and games in folders of their own: never add an
; [InstallDelete] or [UninstallDelete] entry. scripts/test-update.ps1 checks this before a release.
; Build with:
;   ISCC /DAppVersion=0.1.0-gpui.1 /DStageDir=release-stage /DOutputDir=dist installer\windows\lapis-launcher.iss

#ifndef AppVersion
  #define AppVersion "0.1.0-gpui.1"
#endif

#ifndef StageDir
  #define StageDir "..\..\release-stage"
#endif

#ifndef OutputDir
  #define OutputDir "..\.."
#endif

#ifndef OutputBaseFilename
  #define OutputBaseFilename "lapis-launcher-windows-x64-setup"
#endif

[Setup]
AppId={{8F4E2D1A-6C9B-4A3E-B7D5-2E8C1A9F4B60}
AppName=Lapis Launcher
AppVersion={#AppVersion}
AppVerName=Lapis Launcher {#AppVersion}
AppPublisher=Lapis Gaming
AppPublisherURL=https://github.com/omgitsyasir/lapis-launcher
AppSupportURL=https://github.com/omgitsyasir/lapis-launcher/issues
DefaultDirName={autopf}\Lapis Launcher
DefaultGroupName=Lapis Launcher
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
SetupIconFile=..\..\icons\icon.ico
UninstallDisplayIcon={app}\lapis-launcher.exe
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#StageDir}\lapis-launcher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\lapis-rune-hud.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\extensions\*"; DestDir: "{app}\extensions"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\Lapis Launcher"; Filename: "{app}\lapis-launcher.exe"
Name: "{autodesktop}\Lapis Launcher"; Filename: "{app}\lapis-launcher.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\lapis-launcher.exe"; Description: "{cm:LaunchProgram,Lapis Launcher}"; Flags: nowait postinstall skipifsilent
