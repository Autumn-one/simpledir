; simpledir's installer (Inno Setup 6.7.4 or later; 6.6 brought dark mode).
;
;   iscc /DAppVersion=0.4.0 /DArch=x64 /DSourceExe=..\dist\simpledir-0.4.0.exe /O..\dist installer\simpledir.iss
;
; `cargo xtask build` runs this when Inno Setup is installed. It installs for the current user by
; default (%LOCALAPPDATA%\Programs\simpledir, no administrator approval); the first dialog also offers
; "all users" (Program Files). Besides the files it only writes the uninstall entry Windows lists
; under Settings > Apps, and for all users simpledir's COM class (see [Registry]).
;
; simpledir's own updater runs a newer setup with /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
; /NOREDIRECTIONGUARD, and /LAUNCH to start simpledir again when it is done (with /BACKGROUND: in the
; background, no window). Without /LAUNCH (simpledir was quit) nothing starts; the next start is the new
; version.
;
; RedirectionGuard (#406): Inno Setup 6.7.0 and later turn on this Windows mitigation for Setup,
; and a process with it can't follow junctions a standard user made (Scoop's `current`: os error
; 448). 6.7.0 to 6.7.3 pass it on to the simpledir started by [Run], and so does 6.7.4 when Setup didn't
; have to ask for elevation, as in a per-user install; simpledir then starts itself again through the
; desktop shell (crates/app/src/platform/windows/redirection_guard.rs). An update is per-user and
; silent, so the updater turns the mitigation off for it (/NOREDIRECTIONGUARD); an install started
; by hand keeps it.
; Uninstalling runs `simpledir.exe --uninstall --quiet` first, which undoes what simpledir changed itself
; (the search service, "Open folders in simpledir", saved passwords, its data folders). Settings are
; kept or removed as asked; /KEEPSETTINGS or /REMOVESETTINGS answer for the in-app "Remove simpledir".

; 6.7.0 to 6.7.3 pass RedirectionGuard on to the programs [Run] starts (see above).
#if Ver < EncodeVer(6,7,4)
  #error Inno Setup 6.7.4 or later is needed (6.7.0 to 6.7.3 pass RedirectionGuard on to simpledir, #406)
#endif

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Arch
  #define Arch "x64"
#endif
; Previews only: /DWizardMode=light or dark; releases follow Windows (dynamic).
#ifndef WizardMode
  #define WizardMode "dynamic"
#endif
#ifndef SourceExe
  #error Pass /DSourceExe=<path to simpledir.exe>
#endif
#if Arch == "arm64"
  #define ArchSuffix "-arm64"
  #define ArchAllowed "arm64"
#else
  #define ArchSuffix ""
  #define ArchAllowed "x64compatible"
#endif

