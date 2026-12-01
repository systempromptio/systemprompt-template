; harness.nsi: the per-user Windows installer of the harness desktop app.
;
; One script serves every brand and channel; package.ps1 passes the identity of the build it packs, taken from the
; same values as extensions/harness/brand (sp-brand), so each (brand, channel) installs into its own directory, under
; its own uninstall entry, with its own Start menu shortcut and URL scheme, and never replaces another.
;
; Required defines (makensis /D<name>=<value>):
;   STAGE        directory holding harness.exe (the Rune desktop host) and the icon when APP_ICON is defined
;   OUTFILE      the installer to write
;   VERSION      product version, MAJOR.MINOR.PATCH (sp-brand's VERSION)
;   PRODUCT      display name, e.g. "systemprompt Harness Canary"
;   VENDOR       publisher shown in Apps and features
;   APP_ID       app id, e.g. "io.systemprompt.harness.canary"; keys the uninstall entry and the AppUserModelID
;   SCHEME       URL scheme the app answers, e.g. "sp-harness-canary"
;   INSTALL_NAME directory name under %LOCALAPPDATA%\Programs
;
; Optional define:
;   APP_ICON     file name of the icon in STAGE; without it the installer keeps NSIS's own icon, installs no icon
;                file and points the shortcut at the executable
;
; A double-clicked install shows one progress window, closes it and starts the app. Its bar is a marquee: the
; payload is one solid-compressed file, which gives a counting bar nothing to count (it sat at 1%).
; Command line: /S silent, /D=<dir> another install directory, /FILESONLY copies and removes files only (no
; shortcut, no registry), which is what package.ps1 -TestInstall uses so a test leaves the machine untouched.
;
; Update mode: the app's updater (core crate systemprompt-update) starts this installer with /S /UPDATE=1
; /RELAUNCH=1 and quits at once. /UPDATE=1 keeps the install directory the uninstall entry records (so an update never
; moves the app, whatever /D= says), waits up to 60 s for the running harness.exe to let go of its file, and writes
; update-result.json ({"version": "X.Y.Z", "ok": true|false, "code": n}) into the user data directory so the next
; launch can say "Updated to X.Y.Z" or report the failure. Codes: 0 installed, 1 the install failed, 2 the app was
; still running after the wait (nothing was touched; the installer exits with code 2). /RELAUNCH=1 starts the app
; after a successful install, silent or not. The app is started with no arguments: its command line hands unknown
; flags to Rune's tooling parser, which could take them for a headless run.
;
; User data is not under the install directory: it lives in %LOCALAPPDATA%\<vendor>\<product> (sp-brand
; data_root) and the uninstaller never touches it, so a reinstall finds the same accounts, sessions and settings.
;
; Icon pipeline: app.ico is staged by package.ps1 from extensions/ui/hosts/desktop/assets/icons/icon.ico, the same file
; the desktop host's build.rs embeds as icon resource 1 (window, taskbar, Alt+Tab), and is the installer's and the
; uninstaller's own icon (Icon, UninstallIcon) and the Start menu shortcut's. It holds 16, 24, 32, 48, 64, 128 and
; 256 px images; to change it, run `python3 extensions/ui/hosts/desktop/assets/icons/generate.py`, which writes it
; from the site's icon. A per-brand or per-channel tint goes in a sibling file (icon-<brand>-<channel>.ico) that
; package.ps1 prefers when it exists.
;
; Taskbar: the Start menu shortcut points at the installed harness.exe and carries the brand icon, so "Pin to
; taskbar" on it (or on the running window) gives one taskbar button with that icon; the running window and the
; shortcut share the executable path, which is what Windows groups the button by.

Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!macro RequireDefine NAME
  !ifndef ${NAME}
    !error "harness.nsi: define ${NAME} (see the header of this script)"
  !endif
!macroend
!insertmacro RequireDefine STAGE
!insertmacro RequireDefine OUTFILE
!insertmacro RequireDefine VERSION
!insertmacro RequireDefine PRODUCT
!insertmacro RequireDefine VENDOR
!insertmacro RequireDefine APP_ID
!insertmacro RequireDefine SCHEME
!insertmacro RequireDefine INSTALL_NAME

!define EXE "harness.exe"
!ifdef APP_ICON
  !define SHORTCUT_ICON "$INSTDIR\${APP_ICON}"
!else
  !define SHORTCUT_ICON "$INSTDIR\${EXE}"
!endif
!define REG_UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_ID}"
!define REG_SCHEME "Software\Classes\${SCHEME}"
!define REG_AUMID "Software\Classes\AppUserModelId\${APP_ID}"
!define SCHEME_COMMAND '"$INSTDIR\${EXE}" "%1"'
!define SHORTCUT "$SMPROGRAMS\${PRODUCT}.lnk"
; sp-brand's data_root: %LOCALAPPDATA%\<vendor>\<display name>.
!define DATA_DIR "$LOCALAPPDATA\${VENDOR}\${PRODUCT}"
!define UPDATE_RESULT "update-result.json"
; 120 tries 500 ms apart: the 60 s the app is given to exit.
!define WAIT_TRIES 120
!define CODE_FAILED 1
!define CODE_LOCKED 2

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

