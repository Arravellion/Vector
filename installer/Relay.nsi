Unicode true
RequestExecutionLevel user
!include "WinMessages.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\RelayClip"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define DATA "$LOCALAPPDATA\RelayClip"
Name "Relay"
Caption "Relay Setup"
BrandingText "Relay   /   Windows x64"
!ifndef NUMERIC_VERSION
 !define NUMERIC_VERSION "${VERSION}"
!endif
VIProductVersion "${NUMERIC_VERSION}.0"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "VFadhila97"
VIAddVersionKey "ProductName" "Relay"
VIAddVersionKey "FileDescription" "Relay Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 VFadhila97 (Relay)"
OutFile "..\release\Relay-Setup-${VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Relay"
SetCompressor /SOLID lzma
ManifestDPIAware true
ShowInstDetails nevershow
ShowUninstDetails nevershow
Icon "..\assets\Relay.ico"
UninstallIcon "..\assets\Relay.ico"
LoadLanguageFile "${NSISDIR}\Contrib\Language files\English.nlf"
LoadLanguageFile "${NSISDIR}\Contrib\Language files\Indonesian.nlf"
Var Old
Var WinV
Var Login
Var DeskLink
Var Auto
Var Stage
Var Updating
Var Hidden
Var Purge
Var Choice
LangString stop ${LANG_ENGLISH} "Close Relay to continue? Unpinned history will be lost."
LangString stop ${LANG_INDONESIAN} "Tutup Relay untuk melanjutkan? Riwayat tanpa pin akan hilang."
LangString failed ${LANG_ENGLISH} "Setup could not replace files."
LangString failed ${LANG_INDONESIAN} "Berkas gagal diganti."
!macro Wizard mode
 InitPluginsDir
 SetOutPath "$PLUGINSDIR"
 File "..\dist\Wizard.exe"
 ClearErrors
 ExecWait '"$PLUGINSDIR\Wizard.exe" "$EXEPATH" "$Old" "${VERSION}" "$Choice" "${mode}" "$INSTDIR\Relay.exe"' $0
 IfErrors 0 +3
 SetErrorLevel 1
 Quit
!macroend
!macro CheckRelay
 FindWindow $0 "RelayClip.Panel.v1"
 ${If} $0 != 0
   MessageBox MB_YESNO|MB_ICONQUESTION "$(stop)" /SD IDNO IDYES close
   SetErrorLevel 2
   Abort
   close:
   SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=5000
   Sleep 300
   FindWindow $0 "RelayClip.Panel.v1"
   ${If} $0 != 0
     SetErrorLevel 2
     Abort
   ${EndIf}
 ${EndIf}
!macroend
Function .onInit
 ${IfNot} ${RunningX64}
   Abort
 ${EndIf}
 ${GetParameters} $0
 ${GetOptions} $0 "/RELAYUI=" $Choice
 ${GetOptions} $0 "/RELAYUPDATE=" $Updating
 ${GetOptions} $0 "/RELAYHIDDEN=" $Hidden
 ${If} $Updating == 1
   Sleep 1200
 ${EndIf}
 ReadRegStr $Old HKCU "${ARP}" "DisplayVersion"
 StrCpy $WinV 1
 StrCpy $Login 0
 StrCpy $DeskLink 0
 StrCpy $Auto 1
 ReadRegDWORD $1 HKCU "${ARP}" "DesktopShortcut"
 ${If} $1 == 1
 StrCpy $DeskLink 1
 ${EndIf}
 IfFileExists "${DATA}\updates.off" 0 +2
 StrCpy $Auto 0
 ReadRegStr $0 HKCU "${RUN}" "RelayClip"
 ${If} $0 != ""
   StrCpy $Login 1
 ${EndIf}
 ClearErrors
 FileOpen $0 "${DATA}\settings.dat" r
 ${IfNot} ${Errors}
   FileSeek $0 9 SET
   FileReadByte $0 $1
   FileClose $0
   ${If} $1 == 0
     StrCpy $WinV 0
   ${EndIf}
 ${EndIf}
 ${IfNot} ${Silent}
   IntOp $Choice $Login << 1
   IntOp $Choice $Choice | $WinV
   IntOp $1 $DeskLink << 2
   IntOp $Choice $Choice | $1
   IntOp $1 $Auto << 3
   IntOp $Choice $Choice | $1
   ReadRegStr $1 HKCU "${ARP}" "Language"
   ${If} $1 == ${LANG_INDONESIAN}
     IntOp $Choice $Choice | 16
   ${ElseIf} $1 == ""
   ${AndIf} $LANGUAGE == ${LANG_INDONESIAN}
     IntOp $Choice $Choice | 16
   ${EndIf}
   !insertmacro Wizard 0
   SetErrorLevel $0
   Quit
 ${EndIf}
 ${If} $Choice >= 32
   IntOp $WinV $Choice & 1
   IntOp $Login $Choice >> 1
   IntOp $Login $Login & 1
   IntOp $DeskLink $Choice >> 2
   IntOp $DeskLink $DeskLink & 1
   IntOp $Auto $Choice >> 3
   IntOp $Auto $Auto & 1
   IntOp $1 $Choice & 16
   StrCpy $LANGUAGE ${LANG_ENGLISH}
   ${If} $1 != 0
     StrCpy $LANGUAGE ${LANG_INDONESIAN}
   ${EndIf}
 ${EndIf}
FunctionEnd
Function un.onInit
 ReadRegStr $LANGUAGE HKCU "${ARP}" "Language"
 ${If} $LANGUAGE == ""
   StrCpy $LANGUAGE 1033
 ${EndIf}
 ${IfNot} ${Silent}
   StrCpy $Choice 0
   ${If} $LANGUAGE == ${LANG_INDONESIAN}
     StrCpy $Choice 16
   ${EndIf}
   !insertmacro Wizard 1
   ${If} $0 == 41
     StrCpy $Purge 1
   ${ElseIf} $0 != 40
     SetErrorLevel 2
     Quit
   ${EndIf}
   SetSilent silent
 ${EndIf}
FunctionEnd
!macro Swap file
 ClearErrors
 IfFileExists "$INSTDIR\${file}" 0 +3
 Rename "$INSTDIR\${file}" "$Stage\${file}.old"
 IfErrors failed
 Rename "$Stage\${file}" "$INSTDIR\${file}"
 IfErrors failed
!macroend
!macro Revert file
 IfFileExists "$Stage\${file}.old" restore${file} 0
 IfFileExists "$Stage\${file}" end${file} 0
 Delete "$INSTDIR\${file}"
 Goto end${file}
 restore${file}:
 Delete "$INSTDIR\${file}"
 Rename "$Stage\${file}.old" "$INSTDIR\${file}"
 end${file}:
!macroend
Section
 !insertmacro CheckRelay
 SetShellVarContext current
 CreateDirectory "$INSTDIR"
 SetOutPath "$INSTDIR"
 ClearErrors
 GetTempFileName $Stage "$INSTDIR"
 IfErrors early
 Delete "$Stage"
 CreateDirectory "$Stage"
 IfErrors early
 SetOutPath "$Stage"
 SetOverwrite on
 ClearErrors
 File "..\dist\Relay.exe"
 File "..\dist\LICENSE"
 File "..\dist\THIRD-PARTY-NOTICES.txt"
 File "..\dist\GUIDE.md"
 WriteUninstaller "$Stage\Uninstall.exe"
 IfErrors early
 SetOutPath "$INSTDIR"
 !insertmacro Swap Relay.exe
 !insertmacro Swap GUIDE.md
 !insertmacro Swap LICENSE
 !insertmacro Swap THIRD-PARTY-NOTICES.txt
 !insertmacro Swap Uninstall.exe
 ${If} $Updating == 1
 ${OrIf} $Choice >= 32
   ClearErrors
   ExecWait '"$INSTDIR\Relay.exe" --verify-install' $1
   IfErrors failed
   StrCmp $1 0 +2
   Goto failed
 ${EndIf}
 ${If} $Choice >= 32
   StrCpy $0 "en"
   ${If} $LANGUAGE == ${LANG_INDONESIAN}
     StrCpy $0 "id"
   ${EndIf}
   ClearErrors
   ExecWait '"$INSTDIR\Relay.exe" --configure --win=$WinV --login=$Login --auto=$Auto --lang=$0' $1
   IfErrors failed
   StrCmp $1 0 +2
   Goto failed
   WriteRegStr HKCU "${ARP}" "Language" "$LANGUAGE"
   ${If} $DeskLink == 1
     CreateShortcut "$DESKTOP\Relay.lnk" "$INSTDIR\Relay.exe"
     WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 1
   ${Else}
     ReadRegDWORD $0 HKCU "${ARP}" "DesktopShortcut"
     ${If} $0 == 1
       Delete "$DESKTOP\Relay.lnk"
       WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 0
     ${EndIf}
   ${EndIf}
 ${EndIf}
 CreateShortcut "$SMPROGRAMS\Relay.lnk" "$INSTDIR\Relay.exe"
 WriteRegStr HKCU "${ARP}" "Publisher" "VFadhila97"
 WriteRegStr HKCU "${ARP}" "DisplayName" "Relay"
 WriteRegStr HKCU "${ARP}" "DisplayVersion" "${VERSION}"
 WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\Relay.exe"
 WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
 WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 WriteRegDWORD HKCU "${ARP}" "NoModify" 1
 WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
 Delete "$Stage\*.old"
 RMDir "$Stage"
 ${If} $Updating == 1
   ${If} $Hidden == 1
     Exec '"$INSTDIR\Relay.exe" --background'
   ${Else}
     Exec '"$INSTDIR\Relay.exe"'
   ${EndIf}
 ${EndIf}
 Goto done
 failed:
 !insertmacro Revert Uninstall.exe
 !insertmacro Revert THIRD-PARTY-NOTICES.txt
 !insertmacro Revert LICENSE
 !insertmacro Revert GUIDE.md
 !insertmacro Revert Relay.exe
 early:
 SetOutPath "$INSTDIR"
 ${If} $Updating == 1
   IfFileExists "$INSTDIR\Relay.exe" 0 +2
   Exec '"$INSTDIR\Relay.exe" --background'
 ${EndIf}
 MessageBox MB_OK|MB_ICONSTOP "$(failed)" /SD IDOK
 SetErrorLevel 1
 Abort
 done:
SectionEnd
Section "Uninstall"
 !insertmacro CheckRelay
 SetShellVarContext current
 ReadRegStr $0 HKCU "${RUN}" "RelayClip"
 ${If} $0 == '"$INSTDIR\Relay.exe" --background'
   DeleteRegValue HKCU "${RUN}" "RelayClip"
 ${EndIf}
 ReadRegDWORD $1 HKCU "${ARP}" "DesktopShortcut"
 ${If} $1 == 1
   Delete "$DESKTOP\Relay.lnk"
 ${EndIf}
 DeleteRegKey HKCU "${ARP}"
 Delete "$SMPROGRAMS\Relay.lnk"
 Delete "$INSTDIR\Relay.exe"
 Delete "$INSTDIR\GUIDE.md"
 Delete "$INSTDIR\LICENSE"
 Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 ${If} $Purge == 1
   Delete "${DATA}\pins.bin"
   Delete "${DATA}\pins.backup"
   Delete "${DATA}\settings.dat"
   Delete "${DATA}\updates.off"
   Delete "${DATA}\exclude.txt"
   Delete "${DATA}\VideoCache\Relay-*"
   RMDir "${DATA}\VideoCache"
 ${EndIf}
 Delete "${DATA}\Relay-upgrade.exe"
 Delete "${DATA}\upgrade.bin"
 Delete "${DATA}\upgrade.ready"
 Delete "${DATA}\upgrade.tmp"
 Delete "${DATA}\upgrade.marker.tmp"
 Delete "${DATA}\updates.last"
 RMDir "${DATA}"
SectionEnd
