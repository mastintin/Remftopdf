//----------------------------------------------------------------------------//
// Remftopdf - FiveWin / Harbour Wrapper (32-bit & 64-bit)
// Convierte archivos EMF generados por TPrinter / TPreview (rpreview.prg)
// en PDF vectoriales nativos mediante Direct2D ID2D1PrintControl.
//
// Licencia: MIT
//----------------------------------------------------------------------------//

#include "FiveWin.ch"

#define REMF_OK                  0
#define REMF_ERR_INVALID_ARG    -1
#define REMF_ERR_FILE_NOT_FOUND -2
#define REMF_ERR_INVALID_EMF    -3
#define REMF_ERR_NO_PDF_PRINTER -4

// Nombre por defecto de la DLL según arquitectura del ejecutable FiveWin.
// Puedes renombrar remftopdf32.dll / remftopdf64.dll a "remftopdf.dll"
// junto a tu .EXE, o dejar ambas en la misma carpeta.
#ifdef __ARCH64__
   #define REMF_DLL_NAME            "remftopdf64.dll"
   #define REMF_DLL_STANDALONE_NAME "remftopdf64_standalone.dll"
#else
   #define REMF_DLL_NAME            "remftopdf32.dll"
   #define REMF_DLL_STANDALONE_NAME "remftopdf32_standalone.dll"
#endif

static hRemfDll := 0

//----------------------------------------------------------------------------//
// Carga la DLL una sola vez (busca en carpeta actual y en la carpeta del .EXE)
//----------------------------------------------------------------------------//
function RemfToPdf_Load( cCustomDll )

   local cExeDir := hb_DirBase()

   if hRemfDll != 0
      return hRemfDll
   endif

   if ! Empty( cCustomDll )
      hRemfDll := LoadLibrary( cCustomDll )
   endif

   if hRemfDll == 0
      hRemfDll := LoadLibrary( REMF_DLL_NAME )
   endif

   if hRemfDll == 0 .and. ! Empty( cExeDir )
      hRemfDll := LoadLibrary( cExeDir + REMF_DLL_NAME )
   endif

   if hRemfDll == 0
      hRemfDll := LoadLibrary( REMF_DLL_STANDALONE_NAME )
   endif

   if hRemfDll == 0 .and. ! Empty( cExeDir )
      hRemfDll := LoadLibrary( cExeDir + REMF_DLL_STANDALONE_NAME )
   endif

   if hRemfDll == 0
      hRemfDll := LoadLibrary( "remftopdf.dll" )
   endif

   if hRemfDll == 0 .and. ! Empty( cExeDir )
      hRemfDll := LoadLibrary( cExeDir + "remftopdf.dll" )
   endif

return hRemfDll

//----------------------------------------------------------------------------//
function RemfToPdf_Free()

   if hRemfDll != 0
      FreeLibrary( hRemfDll )
      hRemfDll := 0
   endif

return nil

//----------------------------------------------------------------------------//
// Devuelve el último mensaje de error registrado por la DLL
//----------------------------------------------------------------------------//
function RemfToPdf_LastError()

   local cBuf := Space( 1024 )
   local nLen := 0

   if RemfToPdf_Load() == 0
      return "No se pudo cargar " + REMF_DLL_NAME + " ni remftopdf.dll"
   endif

   nLen := _remftopdf_last_error( @cBuf, Len( cBuf ) )

return If( nLen > 0, Left( cBuf, nLen ), "" )

//----------------------------------------------------------------------------//
// Detecta la impresora "Microsoft Print to PDF" en cualquier idioma de Windows
//----------------------------------------------------------------------------//
function RemfToPdf_FindPrinter()

   local cBuf := Space( 256 )
   local nLen := 0

   if RemfToPdf_Load() == 0
      return ""
   endif

   nLen := _remftopdf_find_pdf_printer( @cBuf, Len( cBuf ) )

return If( nLen > 0, Left( cBuf, nLen ), "" )

//----------------------------------------------------------------------------//
// API DIRECTA: Convierte un array de rutas .EMF (ej: ::oDevice:aMeta) o una
// cadena separada por ';' en un único archivo PDF vectorial nativo.
//
// Parámetros:
//   xEmfFiles  -> Array de rutas EMF o cadena separada por ';'
//   cPdfFile   -> Ruta completa del PDF de salida
//   cPrinter   -> Opcional: nombre de impresora virtual ("" = autodetección)
//   nRasterDpi -> Opcional: DPI de respaldo para efectos raster (0 = 300)
//
// Devuelve: .T. si tuvo éxito, .F. si hubo error (consultar RemfToPdf_LastError())
//----------------------------------------------------------------------------//
function FW_RemfToPdf( xEmfFiles, cPdfFile, cPrinter, nRasterDpi )

   local cList := ""
   local cFile
   local nRet

   DEFAULT cPrinter   := ""
   DEFAULT nRasterDpi := 300

   if RemfToPdf_Load() == 0
      return .f.
   endif

   if ValType( xEmfFiles ) == "A"
      for each cFile in xEmfFiles
         if ! Empty( cFile )
            if ! Empty( cList )
               cList += ";"
            endif
            cList += AllTrim( cFile )
         endif
      next
   elseif ValType( xEmfFiles ) == "C"
      cList := xEmfFiles
   else
      return .f.
   endif

   if Empty( cList ) .or. Empty( cPdfFile )
      return .f.
   endif

   nRet := _remftopdf_convert_emf_list( cList, cPdfFile, cPrinter, nRasterDpi )

return ( nRet == REMF_OK )

