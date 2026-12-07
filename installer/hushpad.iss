; Inno Setup script for Hushpad. Build it with tools\build-installer.ps1,
; which builds the release exe and passes the version from Cargo.toml.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#define AppName "Hushpad"
#define AppExe "hushpad.exe"
; Must match RUN_VALUE in src/window/settings.rs, so the installer and the
; settings page manage the same entry.
#define RunValue "Hushpad"
#define RunKey "Software\Microsoft\Windows\CurrentVersion\Run"

[Setup]
AppId={{1D7B983D-17D0-4223-B116-99B1C07EBA60}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Seth
VersionInfoVersion={#AppVersion}
; Per-user install into %LOCALAPPDATA%\Programs, with no admin prompt.
PrivilegesRequired=lowest
DefaultDirName={autopf}\{#AppName}
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
; Hushpad holds this mutex while it runs. Setup and uninstall wait for it
; to close, since the exe can't be replaced while it's in use.
AppMutex=Local\Hushpad.SingleInstance
SetupIconFile=..\assets\hushpad.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputDir=Output
OutputBaseFilename=hushpad-setup-{#AppVersion}

[Tasks]
Name: "startup"; Description: "Start Hushpad when I sign in"

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE.md"; DestDir: "{app}\licenses"; DestName: "hushpad.txt"
Source: "..\assets\fluent-emoji\LICENSE"; DestDir: "{app}\licenses"; DestName: "fluent-emoji.txt"

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"

[Registry]
; Starts hidden in the tray, like the entry the settings page writes.
Root: HKCU; Subkey: "{#RunKey}"; ValueType: string; ValueName: "{#RunValue}"; ValueData: """{app}\{#AppExe}"" --hidden"; Tasks: startup

[Run]
Filename: "{app}\{#AppExe}"; Description: "Start Hushpad now"; Flags: nowait postinstall skipifsilent

[Code]
function VaultDir(): String;
begin
  Result := ExpandConstant('{userappdata}\{#AppName}');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  // Unticking the task on an upgrade turns start at sign-in off.
  if (CurStep = ssPostInstall) and not WizardIsTaskSelected('startup') then
    RegDeleteValue(HKCU, '{#RunKey}', '{#RunValue}');
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    // The settings page can add this entry too, so remove it whatever the
    // task said at install time. The saved window position goes as well.
    RegDeleteValue(HKCU, '{#RunKey}', '{#RunValue}');
    RegDeleteKeyIncludingSubkeys(HKCU, 'Software\{#AppName}');
  end;
  // Notes stay unless the person says otherwise. A silent uninstall keeps them.
  if (CurUninstallStep = usPostUninstall) and DirExists(VaultDir()) and not UninstallSilent() then
  begin
    if MsgBox('Delete your Hushpad notes too?' #13#10#13#10 +
        'Your encrypted notes are in ' + VaultDir() + '. Choose No to keep them for a later reinstall.' #13#10#13#10 +
        'Deleting them can''t be undone, and your recovery key won''t bring them back.',
        mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      DelTree(VaultDir(), True, True, True);
  end;
end;
