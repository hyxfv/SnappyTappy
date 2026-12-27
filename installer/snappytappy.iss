[Setup]
AppName=SnappyTappy
AppVersion=0.1.0
DefaultDirName={autopf}\SnappyTappy
DefaultGroupName=SnappyTappy
UninstallDisplayIcon={app}\snappytappy.exe
OutputDir=..\dist\installer
OutputBaseFilename=SnappyTappy-Setup-0.1.0
SetupIconFile=..\assets\snappytappy.ico
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Files]
Source: "..\dist\installer_bin\snappytappy.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\SnappyTappy"; Filename: "{app}\snappytappy.exe"

[Tasks]
Name: "startup"; Description: "Launch SnappyTappy automatically with Windows"; GroupDescription: "Startup:"; Flags: unchecked

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "SnappyTappy"; ValueData: """{app}\snappytappy.exe"""; Tasks: startup

[Run]
Filename: "{app}\snappytappy.exe"; Description: "Start SnappyTappy now"; Flags: nowait postinstall skipifsilent
