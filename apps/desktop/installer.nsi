; Installateur NewLabs (NSIS), utilisable depuis Linux : makensis -DSRC=<dossier de l'exe> installer.nsi
Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "NewLabs"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\NewLabs"
InstallDirRegKey HKCU "Software\NewLabs" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "1.10.0.0"
VIAddVersionKey /LANG=1036 "ProductName" "NewLabs"
VIAddVersionKey /LANG=1036 "FileDescription" "Installateur de NewLabs"
VIAddVersionKey /LANG=1036 "FileVersion" "1.10.0"
VIAddVersionKey /LANG=1036 "LegalCopyright" "Licence MIT"
!define MUI_ICON "src-tauri/icons/icon.ico"
!define MUI_UNICON "src-tauri/icons/icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\NewLabs.exe"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "English"
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "NewLabs demande Windows 10 ou 11 en 64 bits."
    Abort
  ${EndIf}
FunctionEnd
Section
  SetOutPath "$INSTDIR"
  File "/oname=NewLabs.exe" "${SRC}/newlabs.exe"
  File "${SRC}/WebView2Loader.dll"
  File "/oname=LICENSES.txt" "../../LICENSES.md"
  WriteUninstaller "$INSTDIR\Desinstaller.exe"
  CreateShortcut "$SMPROGRAMS\NewLabs.lnk" "$INSTDIR\NewLabs.exe"
  CreateShortcut "$DESKTOP\NewLabs.lnk" "$INSTDIR\NewLabs.exe"
  WriteRegStr HKCU "Software\NewLabs" "InstallDir" "$INSTDIR"
  !define U "Software\Microsoft\Windows\CurrentVersion\Uninstall\NewLabs"
  WriteRegStr HKCU "${U}" "DisplayName" "NewLabs"
  WriteRegStr HKCU "${U}" "DisplayVersion" "1.10.0"
  WriteRegStr HKCU "${U}" "DisplayIcon" "$INSTDIR\NewLabs.exe"
  WriteRegStr HKCU "${U}" "UninstallString" '"$INSTDIR\Desinstaller.exe"'
  WriteRegDWORD HKCU "${U}" "NoModify" 1
  WriteRegDWORD HKCU "${U}" "NoRepair" 1
  ; WebView2 est fourni avec Windows 11 et les Windows 10 à jour
  SetRegView 64
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 == ""
    MessageBox MB_YESNO|MB_ICONEXCLAMATION "Il manque Microsoft WebView2, indispensable à NewLabs. Ouvrir la page de téléchargement de Microsoft ?" IDNO +2
    ExecShell "open" "https://developer.microsoft.com/microsoft-edge/webview2/"
  ${EndIf}
SectionEnd
Section "Uninstall"
  ; Les projets restent dans %LOCALAPPDATA%\app.newlabs.studio
  Delete "$INSTDIR\NewLabs.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LICENSES.txt"
  Delete "$INSTDIR\Desinstaller.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\NewLabs.lnk"
  Delete "$DESKTOP\NewLabs.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NewLabs"
  DeleteRegKey HKCU "Software\NewLabs"
SectionEnd
