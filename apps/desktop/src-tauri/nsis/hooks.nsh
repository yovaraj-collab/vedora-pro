!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "Software\Classes\VedoraPro.PDF" "" "Vedora Pro PDF Document"
  WriteRegStr SHCTX "Software\Classes\VedoraPro.PDF" "FriendlyTypeName" "Vedora Pro PDF Document"
  WriteRegStr SHCTX "Software\Classes\VedoraPro.PDF\DefaultIcon" "" "$INSTDIR\vedora-pro.exe,0"
  WriteRegStr SHCTX "Software\Classes\VedoraPro.PDF\shell\open\command" "" '"$INSTDIR\vedora-pro.exe" "%1"'
  WriteRegStr SHCTX "Software\Classes\.pdf\OpenWithProgids" "VedoraPro.PDF" ""
  WriteRegStr SHCTX "Software\Classes\Applications\vedora-pro.exe\SupportedTypes" ".pdf" ""
  WriteRegStr SHCTX "Software\Classes\Applications\vedora-pro.exe\shell\open\command" "" '"$INSTDIR\vedora-pro.exe" "%1"'
  WriteRegStr SHCTX "Software\VedoraPro\Capabilities" "ApplicationName" "Vedora Pro"
  WriteRegStr SHCTX "Software\VedoraPro\Capabilities" "ApplicationDescription" "Free offline PDF viewer and editor"
  WriteRegStr SHCTX "Software\VedoraPro\Capabilities\FileAssociations" ".pdf" "VedoraPro.PDF"
  WriteRegStr SHCTX "Software\RegisteredApplications" "Vedora Pro" "Software\VedoraPro\Capabilities"
  System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue SHCTX "Software\RegisteredApplications" "Vedora Pro"
  DeleteRegKey SHCTX "Software\VedoraPro"
  DeleteRegValue SHCTX "Software\Classes\.pdf\OpenWithProgids" "VedoraPro.PDF"
  DeleteRegKey SHCTX "Software\Classes\VedoraPro.PDF"
  DeleteRegKey SHCTX "Software\Classes\Applications\vedora-pro.exe"
  System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend
