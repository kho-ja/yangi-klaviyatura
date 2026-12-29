[Setup]
AppId=YangiKlaviyaturaDesktopPreview
AppName=Yangi Klaviyatura Desktop Preview
AppVersion={#DesktopVersion}
VersionInfoVersion={#DesktopVersion}.0
SetupIconFile=..\..\crates\daemon-windows\active.ico
CloseApplications=no
DefaultDirName={localappdata}\YangiKlaviyaturaDesktopPreview
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
OutputDir=..\..\target\desktop
OutputBaseFilename=Yangi-Klaviyatura-Desktop-Preview-{#DesktopVersion}
AppMutex=Local\YangiKlaviyaturaDaemon
UninstallDisplayIcon={app}\yangi-klaviyatura-windows.exe
Compression=lzma2
SolidCompression=yes
[InstallDelete]
Type: files; Name: "{app}\data\model.bin"
Type: files; Name: "{app}\data\suffixes.txt"
Type: files; Name: "{app}\data\affixes.txt"
[Files]
Source: "..\..\target\desktop\data\suggestions.bin"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\..\target\release\yangi-klaviyatura-windows.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\desktop\data\model.ykmm"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\..\target\desktop\data\lexicon.bin"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\..\target\desktop\data\english_reject.txt"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\..\target\desktop\data\uz_UZ.aff"; DestDir: "{app}\data"; Flags: ignoreversion
[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "YangiKlaviyaturaDesktop"; Flags: dontcreatekey uninsdeletevalue
[Icons]
Name: "{userprograms}\Yangi Klaviyatura Desktop Preview"; Filename: "{app}\yangi-klaviyatura-windows.exe"
[Run]
Filename: "{app}\yangi-klaviyatura-windows.exe"; Description: "Yangi Klaviyatura"; Flags: nowait postinstall skipifsilent
