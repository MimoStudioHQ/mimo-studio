Unicode true
ManifestDPIAware true

!include "MUI2.nsh"

!ifndef PRODUCT_VERSION
  !define PRODUCT_VERSION "0.0.0"
!endif

!ifndef VI_PRODUCT_VERSION
  !define VI_PRODUCT_VERSION "0.0.0.0"
!endif

!ifndef SOURCE_DIR
  !define SOURCE_DIR "target\nsis\app"
!endif

!ifndef OUT_FILE
  !define OUT_FILE "target\nsis\mimo-studio-setup.exe"
!endif

!ifndef ICON_FILE
  !define ICON_FILE "assets\icons\mimo-studio.ico"
!endif

!define APP_NAME "Mimo Studio"
!define COMPANY_NAME "mimo-studio"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mimo Studio"
!define APP_PATH_KEY "Software\Microsoft\Windows\CurrentVersion\App Paths\Mimo Studio.exe"

Name "${APP_NAME}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Mimo Studio"
InstallDirRegKey HKCU "Software\Mimo Studio" "InstallDir"
RequestExecutionLevel user

VIProductVersion "${VI_PRODUCT_VERSION}"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${COMPANY_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} installer"
VIAddVersionKey "FileVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "ProductVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright 2026 ${COMPANY_NAME}"

!define MUI_ICON "${ICON_FILE}"
!define MUI_UNICON "${ICON_FILE}"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Mimo Studio" SecMain
  SetShellVarContext current
  SetOutPath "$INSTDIR"

  File /r "${SOURCE_DIR}\*.*"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  WriteRegStr HKCU "Software\Mimo Studio" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${COMPANY_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\assets\icons\mimo-studio.ico"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegStr HKCU "${APP_PATH_KEY}" "" "$INSTDIR\Mimo Studio.exe"
  WriteRegStr HKCU "${APP_PATH_KEY}" "Path" "$INSTDIR"

  CreateDirectory "$SMPROGRAMS\Mimo Studio"
  CreateShortcut "$SMPROGRAMS\Mimo Studio.lnk" "$INSTDIR\Mimo Studio.exe" "" "$INSTDIR\assets\icons\mimo-studio.ico"
  CreateShortcut "$SMPROGRAMS\Mimo Studio\Mimo Studio.lnk" "$INSTDIR\Mimo Studio.exe" "" "$INSTDIR\assets\icons\mimo-studio.ico"
  CreateShortcut "$DESKTOP\Mimo Studio.lnk" "$INSTDIR\Mimo Studio.exe" "" "$INSTDIR\assets\icons\mimo-studio.ico"
SectionEnd

Section "Uninstall"
  SetShellVarContext current

  Delete "$DESKTOP\Mimo Studio.lnk"
  Delete "$SMPROGRAMS\Mimo Studio.lnk"
  Delete "$SMPROGRAMS\Mimo Studio\Mimo Studio.lnk"
  RMDir "$SMPROGRAMS\Mimo Studio"

  Delete "$INSTDIR\Mimo Studio.exe"
  Delete "$INSTDIR\README.txt"
  RMDir /r "$INSTDIR\assets"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${APP_PATH_KEY}"
  DeleteRegKey HKCU "Software\Mimo Studio"
SectionEnd
