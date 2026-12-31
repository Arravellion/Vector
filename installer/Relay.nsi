Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\RelayClip"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
Name "Relay"
Caption "Relay  /  ${VERSION}  •  Windows x64"
BrandingText "Relay   /   Clipboard history"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Relay"
VIAddVersionKey "FileDescription" "Relay Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Relay contributors · MIT"
ShowInstDetails nevershow
ShowUninstDetails nevershow
OutFile "..\release\Relay-Setup-${VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Relay"
SetCompressor /SOLID lzma
ManifestDPIAware true
!define MUI_ICON "..\assets\Relay.ico"
!define MUI_UNICON "..\assets\Relay.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\assets\Setup.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH FitControl
!define MUI_BGCOLOR "141619"
!define MUI_TEXTCOLOR "F3F4F3"
!define MUI_INSTFILESPAGE_COLORS "FFD633 141619"
!define MUI_WELCOMEPAGE_TITLE "Relay  ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Clipboard history for this Windows account.$\r$\n$\r$\nCopy text or screenshots. Use Win + V or the backup shortcut to open Relay.$\r$\n$\r$\nSetup keeps your favorites and preferences.$\r$\n$\r$\n$INSTDIR"
!define MUI_WELCOMEPAGE_NEXTBUTTON "Install"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Relay is ready"
!define MUI_FINISHPAGE_TEXT "Try Win + V. If Windows handles it in an elevated app, use your backup shortcut (default Ctrl + Alt + V).$\r$\n$\r$\nF2   Settings$\r$\nF5   Diagnostics$\r$\nF6   Reconnect Win + V"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Relay.exe"
!define MUI_FINISHPAGE_RUN_FUNCTION LaunchRelay
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Also start Relay at sign-in"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION NoAction
!define MUI_FINISHPAGE_RUN_TEXT "Launch Relay and enable Win + V"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function LaunchRelay
  SendMessage $mui.FinishPage.ShowReadme ${BM_GETCHECK} 0 0 $1
  ${If} $1 == ${BST_CHECKED}
    Exec '"$INSTDIR\Relay.exe" --replace-win-v --enable-startup'
  ${Else}
    Exec '"$INSTDIR\Relay.exe" --replace-win-v'
  ${EndIf}
FunctionEnd

Function NoAction
FunctionEnd

!macro CheckRelay
  check_running:
  FindWindow $0 "RelayClip.Panel.v1"
  ${If} $0 != 0
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Quit Relay first using F2 > About > Quit Relay. Only favorites survive exit. Then select Retry." /SD IDCANCEL IDRETRY check_running
    SetErrorLevel 2
    Abort
  ${EndIf}
!macroend

Function .onInit
  ${IfNot} ${RunningX64}
    Abort
  ${EndIf}
  !insertmacro CheckRelay
FunctionEnd

Function un.onInit
  !insertmacro CheckRelay
FunctionEnd

Section
  !insertmacro CheckRelay
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\dist\Relay.exe"
  File "..\dist\LICENSE"
  File "..\dist\GUIDE.md"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Relay.lnk" "$INSTDIR\Relay.exe"
  WriteRegStr HKCU "${ARP}" "DisplayName" "Relay"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\Relay.exe"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  ReadRegStr $0 HKCU "${RUN}" "RelayClip"
  ${If} $0 != ""
    WriteRegStr HKCU "${RUN}" "RelayClip" '"$INSTDIR\Relay.exe" --background'
  ${EndIf}
SectionEnd

Section "Uninstall"
  !insertmacro CheckRelay
  SetShellVarContext current
  ReadRegStr $0 HKCU "${RUN}" "RelayClip"
  ${If} $0 == '"$INSTDIR\Relay.exe" --background'
    DeleteRegValue HKCU "${RUN}" "RelayClip"
  ${EndIf}
  DeleteRegKey HKCU "${ARP}"
  Delete "$SMPROGRAMS\Relay.lnk"
  Delete "$INSTDIR\Relay.exe"
  Delete "$INSTDIR\GUIDE.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
