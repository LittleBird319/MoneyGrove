; Money Grove installer (5.0 and later: the Rust Money Grove, which replaces the C# one in the same place).
; Installs just for the current user (no administrator prompt) into AppData\Local\Programs\Money Grove.
; Never touches budget files, backups or settings, on install, update or uninstall.
; Quiet update mode, used by Money Grove's updater:  "Money Grove Setup x.exe" /S /UPDATE
;   waits for Money Grove to close, installs, and opens Money Grove again.

Unicode true
!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef BUILD
  !define BUILD "../build"
!endif
!ifndef OUTDIR
  !define OUTDIR "."
!endif

!define APP "Money Grove"
!define EXE "Money Grove.exe"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoneyGrove"

Name "${APP}"
OutFile "${OUTDIR}/Money Grove Setup ${VERSION}.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${APP}"
InstallDirRegKey HKCU "Software\${APP}" "InstallDir"
SetCompressor /SOLID lzma
BrandingText "${APP} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "${APP} installer"
VIAddVersionKey "LegalCopyright" "${APP}"

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

Var IsUpdate

!define MUI_ABORTWARNING
!define MUI_ABORTWARNING_TEXT "Stop installing Money Grove? Nothing has been changed yet."

!define MUI_WELCOMEPAGE_TITLE "Welcome to Money Grove ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Grow your own way.$\r$\n$\r$\nThis installs Money Grove for you on this computer. It doesn't need administrator permission.$\r$\n$\r$\nYour budget files stay wherever you keep them. Installing, updating or uninstalling Money Grove never changes them.$\r$\n$\r$\nPress Next to continue."
!insertmacro MUI_PAGE_WELCOME

!define MUI_DIRECTORYPAGE_TEXT_TOP "Money Grove will be installed in this folder. The suggested folder is fine for most people. This is only where the program goes; your budgets are kept separately."
!insertmacro MUI_PAGE_DIRECTORY

!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_TITLE "Money Grove is installed"
!define MUI_FINISHPAGE_TEXT "Money Grove is in your Start menu. To remove it later, use Installed apps in Windows Settings; your budgets are kept."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Open Money Grove now"
!define MUI_FINISHPAGE_SHOWREADME ""
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Add a Money Grove shortcut on the desktop"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION MakeDesktopShortcut
!insertmacro MUI_PAGE_FINISH

!define MUI_UNCONFIRMPAGE_TEXT_TOP "This removes the Money Grove program and its shortcuts. Your budgets, backups and settings are not removed."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function .onInit
  StrCpy $IsUpdate "0"
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/UPDATE" $R1
  ${IfNot} ${Errors}
    StrCpy $IsUpdate "1"
  ${EndIf}
  ; An update installs where Money Grove already is.
  ReadRegStr $R2 HKCU "Software\${APP}" "InstallDir"
  ${If} $R2 != ""
    StrCpy $INSTDIR $R2
  ${EndIf}
FunctionEnd

; Waits until Money Grove is closed, so its program file can be replaced.
Function WaitForAppToClose
  IfFileExists "$INSTDIR\${EXE}" 0 done
  StrCpy $R5 0
  loop:
    ClearErrors
    FileOpen $R4 "$INSTDIR\${EXE}" a
    ${IfNot} ${Errors}
      FileClose $R4
      Goto done
    ${EndIf}
    ${If} $IsUpdate == "1"
      IntOp $R5 $R5 + 1
      ${If} $R5 > 60
        Abort
      ${EndIf}
      Sleep 500
      Goto loop
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONINFORMATION "Money Grove is open. Please close it, then choose Retry." IDRETRY loop
    Abort
  done:
FunctionEnd

Section "Money Grove" Main
  SectionIn RO
  Call WaitForAppToClose
  SetOutPath "$INSTDIR"
  File "${BUILD}/${EXE}"
  ; The C# Money Grove's settings file for its program, which the Rust Money Grove doesn't use.
  Delete "$INSTDIR\${EXE}.config"
  File "${BUILD}/README.txt"
  File "${BUILD}/Money Grove Help.html"
  WriteUninstaller "$INSTDIR\Uninstall Money Grove.exe"

  CreateShortCut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0 SW_SHOWNORMAL "" "Grow your own way."

  WriteRegStr HKCU "Software\${APP}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTKEY}" "Publisher" "${APP}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "UninstallString" '"$INSTDIR\Uninstall Money Grove.exe"'
  WriteRegStr HKCU "${UNINSTKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall Money Grove.exe" /S'
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $R0 $R1 $R2
  IntFmt $R0 "0x%08X" $R0
  WriteRegDWORD HKCU "${UNINSTKEY}" "EstimatedSize" "$R0"
SectionEnd

Function MakeDesktopShortcut
  CreateShortCut "$DESKTOP\${APP}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0 SW_SHOWNORMAL "" "Grow your own way."
FunctionEnd

Function .onInstSuccess
  ; After a quiet update, open Money Grove again.
  ${If} $IsUpdate == "1"
    Exec '"$INSTDIR\${EXE}"'
  ${EndIf}
FunctionEnd

Section "Uninstall"
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\${EXE}.config"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\Money Grove Help.html"
  Delete "$INSTDIR\Uninstall Money Grove.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$DESKTOP\${APP}.lnk"
  DeleteRegKey HKCU "${UNINSTKEY}"
  DeleteRegKey HKCU "Software\${APP}"
SectionEnd