Name "${PRODUCT}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\${INSTALL_NAME}"
InstallDirRegKey HKCU "${REG_UNINSTALL}" "InstallLocation"
!ifdef APP_ICON
  !define MUI_ICON "${STAGE}\${APP_ICON}"
  !define MUI_UNICON "${STAGE}\${APP_ICON}"
!endif
; One quiet step, as per-user desktop apps install: a progress window that closes itself, then the app opens.
AutoCloseWindow true
BrandingText "${PRODUCT} ${VERSION}"
ShowInstDetails nevershow
ShowUninstDetails nevershow

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "CompanyName" "${VENDOR}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2024-2026 ${VENDOR}"
VIAddVersionKey "FileDescription" "${PRODUCT} setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

!define MUI_PAGE_CUSTOMFUNCTION_SHOW MarqueeBar
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var FilesOnly
Var Update
Var Relaunch

!macro ReadFilesOnly
  StrCpy $FilesOnly 0
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/FILESONLY" $R1
  ${IfNot} ${Errors}
    StrCpy $FilesOnly 1
  ${EndIf}
!macroend

; Reads /<NAME>=1 from the command line into VAR (1 when given as 1, else 0); $R0 holds the parameters.
!macro ReadSwitch NAME VAR
  StrCpy ${VAR} 0
  ClearErrors
  ${GetOptions} $R0 "/${NAME}=" $R1
  ${IfNot} ${Errors}
  ${AndIf} $R1 == 1
    StrCpy ${VAR} 1
  ${EndIf}
!macroend

Function .onInit
  !insertmacro ReadFilesOnly
  ${GetParameters} $R0
  !insertmacro ReadSwitch UPDATE $Update
  !insertmacro ReadSwitch RELAUNCH $Relaunch
  ${If} $Update == 1
    ReadRegStr $R2 HKCU "${REG_UNINSTALL}" "InstallLocation"
    ${If} $R2 != ""
      StrCpy $INSTDIR $R2
    ${EndIf}
    Call WaitForApp
  ${EndIf}
FunctionEnd

; Writes update-result.json with "ok" $R5 (true or false) and "code" $R6, through a temporary file so the app never
; reads half of one.
Function WriteUpdateResult
  SetShellVarContext current
  CreateDirectory "${DATA_DIR}"
  ClearErrors
  FileOpen $R7 "${DATA_DIR}\${UPDATE_RESULT}.tmp" w
  ${If} ${Errors}
    Return
  ${EndIf}
  FileWrite $R7 '{"version": "${VERSION}", "ok": $R5, "code": $R6}$\n'
  FileClose $R7
  Delete "${DATA_DIR}\${UPDATE_RESULT}"
  Rename "${DATA_DIR}\${UPDATE_RESULT}.tmp" "${DATA_DIR}\${UPDATE_RESULT}"
FunctionEnd

; Waits for the app the updater started this installer from to exit. Windows refuses write access to a running
; executable, so opening harness.exe for append succeeds only once it has quit. Silent, it gives up after the bound
; having changed nothing; a person running it is asked to close the app and retry.
Function WaitForApp
  ${IfNot} ${FileExists} "$INSTDIR\${EXE}"
    Return
  ${EndIf}
  StrCpy $R3 0
  ${Do}
    ClearErrors
    FileOpen $R4 "$INSTDIR\${EXE}" a
    ${IfNot} ${Errors}
      FileClose $R4
      Return
    ${EndIf}
    IntOp $R3 $R3 + 1
    ${If} $R3 >= ${WAIT_TRIES}
      ${If} ${Silent}
        ${Break}
      ${EndIf}
      ${IfNot} ${Cmd} `MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${PRODUCT} is still running. Close it, then choose Retry." IDRETRY`
        ${Break}
      ${EndIf}
      StrCpy $R3 0
    ${EndIf}
    Sleep 500
  ${Loop}
  StrCpy $R5 false
  StrCpy $R6 ${CODE_LOCKED}
  Call WriteUpdateResult
  SetErrorLevel ${CODE_LOCKED}
  Quit
