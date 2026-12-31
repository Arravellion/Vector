Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\RelayClip"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define DATA "$LOCALAPPDATA\RelayClip"
!define BG "141619"
!define FG "F3F4F3"
!define ACC "FFD633"
Name "Relay"
Caption "Relay   /   ${VERSION}   •   Windows x64"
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
!define MUI_ICON "..\assets\Relay.ico"
!define MUI_UNICON "..\assets\Relay.ico"
!define MUI_BGCOLOR "${BG}"
!define MUI_TEXTCOLOR "${FG}"
!define MUI_INSTFILESPAGE_COLORS "${ACC} ${BG}"
!define MUI_LANGDLL_ALLLANGUAGES
!define MUI_CUSTOMFUNCTION_GUIINIT Theme
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.Theme
!define MUI_PAGE_CUSTOMFUNCTION_SHOW Progress
Page custom Welcome
Page custom Preferences SaveOptions
!insertmacro MUI_PAGE_INSTFILES
Page custom Finish Launch
UninstPage custom un.Options un.Choose
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Indonesian"
!insertmacro MUI_RESERVEFILE_LANGDLL
Var Old
Var WinV
Var Login
Var DeskLink
Var Auto
Var A
Var B
Var C
Var D
Var Panel
Var Stage
Var Updating
Var Hidden
Var Purge
Var NextBtn
Var NormalFont
Var HeroFont
Var Logo
Var Image
!macro Loc name en id
 LangString ${name} ${LANG_ENGLISH} "${en}"
 LangString ${name} ${LANG_INDONESIAN} "${id}"
!macroend
!insertmacro Loc intro "Keep text, images and files within reach." "Teks, gambar, dan berkas dalam satu panel."
!insertmacro Loc intro2 "Install for this Windows account without administrator access." "Pasang untuk akun Windows ini tanpa akses administrator."
!insertmacro Loc keep "Your favorites and preferences stay on this device." "Favorit dan pengaturan tetap tersimpan di perangkat ini."
!insertmacro Loc options "Preferences" "Pengaturan"
!insertmacro Loc shortcut "Open Relay with Win + V" "Buka Relay dengan Win + V"
!insertmacro Loc login "Start at sign-in" "Jalankan saat masuk Windows"
!insertmacro Loc desk "Create a desktop shortcut" "Buat pintasan desktop"
!insertmacro Loc automatic "Update from GitHub when Relay restarts" "Perbarui dari GitHub saat Relay dibuka ulang"
!insertmacro Loc done "Relay is ready" "Relay siap digunakan"
!insertmacro Loc run "Launch Relay" "Buka Relay"
!insertmacro Loc update "Update" "Perbarui"
!insertmacro Loc install "Install" "Pasang"
!insertmacro Loc remove "Remove Relay" "Hapus Relay"
!insertmacro Loc clear "Also delete favorites, settings, backups and video cache" "Hapus juga favorit, pengaturan, cadangan, dan cache video"
!insertmacro Loc stop "Close Relay to continue? Unpinned history will be lost." "Tutup Relay untuk melanjutkan? Riwayat tanpa pin akan hilang."
!insertmacro Loc failed "Setup could not replace the files. Close Relay and try again." "Berkas gagal diganti. Tutup Relay lalu coba lagi."
!insertmacro Loc backup "Backup shortcut by default: Ctrl + Alt + V" "Pintasan cadangan bawaan: Ctrl + Alt + V"
!insertmacro Loc settings "F2   Settings      F3   Preview      F5   Diagnostics" "F2   Setelan      F3   Pratinjau      F5   Diagnostik"
!macro DrawTheme prefix
Function ${prefix}Theme
 SetCtlColors $HWNDPARENT ${FG} ${BG}
 CreateFont $NormalFont "Segoe UI Variable Text" 10 400
 CreateFont $HeroFont "Segoe UI Variable Display" 19 700
 GetDlgItem $NextBtn $HWNDPARENT 1
 !insertmacro Dark 1
 !insertmacro Dark 2
 !insertmacro Dark 3
 GetDlgItem $0 $HWNDPARENT 1028
 ShowWindow $0 0
 System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT,i 20,*i 1,i 4)'
FunctionEnd
!macroend
!macro Dark id
 GetDlgItem $0 $HWNDPARENT ${id}
 SetCtlColors $0 ${FG} 292D32
 System::Call 'uxtheme::SetWindowTheme(p r0,w "DarkMode_Explorer",p 0)'
!macroend
!insertmacro DrawTheme ""
!insertmacro DrawTheme "un."
!macro PanelStart
 nsDialogs::Create 1018
 Pop $Panel
 SetCtlColors $Panel ${FG} ${BG}
 ${NSD_CreateLabel} 0 0 100% 2u ""
 Pop $0
 SetCtlColors $0 ${ACC} ${ACC}
