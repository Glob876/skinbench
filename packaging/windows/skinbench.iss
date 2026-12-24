#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif

[Setup]
AppId={{8F9F5D8C-4B61-4B5D-9C2E-6F3A1D7B2E40}
AppName=SkinBench
AppVersion={#MyAppVersion}
AppPublisher=Glob876
AppPublisherURL=https://github.com/Glob876/skinbench
AppSupportURL=https://github.com/Glob876/skinbench/issues
DefaultDirName={autopf}\SkinBench
DefaultGroupName=SkinBench
DisableProgramGroupPage=yes
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\..\dist
OutputBaseFilename=skinbench-v{#MyAppVersion}-windows-x86_64-setup
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\skinbench.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\x86_64-pc-windows-msvc\release\skinbench.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\icon.png"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\icon.svg"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\icon.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\SkinBench"; Filename: "{app}\skinbench.exe"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\SkinBench"; Filename: "{app}\skinbench.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\skinbench.exe"; Description: "{cm:LaunchProgram,SkinBench}"; Flags: nowait postinstall skipifsilent
