Unicode true
Icon "app\art\app.ico"
UninstallIcon "app\art\app.ico"
Name "The Garden Scribe"
OutFile "TheGardenScribe-Windows-x64-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\TheGardenScribe"
RequestExecutionLevel user
Page instfiles
UninstPage instfiles
Section
  FindWindow $0 "GardenScribeMain"
  IntCmp $0 0 +2
  MessageBox MB_OK "Quit The Garden Scribe from its tray icon (right-click), then press OK."
  SetOutPath "$INSTDIR\models"
  File "models\*.gz"
  SetOutPath "$INSTDIR"
  File "app\target\release\garden-scribe.exe"
  File "app\licenses.html"
  File "THIRD_PARTY_NOTICES.md"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TheGardenScribe" "DisplayName" "The Garden Scribe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TheGardenScribe" "UninstallString" '"$INSTDIR\uninstall.exe"'
  CreateShortcut "$SMPROGRAMS\The Garden Scribe.lnk" "$INSTDIR\garden-scribe.exe"
SectionEnd
Section "Uninstall"
  RMDir /r "$INSTDIR\garden-scribe.exe.WebView2"
  FindWindow $0 "GardenScribeMain"
  IntCmp $0 0 +2
  MessageBox MB_OK "Quit The Garden Scribe from its tray icon (right-click), then press OK."
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TheGardenScribe"
  Delete "$INSTDIR\models\*.gz"
  RMDir "$INSTDIR\models"
  Delete "$INSTDIR\garden-scribe.exe"
  Delete "$INSTDIR\licenses.html"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\The Garden Scribe.lnk"
  Delete "$SMPROGRAMS\Garden Scribe language.lnk"
SectionEnd