[Setup]
AppId={{00B8360A-9FEC-46A9-9227-FE8AD6079C61}
AppName=simpledir
AppVersion={#AppVersion}
AppVerName=simpledir {#AppVersion}
AppPublisher=simpledir contributors
AppPublisherURL=https://github.com/Autumn-one/simpledir
AppSupportURL=https://github.com/Autumn-one/simpledir/issues
AppUpdatesURL=https://github.com/Autumn-one/simpledir/releases
VersionInfoVersion={#Copy(AppVersion, 1, Pos("-", AppVersion + "-") - 1)}
VersionInfoProductName=simpledir
VersionInfoDescription=simpledir setup
DefaultDirName={autopf}\simpledir
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed={#ArchAllowed}
ArchitecturesInstallIn64BitMode={#ArchAllowed}
MinVersion=10.0.17763
OutputBaseFilename=simpledir-{#AppVersion}{#ArchSuffix}-setup
SetupIconFile=..\crates\app\assets\brand\arke.ico
UninstallDisplayIcon={app}\simpledir.exe
UninstallDisplayName=simpledir
UninstallFilesDir={app}\simpledir-uninstall
WizardStyle=modern {#WizardMode}
WizardSizePercent=100
WizardImageFile=wizard-100.bmp,wizard-125.bmp,wizard-150.bmp,wizard-175.bmp,wizard-200.bmp
WizardSmallImageFile=wizard-small-100.bmp,wizard-small-125.bmp,wizard-small-150.bmp,wizard-small-175.bmp,wizard-small-200.bmp
; Dynamic mode takes separate images for dark; the transparent ones work on both backgrounds.
WizardImageFileDynamicDark=wizard-100.bmp,wizard-125.bmp,wizard-150.bmp,wizard-175.bmp,wizard-200.bmp
WizardSmallImageFileDynamicDark=wizard-small-100.bmp,wizard-small-125.bmp,wizard-small-150.bmp,wizard-small-175.bmp,wizard-small-200.bmp
WizardImageAlphaFormat=defined
WizardImageStretch=no
WizardImageBackColor=$fbfbfb
WizardImageBackColorDynamicDark=$272727
Compression=lzma2/max
SolidCompression=yes
; simpledir is asked to quit first (PrepareToInstall); whatever is left is closed by Windows.
CloseApplications=force
CloseApplicationsFilter=simpledir.exe
RestartApplications=no

; Traditional and Simplified Chinese when this Inno Setup has them (they ship as unofficial
; translations in some versions).
#define ZhTw FileExists(CompilerPath + "Languages\ChineseTraditional.isl")
#define ZhCn FileExists(CompilerPath + "Languages\ChineseSimplified.isl")

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
#if ZhTw
Name: "zhtw"; MessagesFile: "compiler:Languages\ChineseTraditional.isl"
#endif
#if ZhCn
Name: "zhcn"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"
#endif

[Messages]
; The tasks page starts the install (no Ready page), and its button says so.
en.SelectTasksLabel2=Select the additional tasks you would like Setup to perform while installing [name], then click Install.

[CustomMessages]
en.KeepSettings=Keep your simpledir settings, pinned folders and workspaces for next time?
en.ArkeInstallFolder=This folder contains Arke. Select a different folder for simpledir.
#if ZhTw
zhtw.KeepSettings=要保留 simpledir 的設定、釘選的資料夾和工作區，下次安裝時繼續使用嗎？
zhtw.ArkeInstallFolder=Arke 已安裝在此資料夾。請為 simpledir 選擇其他資料夾。
#endif
#if ZhCn
zhcn.KeepSettings=要保留 simpledir 的设置、固定的文件夹和工作区，下次安装时继续使用吗？
zhcn.ArkeInstallFolder=此文件夹已安装 Arke。请为 simpledir 选择其他文件夹。
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "simpledir.exe"; Flags: ignoreversion

[Icons]
; The installed copy's AppUserModelID (`crates/platform/src/windows/app_id.rs`): pinned from
; these, simpledir shares the taskbar button of its windows (#589).
Name: "{autoprograms}\simpledir"; Filename: "{app}\simpledir.exe"; AppUserModelID: "Autumn-one.simpledir"
Name: "{autodesktop}\simpledir"; Filename: "{app}\simpledir.exe"; AppUserModelID: "Autumn-one.simpledir"; Tasks: desktopicon

[Registry]
; All users only (#451): "Open folders in simpledir" points folders at simpledir's COM class from HKCU, but a
; program running as administrator doesn't read per-user COM classes, so it got "Class not
; registered". The class in HKLM lets it reach simpledir; RunAs "Interactive User" makes COM start
; simpledir.exe as the signed-in user, never as administrator. On its own (the setting off) nothing uses
; it. Uninstalling deletes both keys.
Root: HKLM; Subkey: "Software\Classes\CLSID\{{E5192B54-930F-4CC0-BF1E-450515518234}"; ValueType: string; ValueName: ""; ValueData: "simpledir"; Flags: uninsdeletekey; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\CLSID\{{E5192B54-930F-4CC0-BF1E-450515518234}"; ValueType: string; ValueName: "AppID"; ValueData: "{{E5192B54-930F-4CC0-BF1E-450515518234}"; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\CLSID\{{E5192B54-930F-4CC0-BF1E-450515518234}\LocalServer32"; ValueType: string; ValueName: ""; ValueData: """{app}\simpledir.exe"""; Check: IsAdminInstallMode
Root: HKLM; Subkey: "Software\Classes\AppID\{{E5192B54-930F-4CC0-BF1E-450515518234}"; ValueType: string; ValueName: "RunAs"; ValueData: "Interactive User"; Flags: uninsdeletekey; Check: IsAdminInstallMode

[Run]
Filename: "{app}\simpledir.exe"; Description: "{cm:LaunchProgram,simpledir}"; Flags: nowait postinstall skipifsilent runasoriginaluser
; After an update simpledir reopens the tabs that were open (`--after-update`; 0: the old process is
; already gone, there is nothing to wait for).
Filename: "{app}\simpledir.exe"; Parameters: "--after-update 0"; Check: LaunchAfterUpdate; Flags: nowait runasoriginaluser
; Updated while simpledir ran in the background with no window open: back in the background.
Filename: "{app}\simpledir.exe"; Parameters: "--background"; Check: LaunchInBackground; Flags: nowait runasoriginaluser

[Code]
var
  KeepSettings: Boolean;

function HasParam(Name: String): Boolean;
begin
  Result := Pos(Uppercase(Name), Uppercase(GetCmdTail)) > 0;
end;

{ simpledir's updater passes /LAUNCH so the new version starts when the silent update is done. }
function LaunchAfterUpdate: Boolean;
begin
  Result := WizardSilent and HasParam('/LAUNCH') and not HasParam('/BACKGROUND');
end;

{ /LAUNCH /BACKGROUND: simpledir ran in the background with no window, and goes back to that. }
function LaunchInBackground: Boolean;
begin
  Result := WizardSilent and HasParam('/LAUNCH') and HasParam('/BACKGROUND');
end;

{ Without the Ready page, the page before it starts the install: say so on its button. }
procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpSelectTasks then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
end;

{ Ask a running simpledir to quit before its exe is replaced. Nothing happens when none is running. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  if FileExists(ExpandConstant('{app}\arke.exe')) then
  begin
    Result := CustomMessage('ArkeInstallFolder');
    Exit;
  end;
  if FileExists(ExpandConstant('{app}\simpledir.exe')) then
  begin
    { Returns once simpledir is gone (up to 10 s); whatever is left is closed by Windows. }
    Exec(ExpandConstant('{app}\simpledir.exe'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Params: String;
  Code, I: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    if HasParam('/KEEPSETTINGS') then
      KeepSettings := True
    else if HasParam('/REMOVESETTINGS') then
      KeepSettings := False
    else if UninstallSilent then
      KeepSettings := True
    else
      KeepSettings := MsgBox(CustomMessage('KeepSettings'), mbConfirmation, MB_YESNO) = IDYES;
    Params := '--uninstall --quiet';
    if KeepSettings then
      Params := Params + ' --keep-settings';
    Exec(ExpandConstant('{app}\simpledir.exe'), Params, '', SW_HIDE, ewWaitUntilTerminated, Code);
    { simpledir has quit, but Windows may hold its exe a moment longer: wait until it can go. }
    for I := 1 to 30 do
    begin
      if not FileExists(ExpandConstant('{app}\simpledir.exe')) then
        Break;
      if DeleteFile(ExpandConstant('{app}\simpledir.exe')) then
        Break;
      Sleep(500);
    end;
  end;
end;
