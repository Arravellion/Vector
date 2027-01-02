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
Name "VECTOR"
Caption "VECTOR Setup"
BrandingText "VECTOR   /   Windows x64"
!ifndef NUMERIC_VERSION
 !define NUMERIC_VERSION "${VERSION}"
!endif
VIProductVersion "${NUMERIC_VERSION}.0"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "Arravellion"
VIAddVersionKey "ProductName" "VECTOR"
VIAddVersionKey "FileDescription" "VECTOR Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026-2027 VFadhila97 (VECTOR)"
OutFile "..\release\Vector-Setup-${VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Vector"
SetCompressor /SOLID lzma
ManifestDPIAware true
ShowInstDetails nevershow
ShowUninstDetails nevershow
Icon "..\assets\Vector.ico"
UninstallIcon "..\assets\Vector.ico"
LoadLanguageFile "${NSISDIR}\Contrib\Language files\English.nlf"
LoadLanguageFile "${NSISDIR}\Contrib\Language files\Indonesian.nlf"
Var Old
Var Migrate
Var LegacyDesktop
!define LEGACY "$LOCALAPPDATA\Programs\Relay"
Var WinV
Var Login
Var DeskLink
Var Auto
Var Stage
Var Updating
Var Hidden
Var Purge
Var Choice
LangString stop ${LANG_ENGLISH} "Close VECTOR to continue? Unsaved items may be lost."
LangString stop ${LANG_INDONESIAN} "Tutup VECTOR untuk melanjutkan? Riwayat yang belum disimpan bisa hilang."
LangString failed ${LANG_ENGLISH} "Setup could not replace files."
LangString failed ${LANG_INDONESIAN} "Berkas gagal diganti."
!macro Wizard mode
 InitPluginsDir
 SetOutPath "$PLUGINSDIR"
 File "..\dist\Wizard.exe"
 ClearErrors
 ExecWait '"$PLUGINSDIR\Wizard.exe" "$EXEPATH" "$Old" "${VERSION}" "$Choice" "${mode}" "$INSTDIR\Vector.exe"' $0
 IfErrors 0 +3
 SetErrorLevel 1
 Quit
!macroend
!macro SetupStep step
 ${If} $Choice >= 32
   Push $0
   FindWindow $0 "Vector.Setup.Window"
   ${If} $0 != 0
     SendMessage $0 0x8025 ${step} 0 /TIMEOUT=300
   ${EndIf}
   Pop $0
 ${EndIf}
!macroend
!macro CheckVECTOR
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
 ReadRegStr $1 HKCU "${ARP}" "InstallLocation"
 ReadRegStr $2 HKCU "${ARP}" "DisplayName"
 ${If} $1 == "${LEGACY}"
 ${AndIf} $2 == "Relay"
 ${AndIf} ${FileExists} "${LEGACY}\Relay.exe"
   StrCpy $Migrate 1
   ReadRegDWORD $LegacyDesktop HKCU "${ARP}" "DesktopShortcut"
 ${EndIf}
 ${If} ${FileExists} "$INSTDIR\Vector.exe"
 ${AndIf} $1 != "$INSTDIR"
   MessageBox MB_ICONSTOP|MB_OK "Vector.exe already exists in this folder." /SD IDOK
   SetErrorLevel 3
   Abort
 ${EndIf}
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
 ClearErrors
 Rename "$Stage\${file}.old" "$INSTDIR\${file}"
 IfErrors 0 end${file}
 CopyFiles /SILENT "$Stage\${file}.old" "$INSTDIR\${file}"
 end${file}:
