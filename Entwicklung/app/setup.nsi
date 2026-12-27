Unicode true
!system 'python3 audit.py --release' = 0
!include "MUI2.nsh"
!include "x64.nsh"
Name "UnitedLizard Launcher"
OutFile "../UnitedLizard-Horizon-1.1-RC5-Windows-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\UnitedLizardHorizon"
RequestExecutionLevel user
SetCompressor zlib
!define MUI_ICON "logo.ico"
!define MUI_UNICON "logo.ico"
!define MUI_WELCOMEPAGE_TITLE "UnitedLizard Launcher installieren"
!define MUI_WELCOMEPAGE_TEXT "Kein offizielles Minecraft-Produkt. Weder von Mojang noch von Microsoft genehmigt oder mit ihnen verbunden. $\r$\nHorizon, Java und das Pack sind enthalten. Bitte Launcher und Spiel vor der Installation schließen. Beim ersten Spielstart benötigst du Internet und dein Microsoft-Konto mit Minecraft Java Edition. Die Spieldaten bleiben bei einer Neuinstallation erhalten."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\runtime\bin\javaw.exe"
!define MUI_FINISHPAGE_RUN_FUNCTION LaunchApp
!define MUI_FINISHPAGE_RUN_TEXT "UnitedLizard starten"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "German"
Function .onInit
${IfNot} ${RunningX64}
 MessageBox MB_OK "Windows x64 erforderlich."
 Abort
${EndIf}
FunctionEnd
Section
 SetOverwrite on
 SetOutPath "$INSTDIR"
 File "Launcher.jar"
 File "gson.jar"
 File "flat.jar"
 File "logo.ico"
 File "apache.txt"
 File "lucide.txt"
 File "HINWEISE.txt"
 File "credits.txt"
 File "Spielhilfe.txt"
 File "GPL.txt"
 File "LGPL.txt"
 File "MIT.txt"
 SetOutPath "$INSTDIR\runtime"
 File /r "win\runtime\*.*"
 SetOutPath "$INSTDIR\horizon"
 File "win\horizon\horizon-launcher.exe"
 SetOutPath "$LOCALAPPDATA\UnitedLizardHorizon\engine\versions"
 File /r "win\versions\*.*"
 SetOutPath "$INSTDIR"
 Delete "$SMPROGRAMS\UnitedLizard Horizon.lnk"
 Delete "$DESKTOP\UnitedLizard Horizon.lnk"
 CreateShortcut "$SMPROGRAMS\UnitedLizard Launcher.lnk" "$INSTDIR\runtime\bin\javaw.exe" '-jar "$INSTDIR\Launcher.jar"' "$INSTDIR\logo.ico"
 CreateShortcut "$DESKTOP\UnitedLizard Launcher.lnk" "$INSTDIR\runtime\bin\javaw.exe" '-jar "$INSTDIR\Launcher.jar"' "$INSTDIR\logo.ico"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UnitedLizardHorizon" "DisplayName" "UnitedLizard Launcher"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UnitedLizardHorizon" "DisplayIcon" "$INSTDIR\logo.ico"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UnitedLizardHorizon" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
 Delete "$SMPROGRAMS\UnitedLizard Launcher.lnk"
 Delete "$DESKTOP\UnitedLizard Launcher.lnk"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UnitedLizardHorizon"
 RMDir /r "$INSTDIR\runtime"
 RMDir /r "$INSTDIR\horizon"
 Delete "$INSTDIR\Launcher.jar"
 Delete "$INSTDIR\gson.jar"
 Delete "$INSTDIR\flat.jar"
 Delete "$INSTDIR\logo.ico"
 Delete "$INSTDIR\lucide.txt"
 Delete "$INSTDIR\apache.txt"
 Delete "$INSTDIR\GPL.txt"
 Delete "$INSTDIR\LGPL.txt"
 Delete "$INSTDIR\MIT.txt"
 Delete "$INSTDIR\HINWEISE.txt"
 Delete "$INSTDIR\credits.txt"
 Delete "$INSTDIR\Spielhilfe.txt"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
Function LaunchApp
 Exec '"$INSTDIR\runtime\bin\javaw.exe" -jar "$INSTDIR\Launcher.jar"'
FunctionEnd
