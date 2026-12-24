; Seelen UI, and the first builds of this fork (which had its name), share the settings folder, the service and the
; keyboard hook with Rustop: both can't be installed at once. Its uninstaller keeps the settings in passive mode (/P).
!macro REPLACE_SEELEN_UI
  ReadRegStr $R7 SHCTX "Software\Seelen\Seelen UI" ""
  ReadRegStr $R8 SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\Seelen UI" "UninstallString"
  ${If} $R7 != ""
  ${AndIf} $R8 != ""
  ${AndIf} $R7 != $INSTDIR
    MessageBox MB_OKCANCEL|MB_ICONINFORMATION "Rustop takes the place of Seelen UI, which will be uninstalled now. Your settings are kept." /SD IDOK IDOK +2
      Abort
    DetailPrint 'Uninstalling Seelen UI...'
    ClearErrors
    ExecWait '$R8 /P _?=$R7' $0
    ${If} ${Errors}
    ${OrIf} $0 <> 0
      MessageBox MB_OK|MB_ICONEXCLAMATION "Seelen UI could not be uninstalled. Remove it in Windows Settings, then run this installer again." /SD IDOK
      Abort
    ${EndIf}
    ; with `_?=` it runs in place, so it can't delete itself
    Delete "$R7\uninstall.exe"
    RMDir "$R7"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  StrCpy $1 "taskkill.exe /F /T /IM slu-service.exe"
  DetailPrint 'Exec: $1'
  nsExec::Exec $1
  Pop $0

  StrCpy $1 "taskkill.exe /F /T /IM seelen-ui.exe"
  DetailPrint 'Exec: $1'
  nsExec::Exec $1
  Pop $0

  !insertmacro REPLACE_SEELEN_UI

  ; Clean static folder to remove assets from previous versions
  DetailPrint 'Cleaning static folder from previous installation...'
  RMDir /r "$INSTDIR\static"

  DetailPrint 'Cleaning webview2 runtime from previous installation...'
  RMDir /r "$INSTDIR\runtime"

  File /a "${__FILEDIR__}\..\..\sluhk.dll"
  File /a "${__FILEDIR__}\..\..\SHA256SUMS"
  File /a "${__FILEDIR__}\..\..\SHA256SUMS.sig"

  ; Include PDB file only for nightly builds
  ${StrLoc} $0 "${VERSION}" "nightly" ">"
  ${If} $0 != ""
    File /a "${__FILEDIR__}\..\..\seelen_ui.pdb"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Install the service
  DetailPrint 'Exec: slu-service.exe install'
  nsExec::Exec '"$INSTDIR\slu-service.exe" install'
  Pop $0
  ; Refresh file associations icons
  !insertmacro UPDATEFILEASSOC
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Gracefully stop the service
  DetailPrint 'Exec: slu-service.exe stop'
  nsExec::Exec '"$INSTDIR\slu-service.exe" stop'
  Pop $0
  ; Remove the service
  DetailPrint 'Exec: slu-service.exe uninstall'
  nsExec::Exec '"$INSTDIR\slu-service.exe" uninstall'
  Pop $0
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\sluhk.dll"
  Delete "$INSTDIR\SHA256SUMS"
  Delete "$INSTDIR\SHA256SUMS.sig"
  Delete "$INSTDIR\seelen_ui.pdb"

  ; Refresh file associations icons
  !insertmacro UPDATEFILEASSOC
!macroend