!macroend
Section
 !insertmacro CheckVECTOR
 SetShellVarContext current
 CreateDirectory "$INSTDIR"
 SetOutPath "$INSTDIR"
 ClearErrors
 GetTempFileName $Stage "$INSTDIR"
 IfErrors early
 Delete "$Stage"
 CreateDirectory "$Stage"
 IfErrors early
 !insertmacro SetupStep 1
 SetOutPath "$Stage"
 SetOverwrite on
 ClearErrors
 File "..\dist\Vector.exe"
 File "..\dist\LICENSE"
 File "..\dist\THIRD-PARTY-NOTICES.txt"
 File "..\dist\GUIDE.md"
 WriteUninstaller "$Stage\Uninstall.exe"
 IfErrors early
 SetOutPath "$INSTDIR"
 !insertmacro Swap Vector.exe
 !insertmacro Swap GUIDE.md
 !insertmacro Swap LICENSE
 !insertmacro Swap THIRD-PARTY-NOTICES.txt
 !insertmacro Swap Uninstall.exe
 !insertmacro SetupStep 2
 ${If} $Updating == 1
 ${OrIf} $Choice >= 32
 ${OrIf} $Migrate == 1
   ClearErrors
   ExecWait '"$INSTDIR\Vector.exe" --verify-install' $1
   IfErrors failed
   StrCmp $1 0 +2
   Goto failed
 ${EndIf}
 ${If} $Choice >= 32
   !insertmacro SetupStep 3
   StrCpy $0 "en"
   ${If} $LANGUAGE == ${LANG_INDONESIAN}
     StrCpy $0 "id"
   ${EndIf}
   ClearErrors
   ExecWait '"$INSTDIR\Vector.exe" --configure --win=$WinV --login=$Login --auto=$Auto --lang=$0' $1
   IfErrors failed
   StrCmp $1 0 +2
   Goto failed
   WriteRegStr HKCU "${ARP}" "Language" "$LANGUAGE"
   ${If} $DeskLink == 1
     CreateShortcut "$DESKTOP\Vector.lnk" "$INSTDIR\Vector.exe"
     WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 1
   ${Else}
     ReadRegDWORD $0 HKCU "${ARP}" "DesktopShortcut"
     ${If} $0 == 1
       Delete "$DESKTOP\Vector.lnk"
       WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 0
     ${EndIf}
   ${EndIf}
 ${EndIf}
 ${If} $Migrate == 1
   ${If} ${Silent}
   ${AndIf} $Choice < 32
     ReadRegStr $0 HKCU "${RUN}" "RelayClip"
     ${If} $0 == '"${LEGACY}\Relay.exe" --background'
       WriteRegStr HKCU "${RUN}" "RelayClip" '"$INSTDIR\Vector.exe" --background'
     ${EndIf}
     ${If} $LegacyDesktop == 1
       CreateShortcut "$DESKTOP\Vector.lnk" "$INSTDIR\Vector.exe"
     ${EndIf}
   ${EndIf}
 ${EndIf}
 CreateShortcut "$SMPROGRAMS\Vector.lnk" "$INSTDIR\Vector.exe"
 WriteRegStr HKCU "${ARP}" "Publisher" "Arravellion"
 WriteRegStr HKCU "${ARP}" "DisplayName" "VECTOR"
 WriteRegStr HKCU "${ARP}" "DisplayVersion" "${VERSION}"
 WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\Vector.exe"
 WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
 WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 WriteRegDWORD HKCU "${ARP}" "NoModify" 1
 WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
 ; Retire the previous per-user package only after committing the new files.
 ${If} $Migrate == 1
   Delete "$SMPROGRAMS\Relay.lnk"
   ${If} $LegacyDesktop == 1
     Delete "$DESKTOP\Relay.lnk"
   ${EndIf}
   Delete "${LEGACY}\Relay.exe"
   Delete "${LEGACY}\Uninstall.exe"
   Delete "${LEGACY}\GUIDE.md"
   Delete "${LEGACY}\LICENSE"
   Delete "${LEGACY}\THIRD-PARTY-NOTICES.txt"
   RMDir "${LEGACY}"
 ${EndIf}
 Delete "$Stage\*.old"
 RMDir "$Stage"
 ${If} $Updating == 1
   ${If} $Hidden == 1
     Exec '"$INSTDIR\Vector.exe" --background'
   ${Else}
     Exec '"$INSTDIR\Vector.exe"'
   ${EndIf}
 ${EndIf}
 Goto done
 failed:
 !insertmacro Revert Uninstall.exe
 !insertmacro Revert THIRD-PARTY-NOTICES.txt
 !insertmacro Revert LICENSE
 !insertmacro Revert GUIDE.md
 !insertmacro Revert Vector.exe
 early:
 SetOutPath "$INSTDIR"
 ${If} $Updating == 1
   IfFileExists "$INSTDIR\Vector.exe" 0 +2
   Exec '"$INSTDIR\Vector.exe" --background'
 ${EndIf}
 MessageBox MB_OK|MB_ICONSTOP "$(failed)" /SD IDOK
 SetErrorLevel 1
 Abort
 done:
SectionEnd
Section "Uninstall"
 !insertmacro CheckVECTOR
 SetShellVarContext current
 ReadRegStr $0 HKCU "${RUN}" "RelayClip"
 ${If} $0 == '"$INSTDIR\Vector.exe" --background'
   DeleteRegValue HKCU "${RUN}" "RelayClip"
 ${EndIf}
 ReadRegDWORD $1 HKCU "${ARP}" "DesktopShortcut"
 ${If} $1 == 1
   Delete "$DESKTOP\Vector.lnk"
 ${EndIf}
 DeleteRegKey HKCU "${ARP}"
 Delete "$SMPROGRAMS\Vector.lnk"
 Delete "$INSTDIR\Vector.exe"
 Delete "$INSTDIR\GUIDE.md"
 Delete "$INSTDIR\LICENSE"
 Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 ${If} $Purge == 1
   Delete "${DATA}\history.bin"
   Delete "${DATA}\history.part"
   Delete "${DATA}\pins.bin"
   Delete "${DATA}\pins.backup"
   Delete "${DATA}\settings.dat"
   Delete "${DATA}\updates.off"
   Delete "${DATA}\updates.last"
   Delete "${DATA}\updates.cancel"
   Delete "${DATA}\updates.skip"
   Delete "${DATA}\panel.pending"
   Delete "${DATA}\filters.pending"
   Delete "${DATA}\exclude.pending"
   Delete "${DATA}\panel.json"
   Delete "${DATA}\filters.bin"
   Delete "${DATA}\defer.update"
   Delete "${DATA}\quick.on"
   Delete "${DATA}\exclude.txt"
   Delete "${DATA}\VideoCache\Vector-*"
   Delete "${DATA}\VideoCache\Relay-*"
   RMDir "${DATA}\VideoCache"
 ${EndIf}
 Delete "${DATA}\Vector-upgrade.exe"
 Delete "${DATA}\Relay-upgrade.exe"
 Delete "${DATA}\upgrade.bin"
 Delete "${DATA}\upgrade.ready"
 Delete "${DATA}\upgrade.tmp"
 Delete "${DATA}\upgrade.marker.tmp"
 Delete "${DATA}\updates.last"
 RMDir "${DATA}"
SectionEnd
