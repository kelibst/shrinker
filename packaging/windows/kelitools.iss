; Inno Setup script for the Windows installer (KeliToolbox-Setup-<version>.exe).
;
;   iscc /DVersion=0.2.0 packaging\windows\kelitools.iss
;
; Installs for the current user only (no admin prompt) into
; %LOCALAPPDATA%\Programs\Keli Toolbox, adds Start menu / desktop / "Send to"
; shortcuts, can add kelitools to PATH, and offers to install ffmpeg with winget.

#define AppName "Keli Toolbox"
#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\..\target\release\kelitools.exe"
#endif

[Setup]
AppId={{2DF96B85-DE33-420F-9896-1563C78B1832}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher=Keli Booster
AppPublisherURL=https://github.com/kelibst/kelitools
AppSupportURL=https://github.com/kelibst/kelitools/issues
DefaultDirName={autopf}\Keli Toolbox
DefaultGroupName=Keli Toolbox
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\..\dist
OutputBaseFilename=KeliToolbox-Setup-{#Version}
SetupIconFile=..\icons\kelitools.ico
UninstallDisplayIcon={app}\kelitools.ico
UninstallDisplayName={#AppName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\LICENSE

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"
Name: "sendto"; Description: "Add Keli Toolbox to the right-click ""Send to"" menu (for folders and files)"; GroupDescription: "Shortcuts:"
Name: "addpath"; Description: "Let me type ""kelitools"" in a terminal (adds it to PATH)"; GroupDescription: "Terminal:"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\icons\kelitools.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Keli Toolbox"; Filename: "{app}\kelitools.exe"; IconFilename: "{app}\kelitools.ico"; Comment: "Shrink videos and photos, Markdown to Word, voices"
Name: "{group}\Uninstall Keli Toolbox"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Keli Toolbox"; Filename: "{app}\kelitools.exe"; IconFilename: "{app}\kelitools.ico"; Tasks: desktopicon
Name: "{usersendto}\Keli Toolbox"; Filename: "{app}\kelitools.exe"; IconFilename: "{app}\kelitools.ico"; Tasks: sendto

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addpath; Check: NeedsAddPath(ExpandConstant('{app}'))

[Run]
Filename: "{cmd}"; Parameters: "/c winget install -e --id Gyan.FFmpeg --accept-source-agreements --accept-package-agreements"; Description: "Install ffmpeg now (shrinking needs it; downloads about 100 MB)"; StatusMsg: "Installing ffmpeg with winget…"; Flags: postinstall waituntilterminated; Check: NeedsFfmpeg
Filename: "{app}\kelitools.exe"; Description: "Open Keli Toolbox"; Flags: postinstall nowait skipifsilent

[Code]
function NeedsAddPath(Dir: string): Boolean;
var
  Paths: string;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Paths) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Paths) + ';') = 0;
end;

function CommandWorks(Cmd: string): Boolean;
var
  Code: Integer;
begin
  Result := Exec(ExpandConstant('{cmd}'), '/c ' + Cmd + ' >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
end;

// Offer the winget step only when ffmpeg is missing and winget is there to fetch it.
function NeedsFfmpeg: Boolean;
begin
  Result := (not CommandWorks('where ffmpeg'))
    and (not FileExists(ExpandConstant('{localappdata}\Microsoft\WinGet\Links\ffmpeg.exe')))
    and CommandWorks('where winget');
end;

// Take Keli Toolbox back off PATH when it is uninstalled.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Paths, Dir: string;
  P: Integer;
begin
  if CurUninstallStep <> usPostUninstall then exit;
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Paths) then exit;
  Dir := ';' + ExpandConstant('{app}');
  P := Pos(Uppercase(Dir), Uppercase(Paths));
  if P > 0 then
  begin
    Delete(Paths, P, Length(Dir));
    RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Paths);
  end;
end;
