; Uninstalling WinClean does not undo its changes, so say it while there is
; still a way back. Saved values exist only for changes that were not undone.
!macro NSIS_HOOK_PREUNINSTALL
  ; Left by the last update if it could not be deleted yet.
  Delete "$INSTDIR\WinClean-Update.exe"
  ${If} $UpdateMode <> 1
    SetRegView 64
    EnumRegValue $0 HKLM "SOFTWARE\WinClean\Backups" 0
    ; Startup programs that are switched off. By name: its text can be too long.
    StrCpy $2 0
    ${Do}
      EnumRegValue $3 HKLM "SOFTWARE\WinClean" $2
      ${If} $3 == "StartupOff"
        StrCpy $0 $3
      ${EndIf}
      IntOp $2 $2 + 1
    ${LoopUntil} $3 == ""
    ${If} $0 != ""
      StrCpy $1 "Some changes made by WinClean are still active, and uninstalling does not undo them.$\r$\n$\r$\nTo undo them, choose No, open WinClean and use $\"Undo everything$\".$\r$\n$\r$\nUninstall anyway?"
      ${If} $LANGUAGE = 1034
      ${OrIf} $LANGUAGE = 3082
        StrCpy $1 "Hay cambios de WinClean que siguen activos, y desinstalar no los deshace.$\r$\n$\r$\nPara deshacerlos, elige No, abre WinClean y usa $\"Deshacer todo$\".$\r$\n$\r$\n¿Desinstalar de todos modos?"
      ${EndIf}
      MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 $1 /SD IDYES IDYES +2
      Quit
    ${Else}
      ; Nothing left to undo: take the history away too.
      DeleteRegKey HKLM "SOFTWARE\WinClean"
    ${EndIf}
  ${EndIf}
!macroend