!macroend
!macro Label pos y width h text fg font
 ${NSD_CreateLabel} ${pos} ${y} ${width} ${h} "${text}"
 Pop $0
 SetCtlColors $0 ${fg} ${BG}
 SendMessage $0 ${WM_SETFONT} ${font} 1
!macroend
!macro Box hwnd y label val
 ${NSD_CreateCheckbox} 8u ${y} 282u 16u "${label}"
 Pop ${hwnd}
 System::Call 'uxtheme::SetWindowTheme(p ${hwnd},w " ",w " ")'
 SetCtlColors ${hwnd} ${FG} ${BG}
 SendMessage ${hwnd} ${WM_SETFONT} $NormalFont 1
 ${NSD_SetState} ${hwnd} ${val}
!macroend
Function Welcome
 !insertmacro PanelStart
 ${NSD_CreateIcon} 8u 14u 30u 30u ""
 Pop $Logo
 ${NSD_SetIconFromInstaller} $Logo $Image
 !insertmacro Label 44u 12u 245u 27u "Relay" ${FG} $HeroFont
 !insertmacro Label 44u 41u 245u 17u "v${VERSION}   /   x64    $Old" ${ACC} $NormalFont
 !insertmacro Label 8u 65u 282u 18u "$(intro)" ${FG} $NormalFont
 !insertmacro Label 8u 86u 282u 28u "$(intro2)" B9C0C9 $NormalFont
 !insertmacro Label 8u 116u 282u 22u "$(keep)" B9C0C9 $NormalFont
 nsDialogs::Show
 ${NSD_FreeIcon} $Image
FunctionEnd
Function Preferences
 !insertmacro PanelStart
 !insertmacro Label 8u 7u 282u 27u "$(options)" ${FG} $HeroFont
 !insertmacro Box $A 38u "$(shortcut)" $WinV
 !insertmacro Box $B 60u "$(login)" $Login
 !insertmacro Box $C 82u "$(desk)" $DeskLink
 !insertmacro Box $D 104u "$(automatic)" $Auto
 !insertmacro Label 8u 125u 282u 15u "$(backup)" ${ACC} $NormalFont
 ${If} $Old == ""
   SendMessage $NextBtn ${WM_SETTEXT} 0 "STR:$(install)"
 ${Else}
   SendMessage $NextBtn ${WM_SETTEXT} 0 "STR:$(update)"
 ${EndIf}
 nsDialogs::Show
FunctionEnd
Function SaveOptions
 ${NSD_GetState} $A $WinV
 ${NSD_GetState} $B $Login
 ${NSD_GetState} $C $DeskLink
 ${NSD_GetState} $D $Auto
FunctionEnd
Function Progress
 FindWindow $0 "#32770" "" $HWNDPARENT
 GetDlgItem $1 $0 1004
 System::Call 'uxtheme::SetWindowTheme(p r1,w " ",w " ")'
 SendMessage $1 0x0409 0 0x0033D6FF
 SendMessage $1 0x2001 0 0x00322D29
FunctionEnd
Function Finish
 !insertmacro PanelStart
 !insertmacro Label 8u 9u 285u 28u "$(done)" ${FG} $HeroFont
 !insertmacro Label 8u 42u 285u 22u "$INSTDIR" ${ACC} $NormalFont
 !insertmacro Label 8u 68u 285u 18u "$(settings)" ${FG} $NormalFont
 !insertmacro Label 8u 90u 285u 18u "$(backup)" B9C0C9 $NormalFont
 !insertmacro Box $A 116u "$(run)" 1
 nsDialogs::Show
FunctionEnd
Function Launch
 ${NSD_GetState} $A $0
 ${If} $0 == 1
   Exec '"$INSTDIR\Relay.exe"'
 ${EndIf}
FunctionEnd
Function un.Options
 !insertmacro PanelStart
 !insertmacro Label 8u 12u 280u 28u "$(remove)" ${FG} $HeroFont
 !insertmacro Label 8u 50u 280u 30u "$INSTDIR" ${ACC} $NormalFont
 !insertmacro Box $A 98u "$(clear)" 0
 nsDialogs::Show
FunctionEnd
Function un.Choose
 ${NSD_GetState} $A $Purge
FunctionEnd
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
   !insertmacro MUI_LANGDLL_DISPLAY
 ${EndIf}
FunctionEnd
Function un.onInit
 ReadRegStr $LANGUAGE HKCU "${ARP}" "Language"
 ${If} $LANGUAGE == ""
   StrCpy $LANGUAGE 1033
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
 ${IfNot} ${Silent}
   StrCpy $0 "en"
   ${If} $LANGUAGE == ${LANG_INDONESIAN}
     StrCpy $0 "id"
   ${EndIf}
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
 Delete "${DATA}\updates.last"
 RMDir "${DATA}"
SectionEnd
