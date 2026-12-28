; TranslateAI kurulumu (NSIS 3, kullanıcı başına; yönetici izni istemez).
;   makensis /DVERSION=1.0.2 /DFILES=<klasör> /DOUT=<setup.exe> installer\TranslateAI.nsi
; FILES: TranslateAI.exe, translateai-asr.exe, translateai-llm.exe, LICENSE, VC++ çalışma zamanı,
;        vulkan-1.dll ve MicrosoftEdgeWebview2Setup.exe
; Sessiz kurulum: /S, ardından uygulamayı açmak için /RESTART, klasör için /D=<yol>
Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
SetCompressorDictSize 64

!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!include x64.nsh
!include WinVer.nsh

!define APP "TranslateAI"
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"
!define WEBVIEW "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "${APP}"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir ""
BrandingText "${APP} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "${APP}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey FileDescription "${APP} Setup"
VIAddVersionKey LegalCopyright "MIT License"

!define MUI_ICON "..\app.ico"
!define MUI_UNICON "..\app.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP}.exe"
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(DesktopIcon)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION DesktopShortcut
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Arabic"
!insertmacro MUI_LANGUAGE "Hebrew"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "Korean"

!macro TEXTS LANG ICON RUNNING MODELS
  LangString DesktopIcon ${LANG_${LANG}} "${ICON}"
  LangString Running ${LANG_${LANG}} "${RUNNING}"
  LangString Models ${LANG_${LANG}} "${MODELS}"
!macroend
!insertmacro TEXTS ENGLISH "Create a desktop shortcut" "TranslateAI is running. Close it and continue?" "Also delete the downloaded AI models?"
!insertmacro TEXTS TURKISH "Masaüstü kısayolu oluştur" "TranslateAI çalışıyor. Kapatılıp devam edilsin mi?" "İndirilen yapay zeka modelleri de silinsin mi?"
!insertmacro TEXTS SPANISH "Crear un acceso directo en el escritorio" "TranslateAI se está ejecutando. ¿Cerrarlo y continuar?" "¿Eliminar también los modelos de IA descargados?"
!insertmacro TEXTS FRENCH "Créer un raccourci sur le bureau" "TranslateAI est en cours d'exécution. Le fermer et continuer ?" "Supprimer aussi les modèles d'IA téléchargés ?"
!insertmacro TEXTS GERMAN "Desktopverknüpfung erstellen" "TranslateAI läuft gerade. Schließen und fortfahren?" "Auch die heruntergeladenen KI-Modelle löschen?"
!insertmacro TEXTS RUSSIAN "Создать ярлык на рабочем столе" "TranslateAI запущен. Закрыть и продолжить?" "Удалить также загруженные модели ИИ?"
!insertmacro TEXTS ARABIC "إنشاء اختصار على سطح المكتب" "TranslateAI قيد التشغيل. هل تريد إغلاقه والمتابعة؟" "هل تريد أيضًا حذف نماذج الذكاء الاصطناعي التي تم تنزيلها؟"
!insertmacro TEXTS HEBREW "יצירת קיצור דרך בשולחן העבודה" "TranslateAI פועלת. לסגור אותה ולהמשיך?" "למחוק גם את מודלי הבינה המלאכותית שהורדו?"
!insertmacro TEXTS SIMPCHINESE "创建桌面快捷方式" "TranslateAI 正在运行。是否关闭并继续？" "是否同时删除已下载的 AI 模型？"
!insertmacro TEXTS JAPANESE "デスクトップにショートカットを作成" "TranslateAI が実行中です。終了して続行しますか？" "ダウンロードした AI モデルも削除しますか？"
!insertmacro TEXTS KOREAN "바탕 화면 바로 가기 만들기" "TranslateAI가 실행 중입니다. 닫고 계속할까요?" "다운로드한 AI 모델도 삭제할까요?"

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_ICONSTOP "TranslateAI requires 64-bit Windows 10 or 11." /SD IDOK
    Abort
  ${EndIf}
  ; Öncelik: /D, önceki kurulum, eski sürümün klasörü, varsayılan
  ${If} $INSTDIR == ""
    ReadRegStr $INSTDIR HKCU "Software\${APP}" "InstallDir"
  ${EndIf}
  ${If} $INSTDIR == ""
  ${AndIf} ${FileExists} "$DOCUMENTS\${APP}\${APP}.exe"
    StrCpy $INSTDIR "$DOCUMENTS\${APP}"
  ${EndIf}
  ${If} $INSTDIR == ""
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${APP}"
  ${EndIf}
