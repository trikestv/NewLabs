; Les fichiers .newlabs et .nlpreset : leur icône, leur nom dans l'Explorateur, et l'ouverture au double-clic.
!macro NL_GENRE EXT ID NOM ICO
  WriteRegStr SHCTX "Software\Classes\.${EXT}" "" "${ID}"
  WriteRegStr SHCTX "Software\Classes\.${EXT}\OpenWithProgids" "${ID}" ""
  WriteRegStr SHCTX "Software\Classes\${ID}" "" "${NOM}"
  WriteRegStr SHCTX "Software\Classes\${ID}\DefaultIcon" "" "$INSTDIR\${ICO}"
  WriteRegStr SHCTX "Software\Classes\${ID}\shell\open\command" "" '"$INSTDIR\newlabs.exe" "%1"'
!macroend
!macro NL_OUBLIE EXT ID
  ReadRegStr $R0 SHCTX "Software\Classes\.${EXT}" ""
  StrCmp $R0 "${ID}" 0 +2
  DeleteRegValue SHCTX "Software\Classes\.${EXT}" ""
  DeleteRegValue SHCTX "Software\Classes\.${EXT}\OpenWithProgids" "${ID}"
  DeleteRegKey /ifempty SHCTX "Software\Classes\.${EXT}\OpenWithProgids"
  DeleteRegKey /ifempty SHCTX "Software\Classes\.${EXT}"
  DeleteRegKey SHCTX "Software\Classes\${ID}"
!macroend
!macro NSIS_HOOK_POSTINSTALL
  !insertmacro NL_GENRE "newlabs" "NewLabs.Projet" "Projet NewLabs" "projet.ico"
  !insertmacro NL_GENRE "nlpreset" "NewLabs.Preset" "Preset NewLabs" "preset.ico"
  ; l'Explorateur relit ses icônes tout de suite
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend
!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro NL_OUBLIE "newlabs" "NewLabs.Projet"
  !insertmacro NL_OUBLIE "nlpreset" "NewLabs.Preset"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend
