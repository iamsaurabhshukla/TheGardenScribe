Unicode true
Name "The Garden Scribe"
OutFile "TheGardenScribe-Windows-x64-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\TheGardenScribe"
RequestExecutionLevel user
Page instfiles
UninstPage instfiles
Section
  SetOutPath "$INSTDIR\models"
  File "models\*.gz"
  SetOutPath "$INSTDIR"
  File "app\target\release\garden-scribe.exe"
  File "app\licenses.html"
  File "THIRD_PARTY_NOTICES.md"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\The Garden Scribe.lnk" "$INSTDIR\garden-scribe.exe"
  CreateShortcut "$SMPROGRAMS\Garden Scribe language.lnk" "$INSTDIR\garden-scribe.exe" "--choose"
SectionEnd
Section "Uninstall"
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
