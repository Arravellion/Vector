Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\RelayClip"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
Name "Relay"
OutFile "..\release\Relay-Setup-${VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Relay"
SetCompressor /SOLID lzma
ManifestDPIAware true
!define MUI_ICON "..\assets\Relay.ico"
!define MUI_UNICON "..\assets\Relay.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Install Relay ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Install Relay for your Windows account in $INSTDIR. Open Relay from Start after installation. Your pins and preferences stay in $LOCALAPPDATA\RelayClip."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Relay.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

!macro CheckRelay
  FindWindow $0 "RelayClip.Panel.v1"
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "Close Relay first (F2 > About > Quit Relay / Tentang > Keluar dari Relay). Only pinned items survive exit." /SD IDOK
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
