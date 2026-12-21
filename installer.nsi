Unicode true
!include "MUI2.nsh"

!ifndef VERSION
	!define VERSION "0.0.0"
!endif

!define APPNAME "RustyLauncher"
!define EXE "rustylauncher.exe"
!define SRC "target/x86_64-pc-windows-msvc/release/${EXE}"
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}"

Name "${APPNAME}"
OutFile "dist/${APPNAME}-${VERSION}-windows-msvc-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\${APPNAME}"
InstallDirRegKey HKCU "Software\${APPNAME}" "InstallDir"
RequestExecutionLevel user

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

Section "Install" SecMain
	SetOutPath "$INSTDIR"
	File "${SRC}"
	WriteUninstaller "$INSTDIR\uninstall.exe"

	WriteRegStr HKCU "Software\${APPNAME}" "InstallDir" "$INSTDIR"
  	WriteRegStr HKCU "${UNINST}" "DisplayName" "${APPNAME}"
  	WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
 	WriteRegStr HKCU "${UNINST}" "Publisher" "RustyLauncher"
  	WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\${EXE}"
  	WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\uninstall.exe"'
 	WriteRegDWORD HKCU "${UNINST}" "NoModify" 1
  	WriteRegDWORD HKCU "${UNINST}" "NoRepair" 1
SectionEnd

Section "Start menu shortcut" SecStart
	CreateShortcut "$SMPROGRAMS\${APPNAME}.lnk" "$INSTDIR\${EXE}"
SectionEnd

Section /o "Desktop shortcut" SecDesktop
	CreateShortcut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\${EXE}"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
	!insertmacro MUI_DESCRIPTION_TEXT ${SecMain} "${APPNAME}"
	!insertmacro MUI_DESCRIPTION_TEXT ${SecStart} "Start menu shortcut"
	!insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Desktop shortcut"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
	Delete "$INSTDIR\${EXE}"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
    Delete "$SMPROGRAMS\${APPNAME}.lnk"
    Delete "$DESKTOP\${APPNAME}.lnk"
    DeleteRegKey HKCU "${UNINST}"
    DeleteRegKey HKCU "Software\${APPNAME}"
SectionEnd
