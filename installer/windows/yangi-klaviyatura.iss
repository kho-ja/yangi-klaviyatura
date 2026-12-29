; Yangi O'zbek Klaviaturasi — Windows Setup Installer (Inno Setup 6)
; Build via:
;   pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/package-windows-release.ps1 -Version 0.6.0

#ifndef MyAppVersion
  #define MyAppVersion "0.6.0"
#endif

#ifndef SourceDir
  #define SourceDir "..\..\native\tsf\out-msvc\Release"
#endif

#ifndef DataDir
  #define DataDir "..\..\native\tsf\out-msvc\Release\data"
#endif

#ifndef OutputDir
  #define OutputDir "..\..\release"
#endif

[Setup]
SetupIconFile=..\..\crates\daemon-windows\active.ico
UninstallDisplayIcon={app}\yangi_klaviyatura_tsf.dll,0
AppId={{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}
AppName=Yangi O'zbek Klaviaturasi
AppVersion={#MyAppVersion}
AppVerName=Yangi O'zbek Klaviaturasi {#MyAppVersion}
AppPublisher=kho-ja
AppPublisherURL=https://github.com/kho-ja/yangi-klaviyatura
AppSupportURL=https://github.com/kho-ja/yangi-klaviyatura/issues
DefaultDirName={autopf}\Yangi Klaviatura
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
OutputDir={#OutputDir}
OutputBaseFilename=Yangi-Ozbek-Klaviaturasi-{#MyAppVersion}-Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
RestartApplications=no
RestartIfNeededByRun=no
UninstallDisplayName=Yangi O'zbek Klaviaturasi
VersionInfoVersion={#MyAppVersion}.0
VersionInfoDescription=Yangi O'zbek Klaviaturasi (Windows TSF)
VersionInfoProductName=Yangi O'zbek Klaviaturasi

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
WelcomeLabel2=This will install [name/ver] (Windows TSF keyboard for the new Uzbek alphabet) on your computer.%n%nAfter installation, press Win + Space and select "O'zbek (Yangi)".
FinishedLabel=Setup has finished installing [name] on your computer.%n%nPress Win + Space and select "O'zbek (Yangi)" to start typing.%n(If Uzbek (Latin) is not added yet: Settings -> Time & Language -> Language & region -> Add a language -> Uzbek (Latin).)

[Files]
Source: "{#SourceDir}\yangi_klaviyatura_tsf.dll"; DestDir: "{app}"; Flags: ignoreversion regserver 64bit uninsrestartdelete
#if FileExists(DataDir + "\model.bin")
Source: "{#DataDir}\model.bin"; DestDir: "{app}\data"; Flags: ignoreversion
#else
Source: "{#DataDir}\model.ykmm"; DestDir: "{app}\data"; Flags: ignoreversion
#endif
#if FileExists(DataDir + "\lexicon.bin")
Source: "{#DataDir}\lexicon.bin"; DestDir: "{app}\data"; Flags: ignoreversion
#else
Source: "{#DataDir}\lexicon.txt"; DestDir: "{app}\data"; Flags: ignoreversion
#endif
Source: "{#DataDir}\english_reject.txt"; DestDir: "{app}\data"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#DataDir}\uz_UZ.aff"; DestDir: "{app}\data"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#DataDir}\suffixes.txt"; DestDir: "{app}\data"; Flags: ignoreversion skipifsourcedoesntexist

Source: "{#DataDir}\affixes.txt"; DestDir: "{app}\data"; Flags: ignoreversion skipifsourcedoesntexist

[InstallDelete]
#if !FileExists(DataDir + "\suffixes.txt") && (FileExists(DataDir + "\affixes.txt") || FileExists(DataDir + "\uz_UZ.aff"))
Type: files; Name: "{app}\data\suffixes.txt"
#endif
#if !FileExists(DataDir + "\affixes.txt") && FileExists(DataDir + "\uz_UZ.aff")
Type: files; Name: "{app}\data\affixes.txt"
#endif
#if !FileExists(DataDir + "\model.bin")
Type: files; Name: "{app}\data\model.bin"
#endif
#if !FileExists(DataDir + "\lexicon.bin")
Type: files; Name: "{app}\data\lexicon.bin"
#endif

[Run]
; Grant Windows 11 AppContainer (Notepad, Edge, UWP) read+execute access silently.
Filename: "{sys}\icacls.exe"; Parameters: """{app}"" /grant *S-1-15-2-1:(OI)(CI)(RX) /T /Q"; Flags: runhidden waituntilterminated

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  DllPath, BackupPath: string;
  FindRec: TFindRec;
  Idx: Integer;
begin
  if CurStep <> ssInstall then
    Exit;

  // Clean up any stale .old backups or leftover .tmp files if no longer locked.
  if FindFirst(ExpandConstant('{app}\yangi_klaviyatura_tsf.dll.old.*'), FindRec) then
  begin
    try
      repeat
        DeleteFile(ExpandConstant('{app}\') + FindRec.Name);
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;

  // Rename an in-use DLL aside before extraction so Setup writes + registers cleanly with no reboot.
  DllPath := ExpandConstant('{app}\yangi_klaviyatura_tsf.dll');
  if FileExists(DllPath) then
  begin
    for Idx := 1 to 99 do
    begin
      BackupPath := DllPath + '.old.' + IntToStr(Idx);
      if not FileExists(BackupPath) then
      begin
        if RenameFile(DllPath, BackupPath) then
          Break;
      end;
    end;
  end;
end;

function NeedRestart(): Boolean;
begin
  Result := False;
end;