FunctionEnd

; Uygulama açıkken dosyası yazılamaz. $0: 1 ise hâlâ açık
!macro IsRunning
  StrCpy $0 0
  ${If} ${FileExists} "$INSTDIR\${APP}.exe"
    ClearErrors
    FileOpen $1 "$INSTDIR\${APP}.exe" a
    ${If} ${Errors}
      StrCpy $0 1
    ${Else}
      FileClose $1
    ${EndIf}
  ${EndIf}
!macroend

!macro CloseApp
  ; Sessiz kurulumda uygulama kendisi kapanıyor olabilir; önce 15 saniye beklenir.
  ${If} ${Silent}
    ${For} $2 1 60
      !insertmacro IsRunning
      ${If} $0 == 0
        ${Break}
      ${EndIf}
      Sleep 250
    ${Next}
  ${Else}
    !insertmacro IsRunning
    ${If} $0 == 1
      MessageBox MB_OKCANCEL|MB_ICONQUESTION "$(Running)" IDOK +2
      Abort
    ${EndIf}
  ${EndIf}
  ${If} $0 == 1
    nsExec::Exec 'taskkill /F /IM ${APP}.exe'
    Pop $1
  ${EndIf}
  nsExec::Exec 'taskkill /F /IM translateai-asr.exe'
  Pop $1
  nsExec::Exec 'taskkill /F /IM translateai-llm.exe'
  Pop $1
  Sleep 400
!macroend

Section
  !insertmacro CloseApp
  SetOverwrite on
  SetOutPath "$INSTDIR"
  File "${FILES}\${APP}.exe"
  File "${FILES}\translateai-asr.exe"
  File "${FILES}\translateai-llm.exe"
  File "${FILES}\msvcp140.dll"
  File "${FILES}\vcruntime140.dll"
  File "${FILES}\vcruntime140_1.dll"
  File "${FILES}\LICENSE"
  ; Ekran kartı sürücüsü getirmediyse (yalnızca işlemciyle çalışan bilgisayarlar)
  ${DisableX64FSRedirection}
  ${IfNot} ${FileExists} "$SYSDIR\vulkan-1.dll"
    File "${FILES}\vulkan-1.dll"
  ${EndIf}
  ${EnableX64FSRedirection}
  CreateDirectory "$INSTDIR\models\whisper"

  ; Arayüz WebView2 kullanır; Windows 11'de hazır gelir.
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WEBVIEW}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\${WEBVIEW}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    InitPluginsDir
    File "/oname=$PLUGINSDIR\webview2.exe" "${FILES}\MicrosoftEdgeWebview2Setup.exe"
    ExecWait '"$PLUGINSDIR\webview2.exe" /silent /install'
  ${EndIf}

  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${APP}.exe"
  WriteRegStr HKCU "Software\${APP}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\${APP}.exe"
  WriteRegStr HKCU "${UNINST}" "Publisher" "eYushaa"
  WriteRegStr HKCU "${UNINST}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINST}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${UNINST}" "EstimatedSize" $0
SectionEnd

Function .onInstSuccess
  ${If} ${Silent}
    ${GetParameters} $0
    ClearErrors
    ${GetOptions} $0 "/RESTART" $1
    ${IfNot} ${Errors}
      Exec '"$INSTDIR\${APP}.exe"'
    ${EndIf}
  ${EndIf}
FunctionEnd

Function DesktopShortcut
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\${APP}.exe"
FunctionEnd

Section Uninstall
  !insertmacro CloseApp
  Delete "$INSTDIR\${APP}.exe"
  Delete "$INSTDIR\translateai-asr.exe"
  Delete "$INSTDIR\translateai-llm.exe"
  Delete "$INSTDIR\msvcp140.dll"
  Delete "$INSTDIR\vcruntime140.dll"
  Delete "$INSTDIR\vcruntime140_1.dll"
  Delete "$INSTDIR\vulkan-1.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\uninstall.exe"
  RMDir /r "$INSTDIR\${APP}.exe.WebView2"
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(Models)" /SD IDNO IDNO +2
  RMDir /r "$INSTDIR\models"
  RMDir "$INSTDIR\models\whisper"
  RMDir "$INSTDIR\models"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$DESKTOP\${APP}.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP}"
  DeleteRegKey HKCU "${UNINST}"
  DeleteRegKey HKCU "Software\${APP}"
SectionEnd
