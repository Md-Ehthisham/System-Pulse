[Setup]
AppId=SystemPulseWidget.SilkByte
AppName=System Pulse
AppVersion=1.5.0
DefaultDirName={localappdata}\Programs\System Pulse
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=dist
OutputBaseFilename=System-Pulse-Setup
UninstallDisplayIcon={app}\system-pulse.exe
Compression=lzma2
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=no

[Files]
Source: "target\release\system-pulse.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"
Source: "assets\system-pulse-logo.svg"; DestDir: "{app}\assets"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"
[Icons]
Name: "{userprograms}\System Pulse"; Filename: "{app}\system-pulse.exe"
Name: "{userdesktop}\System Pulse"; Filename: "{app}\system-pulse.exe"; Tasks: desktopicon
[Run]
Filename: "{app}\system-pulse.exe"; Description: "Launch System Pulse"; Flags: nowait postinstall skipifsilent
[UninstallRun]
Filename: "{app}\system-pulse.exe"; Parameters: "--quit"; Flags: runhidden waituntilterminated
[Code]
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Key, Cmd: String;
begin
  Key := 'Software\Microsoft\Windows\CurrentVersion\Run';
  if Step = usUninstall then
    if RegQueryStringValue(HKCU, Key, 'System Pulse', Cmd) then
      if CompareText(Cmd, ExpandConstant('"{app}\system-pulse.exe"')) = 0 then
        RegDeleteValue(HKCU, Key, 'System Pulse');
end;