//----------------------------------------------------------------------------//
// Drop-in compatible con TPreview:bSaveAsPDF y FWSavePreviewToPDF()
// Acepta indistintamente:
//   - oPreview (TPreview, que es lo que pasa rpreview.prg en bSaveAsPDF)
//   - oDevice  (TPrinter, que contiene :aMeta directamente)
//   - aMeta    (Array de rutas .emf)
//----------------------------------------------------------------------------//
function FWSavePreviewToVectorPDF( oPrevOrDev, cPdfFile, lOpen )

   local aMeta
   local lOk      := .f.
   local lPrompted := Empty( cPdfFile )

   if oPrevOrDev == nil
      return ""
   endif

   if ValType( oPrevOrDev ) == "A"
      aMeta := oPrevOrDev
   elseif ValType( oPrevOrDev ) == "O"
      if __ObjHasData( oPrevOrDev, "AMETA" )
         aMeta := oPrevOrDev:aMeta
      elseif __ObjHasData( oPrevOrDev, "ODEVICE" ) .and. oPrevOrDev:oDevice != nil .and. ;
             __ObjHasData( oPrevOrDev:oDevice, "AMETA" )
         aMeta := oPrevOrDev:oDevice:aMeta
      endif
   endif

   if Empty( aMeta )
      return ""
   endif

   if lPrompted
      cPdfFile := cGetFile( "Archivos PDF (*.pdf)|*.pdf", "Guardar como PDF vectorial", , , .t. )
      if Empty( cPdfFile )
         return ""
      endif
      if Lower( Right( cPdfFile, 4 ) ) != ".pdf"
         cPdfFile += ".pdf"
      endif
   endif

   if lOpen == nil
      lOpen := lPrompted
   endif

   lOk := FW_RemfToPdf( aMeta, cPdfFile )

   if ! lOk
      MsgStop( "Error generando PDF vectorial:" + CRLF + RemfToPdf_LastError(), "Remftopdf" )
      return ""
   endif

   if lOpen .and. File( cPdfFile )
      ShellExecute( 0, "open", cPdfFile, , , 1 )
   endif

return cPdfFile

//----------------------------------------------------------------------------//
// API INCREMENTAL (SESIÓN): Permite ir añadiendo páginas EMF una a una
//----------------------------------------------------------------------------//
CLASS TRemfToPdf

   DATA hSession   INIT 0
   DATA cPdfFile   INIT ""
   DATA cLastError INIT ""
   DATA nPages     INIT 0

   METHOD New( cPdfFile, cPrinter, nRasterDpi ) CONSTRUCTOR
   METHOD AddEmf( cEmfFile )
   METHOD Finish()
   METHOD Cancel()

ENDCLASS

METHOD New( cPdfFile, cPrinter, nRasterDpi ) CLASS TRemfToPdf

   DEFAULT cPrinter   := ""
   DEFAULT nRasterDpi := 300

   ::cPdfFile := cPdfFile

   if RemfToPdf_Load() == 0
      ::cLastError := "No se pudo cargar " + REMF_DLL_NAME
      return Self
   endif

   ::hSession := _remftopdf_session_create( cPdfFile, cPrinter, nRasterDpi )
   if Empty( ::hSession )
      ::cLastError := RemfToPdf_LastError()
   endif

return Self

METHOD AddEmf( cEmfFile ) CLASS TRemfToPdf

   local nRet

   if Empty( ::hSession )
      return .f.
   endif

   nRet := _remftopdf_session_add_emf( ::hSession, cEmfFile )
   if nRet != REMF_OK
      ::cLastError := RemfToPdf_LastError()
      return .f.
   endif

   ::nPages++

return .t.

METHOD Finish() CLASS TRemfToPdf

   local nRet

   if Empty( ::hSession )
      return .f.
   endif

   nRet := _remftopdf_session_finish( ::hSession )
   ::hSession := 0

   if nRet != REMF_OK
      ::cLastError := RemfToPdf_LastError()
      return .f.
   endif

return .t.

METHOD Cancel() CLASS TRemfToPdf

   if ! Empty( ::hSession )
      _remftopdf_session_cancel( ::hSession )
      ::hSession := 0
   endif

return nil

//----------------------------------------------------------------------------//
// Declaraciones DLL (stdcall / PASCAL, nombres sin decorar en 32 y 64 bits)
//----------------------------------------------------------------------------//
DLL32 STATIC FUNCTION _remftopdf_last_error( cBuf AS LPSTR, nLen AS DWORD ) AS LONG ;
      PASCAL FROM "remftopdf_last_error" LIB hRemfDll

DLL32 STATIC FUNCTION _remftopdf_find_pdf_printer( cBuf AS LPSTR, nLen AS DWORD ) AS LONG ;
      PASCAL FROM "remftopdf_find_pdf_printer" LIB hRemfDll

DLL32 STATIC FUNCTION _remftopdf_convert_emf_list( cEmfs AS LPSTR, cPdf AS LPSTR, cPrinter AS LPSTR, nDpi AS DWORD ) AS LONG ;
      PASCAL FROM "remftopdf_convert_emf_list" LIB hRemfDll

DLL32 STATIC FUNCTION _remftopdf_session_create( cPdf AS LPSTR, cPrinter AS LPSTR, nDpi AS DWORD ) AS PTR ;
      PASCAL FROM "remftopdf_session_create" LIB hRemfDll

DLL32 STATIC FUNCTION _remftopdf_session_add_emf( hSess AS PTR, cEmf AS LPSTR ) AS LONG ;
      PASCAL FROM "remftopdf_session_add_emf" LIB hRemfDll

DLL32 STATIC FUNCTION _remftopdf_session_finish( hSess AS PTR ) AS LONG ;
      PASCAL FROM "remftopdf_session_finish" LIB hRemfDll

DLL32 STATIC FUNCTION _remftopdf_session_cancel( hSess AS PTR ) AS VOID ;
      PASCAL FROM "remftopdf_session_cancel" LIB hRemfDll