FunctionEnd

Function .onInstFailed
  ${If} $Update == 1
    StrCpy $R5 false
    StrCpy $R6 ${CODE_FAILED}
    Call WriteUpdateResult
  ${EndIf}
FunctionEnd

; The install page's progress bar (control 1004 of the inner dialog) takes the marquee style (PBS_MARQUEE, 0x08) and
; is set moving (PBM_SETMARQUEE, 0x040A, one step each 30 ms); the positions NSIS goes on sending it are ignored.
Function MarqueeBar
  FindWindow $R0 "#32770" "" $HWNDPARENT
  GetDlgItem $R1 $R0 1004
  System::Call 'user32::GetWindowLong(p R1, i -16) i .R2'
  IntOp $R2 $R2 | 0x08
  System::Call 'user32::SetWindowLong(p R1, i -16, i R2)'
  SendMessage $R1 0x040A 1 30
FunctionEnd

; A person who ran the installer sees the app open when it finishes, and so does an update asked to relaunch; any
; other silent or files-only install starts nothing.
Function .onInstSuccess
  ${If} $FilesOnly == 1
    Return
  ${EndIf}
  ${If} $Update == 1
    StrCpy $R5 true
    StrCpy $R6 0
    Call WriteUpdateResult
  ${EndIf}
  ${If} $Relaunch == 1
  ${OrIfNot} ${Silent}
    SetOutPath "$PROFILE"
    Exec '"$INSTDIR\${EXE}"'
  ${EndIf}
FunctionEnd

Function un.onInit
  !insertmacro ReadFilesOnly
FunctionEnd

Section "Install"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${STAGE}\${EXE}"
  !ifdef APP_ICON
    File "${STAGE}\${APP_ICON}"
  !endif
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ${If} $FilesOnly == 1
    Return
  ${EndIf}

  ; The shortcut starts the app in the user's profile directory, so a first session opens somewhere familiar.
  SetOutPath "$PROFILE"
  CreateShortcut "${SHORTCUT}" "$INSTDIR\${EXE}" "" "${SHORTCUT_ICON}" 0

  ; <scheme>:// links (sign-in callbacks, deep links) open this install. Each channel has its own scheme, so this
  ; never takes over another build's links.
  WriteRegStr HKCU "${REG_SCHEME}" "" "URL:${PRODUCT}"
  WriteRegStr HKCU "${REG_SCHEME}" "URL Protocol" ""
  WriteRegStr HKCU "${REG_SCHEME}\DefaultIcon" "" "$INSTDIR\${EXE},0"
  WriteRegStr HKCU "${REG_SCHEME}\shell\open\command" "" '${SCHEME_COMMAND}'

  ; Name and icon Windows shows on the app's notifications.
  WriteRegStr HKCU "${REG_AUMID}" "DisplayName" "${PRODUCT}"
  !ifdef APP_ICON
    WriteRegStr HKCU "${REG_AUMID}" "IconUri" "$INSTDIR\${APP_ICON}"
  !endif

  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "Publisher" "${VENDOR}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayIcon" "$INSTDIR\${EXE},0"
  WriteRegStr HKCU "${REG_UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REG_UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${REG_UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $R0 $R1 $R2
  IntFmt $R0 "0x%08X" $R0
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "EstimatedSize" "$R0"
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$INSTDIR\${EXE}"
  !ifdef APP_ICON
    Delete "$INSTDIR\${APP_ICON}"
  !endif
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  ${If} $FilesOnly == 1
    Return
  ${EndIf}

  Delete "${SHORTCUT}"

  ; Only a scheme registration that still points at this install is removed.
  ReadRegStr $R0 HKCU "${REG_SCHEME}\shell\open\command" ""
  ${If} $R0 == '${SCHEME_COMMAND}'
    DeleteRegKey HKCU "${REG_SCHEME}"
  ${EndIf}
  DeleteRegKey HKCU "${REG_AUMID}"
  DeleteRegKey HKCU "${REG_UNINSTALL}"
SectionEnd
