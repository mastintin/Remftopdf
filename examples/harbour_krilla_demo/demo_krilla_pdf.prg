//----------------------------------------------------------------------------//
// Remftopdf + krilla - Demo en Harbour puro (sin FiveWin, 32 y 64 bits)
//
// Demuestra la generación directa de PDF vectorial mediante krilla
// (embebida en remftopdf32.dll / remftopdf64.dll) sin impresoras virtuales:
//   - Página 1 (A4 Vertical)   : Portada/Factura con cajas redondeadas, texto
//                                UTF-8, alineación derecha/centro, círculo,
//                                marca de agua rotada con transparencia,
//                                enlace URL y enlace interno a página 2.
//   - Página 2 (A4 Horizontal) : Hoja apaisada con tabla y código QR vectorial
//                                generado con hb_zebra de Harbour.
//
// Compilación:
//   hbmk2 demo_krilla.hbp -odemo_krilla.exe
//----------------------------------------------------------------------------//

#include "hbclass.ch"
#include "hbdyn.ch"

#define CRLF Chr( 13 ) + Chr( 10 )
#define REMF_OK 0

static s_hDll := NIL

procedure Main( cOutDir )

   local oPdf, oFontReg, oFontBold, oFontBig, oFontWm
   local cPdfPath
   local nRow, i

   if Empty( cOutDir )
      cOutDir := "salida_krilla"
   endif
   if ! hb_DirExists( cOutDir )
      hb_DirBuild( cOutDir )
   endif

   cPdfPath := cOutDir + hb_ps() + "demo_krilla_harbour.pdf"

   OutStd( "==============================================================" + CRLF )
   OutStd( " Remftopdf (krilla) - Demo Harbour puro (" + If( hb_SysIs64Bit(), "64 bits", "32 bits" ) + ")" + CRLF )
   OutStd( "==============================================================" + CRLF )

   oPdf := TKrillaPdfPure():New( cPdfPath )
   if Empty( oPdf:hPdf )
      OutErr( "ERROR inicializando PDF: " + oPdf:cLastError + CRLF )
      ErrorLevel( 1 )
      return
   endif

   oPdf:SetMetadata( "Demo Krilla Harbour Puro", "Remftopdf", "Ejemplo sin FiveWin", "Harbour + krilla" )

   oFontReg  := oPdf:DefineFont( "Helvetica", 10 )
   oFontBold := oPdf:DefineFont( "Helvetica-Bold", 12 )
   oFontBig  := oPdf:DefineFont( "Helvetica-Bold", 20 )
   oFontWm   := oPdf:DefineFont( "Helvetica-Bold", 48 )

   // --- Página 1: A4 Vertical ---
   oPdf:StartPage()

   oPdf:CmBoxColor( 1.2, 1.5, 2.8, 19.5, 0.5, HbRgb( 235, 242, 250 ) )
   oPdf:CmSay( 1.65, 2.0, "Factura / Informe Vectorial (Harbour puro + krilla)", oFontBig, HbRgb( 20, 60, 120 ) )

   oPdf:CmRoundBox( 3.3, 1.5, 6.2, 19.5, 8, 8, 0.8, HbRgb( 160, 180, 200 ), HbRgb( 250, 252, 255 ) )
   oPdf:CmSay( 3.8, 2.0, "Cliente: Exclusivas Ejemplo S.L. (España)", oFontBold )
   oPdf:CmSay( 4.5, 2.0, "Caracteres UTF-8: á é í ó ú ñ Ñ € © ®", oFontReg )
   oPdf:SetURLLink( 5.2, 2.0, "Visitar repositorio Remftopdf en GitHub", "https://github.com/mastintin/Remftopdf", oFontReg, HbRgb( 0, 90, 200 ), "CM" )
   oPdf:SetPageLink( 5.2, 13.0, "Ir al anexo (Página 2) ->", 2, oFontBold, HbRgb( 180, 30, 30 ), "CM" )

   // Círculo decorativo y texto alineado a la derecha
   oPdf:CmCircle( 8.2, 3.0, 1.0, 1.2, HbRgb( 20, 100, 160 ), HbRgb( 210, 235, 255 ), 200 )
   oPdf:CmSay( 8.0, 19.0, "Importe total: 1.234,56 €", oFontBold, HbRgb( 0, 0, 0 ), 1 )

   // Marca de agua diagonal con transparencia
   oPdf:Watermark( "BORRADOR", oFontWm, HbRgb( 180, 180, 180 ), 75, 45 )

   oPdf:EndPage()

   // --- Página 2: A4 Apaisada (Landscape) + QR con hb_zebra ---
   oPdf:SetLandscape()
   oPdf:StartPage()

   oPdf:CmSay( 1.5, 1.5, "Página 2 - Formato Apaisado y Código QR Vectorial (hb_zebra)", oFontBold, HbRgb( 20, 60, 120 ) )
   oPdf:CmLine( 2.3, 1.5, 2.3, 28.0, 0.8, HbRgb( 100, 100, 100 ) )

   nRow := 3.0
   for i := 1 to 5
      oPdf:CmSay( nRow, 2.0, "Línea de ejemplo nº " + hb_NToS( i ), oFontReg )
      oPdf:CmSay( nRow, 18.0, Transform( i * 125.50, "99,999.99" ) + " €", oFontReg, HbRgb( 0, 0, 0 ), 1 )
      nRow += 0.7
   next

   // Código QR vectorial nativo usando hb_zebra de Harbour
   oPdf:CmDrawBarcode( 8.0, 2.0, 2.5, 2.5, "QRCODE", "https://github.com/mastintin/Remftopdf" )
   oPdf:CmDrawBarcode( 8.5, 8.0, 1.2, 40, "CODE128", "REMFTOPDF-2026" )

   oPdf:EndPage()

   if oPdf:End()
      OutStd( "PDF generado correctamente: " + cPdfPath + CRLF )
      OutStd( "Paginas: " + hb_NToS( FileSize( cPdfPath ) ) + " bytes" + CRLF )
   else
      OutErr( "ERROR generando PDF: " + oPdf:cLastError + CRLF )
      ErrorLevel( 2 )
   endif

return

static function HbRgb( r, g, b )
return r + ( g * 256 ) + ( b * 65536 )

static function FileSize( cFile )
   local aDir := Directory( cFile )
return If( Empty( aDir ), 0, aDir[ 1, 2 ] )

static function hb_SysIs64Bit()
return ( HB_ISNUMERIC( hb_Version( 17 ) ) .and. hb_Version( 17 ) == 64 )

//----------------------------------------------------------------------------//
// Clase TKrillaPdfPure en Harbour puro (via hb_libLoad + hb_DynCall)
//----------------------------------------------------------------------------//
CLASS TKrillaPdfPure

   DATA hPdf       INIT NIL
   DATA cFileName  INIT ""
   DATA cLastError INIT ""
   DATA nPageW_Pt  INIT 595.2756
   DATA nPageH_Pt  INIT 841.8898
   DATA lLandscape INIT .f.
   DATA lPageOpen  INIT .f.

   METHOD New( cFileName ) CONSTRUCTOR
   METHOD SetMetadata( cTitle, cAuthor, cSubject, cCreator )
   METHOD SetLandscape()
   METHOD SetPortrait()
   METHOD StartPage()
   METHOD EndPage()
   METHOD DefineFont( cFontName, nSize )
   METHOD CmSay( nRowCm, nColCm, cText, oFont, nColor, nAlign, nAlpha, nAngle )
   METHOD Watermark( cText, oFont, nColor, nAlpha, nAngle )
   METHOD CmLine( nTopCm, nLeftCm, nBottomCm, nRightCm, nWidthPt, nColor )
   METHOD CmBoxColor( nTopCm, nLeftCm, nBottomCm, nRightCm, nWidthPt, nFillColor )
   METHOD CmRoundBox( nTopCm, nLeftCm, nBottomCm, nRightCm, nW, nH, nWidthPt, nStrokeColor, nFillColor )
   METHOD CmCircle( nRowCm, nColCm, nRadioCm, nWidthPt, nStrokeColor, nFillColor, nAlpha )
   METHOD SetPageLink( nRow, nCol, cText, nTargetPage, oFont, nColor, cUnits )
   METHOD SetURLLink( nRow, nCol, cText, cUrl, oFont, nColor, cUnits )
   METHOD CmDrawBarcode( nTopCm, nLeftCm, nLineW, nLineH, cType, cCode, nFlags, nColor )
   METHOD End()

ENDCLASS

static function CmToMpt( nCm )
return Int( Round( nCm * 72.0 / 2.54 * 1000.0, 0 ) )

static function PtToMpt( nPt )
return Int( Round( nPt * 1000.0, 0 ) )

static function Kr_LoadDll()
   if s_hDll != NIL
      return .t.
   endif
   s_hDll := hb_libLoad( "remftopdf32.dll" )
   if Empty( s_hDll )
      s_hDll := hb_libLoad( "remftopdf64.dll" )
   endif
   if Empty( s_hDll )
      s_hDll := hb_libLoad( "remftopdf.dll" )
   endif
return ! Empty( s_hDll )

static function Kr_Call( cFunc, nRetType, ... )
return hb_DynCall( { cFunc, s_hDll, hb_bitOr( HB_DYN_CALLCONV_STDCALL, nRetType ) }, ... )

METHOD New( cFileName ) CLASS TKrillaPdfPure

   ::cFileName := cFileName
   if ! Kr_LoadDll()
      ::cLastError := "No se pudo cargar remftopdf32.dll / remftopdf64.dll / remftopdf.dll"
      return Self
   endif

   ::hPdf := Kr_Call( "remftopdf_kr_create", HB_DYN_CTYPE_VOID_PTR, cFileName, 0, 0 )
   if Empty( ::hPdf )
      ::cLastError := "remftopdf_kr_create devolvio NULL"
   endif

return Self

METHOD SetMetadata( cTitle, cAuthor, cSubject, cCreator ) CLASS TKrillaPdfPure
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_set_metadata", HB_DYN_CTYPE_INT, ::hPdf, ;
               hb_defaultValue( cTitle, "" ), hb_defaultValue( cAuthor, "" ), ;
               hb_defaultValue( cSubject, "" ), hb_defaultValue( cCreator, "" ) )
   endif
return Self

METHOD SetLandscape() CLASS TKrillaPdfPure
   local nMax := Max( ::nPageW_Pt, ::nPageH_Pt )
   local nMin := Min( ::nPageW_Pt, ::nPageH_Pt )
   ::lLandscape := .t.
   ::nPageW_Pt  := nMax
   ::nPageH_Pt  := nMin
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_set_default_size", HB_DYN_CTYPE_INT, ::hPdf, PtToMpt( nMax ), PtToMpt( nMin ) )
   endif
return Self

METHOD SetPortrait() CLASS TKrillaPdfPure
   local nMax := Max( ::nPageW_Pt, ::nPageH_Pt )
   local nMin := Min( ::nPageW_Pt, ::nPageH_Pt )
   ::lLandscape := .f.
   ::nPageW_Pt  := nMin
   ::nPageH_Pt  := nMax
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_set_default_size", HB_DYN_CTYPE_INT, ::hPdf, PtToMpt( nMin ), PtToMpt( nMax ) )
   endif
return Self

METHOD StartPage() CLASS TKrillaPdfPure
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_add_page", HB_DYN_CTYPE_INT, ::hPdf, PtToMpt( ::nPageW_Pt ), PtToMpt( ::nPageH_Pt ) )
      ::lPageOpen := .t.
   endif
return Self

METHOD EndPage() CLASS TKrillaPdfPure
   ::lPageOpen := .f.
return Self

METHOD DefineFont( cFontName, nSize ) CLASS TKrillaPdfPure
   local nId := 0
   hb_default( @cFontName, "Helvetica" )
   hb_default( @nSize, 10 )
   if ! Empty( ::hPdf )
      nId := Kr_Call( "remftopdf_kr_define_font", HB_DYN_CTYPE_INT, ::hPdf, cFontName )
      if nId < 0
         nId := 0
      endif
   endif
return { nId, nSize }

METHOD CmSay( nRowCm, nColCm, cText, oFont, nColor, nAlign, nAlpha, nAngle ) CLASS TKrillaPdfPure
   local nId   := If( HB_ISARRAY( oFont ), oFont[ 1 ], 0 )
   local nSize := If( HB_ISARRAY( oFont ), oFont[ 2 ], 10 )
   local nBase
   hb_default( @nColor, 0 )
   hb_default( @nAlign, 0 )
   hb_default( @nAlpha, 255 )
   hb_default( @nAngle, 0 )
   if Empty( ::hPdf ) .or. Empty( cText )
      return Self
   endif
   if ! ::lPageOpen
      ::StartPage()
   endif
   nBase := CmToMpt( nRowCm ) + Int( Round( nSize * 800.0, 0 ) )
   Kr_Call( "remftopdf_kr_draw_text_ex", HB_DYN_CTYPE_INT, ::hPdf, ;
            CmToMpt( nColCm ), nBase, cText, nId, PtToMpt( nSize ), ;
            nAlign, nColor, nAlpha, Int( Round( nAngle * 1000.0, 0 ) ) )
return Self

METHOD Watermark( cText, oFont, nColor, nAlpha, nAngle ) CLASS TKrillaPdfPure
   hb_default( @nColor, HbRgb( 180, 180, 180 ) )
   hb_default( @nAlpha, 90 )
   hb_default( @nAngle, 45 )
return ::CmSay( ( ::nPageH_Pt * 2.54 / 72.0 ) * 0.5, ( ::nPageW_Pt * 2.54 / 72.0 ) * 0.5, ;
                cText, oFont, nColor, 2, nAlpha, nAngle )

METHOD CmLine( nTopCm, nLeftCm, nBottomCm, nRightCm, nWidthPt, nColor ) CLASS TKrillaPdfPure
   hb_default( @nWidthPt, 0.5 )
   hb_default( @nColor, 0 )
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_draw_line", HB_DYN_CTYPE_INT, ::hPdf, ;
               CmToMpt( nLeftCm ), CmToMpt( nTopCm ), CmToMpt( nRightCm ), CmToMpt( nBottomCm ), ;
               PtToMpt( nWidthPt ), nColor )
   endif
return Self

METHOD CmBoxColor( nTopCm, nLeftCm, nBottomCm, nRightCm, nWidthPt, nFillColor ) CLASS TKrillaPdfPure
   hb_default( @nWidthPt, 0 )
   hb_default( @nFillColor, -1 )
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_draw_rect_ex", HB_DYN_CTYPE_INT, ::hPdf, ;
               CmToMpt( nLeftCm ), CmToMpt( nTopCm ), ;
               CmToMpt( nRightCm - nLeftCm ), CmToMpt( nBottomCm - nTopCm ), ;
               PtToMpt( nWidthPt ), 0, nFillColor, 0, 255 )
   endif
return Self

METHOD CmRoundBox( nTopCm, nLeftCm, nBottomCm, nRightCm, nW, nH, nWidthPt, nStrokeColor, nFillColor ) CLASS TKrillaPdfPure
   local nRad := Min( hb_defaultValue( nW, 8 ), hb_defaultValue( nH, 8 ) ) * 0.5
   hb_default( @nWidthPt, 0.5 )
   hb_default( @nStrokeColor, 0 )
   hb_default( @nFillColor, -1 )
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_draw_rect_ex", HB_DYN_CTYPE_INT, ::hPdf, ;
               CmToMpt( nLeftCm ), CmToMpt( nTopCm ), ;
               CmToMpt( nRightCm - nLeftCm ), CmToMpt( nBottomCm - nTopCm ), ;
               PtToMpt( nWidthPt ), nStrokeColor, nFillColor, PtToMpt( nRad ), 255 )
   endif
return Self

METHOD CmCircle( nRowCm, nColCm, nRadioCm, nWidthPt, nStrokeColor, nFillColor, nAlpha ) CLASS TKrillaPdfPure
   hb_default( @nWidthPt, 0.5 )
   hb_default( @nStrokeColor, 0 )
   hb_default( @nFillColor, -1 )
   hb_default( @nAlpha, 255 )
   if ! Empty( ::hPdf )
      Kr_Call( "remftopdf_kr_draw_circle", HB_DYN_CTYPE_INT, ::hPdf, ;
               CmToMpt( nColCm ), CmToMpt( nRowCm ), CmToMpt( nRadioCm ), ;
               PtToMpt( nWidthPt ), nStrokeColor, nFillColor, nAlpha )
   endif
return Self

METHOD SetPageLink( nRow, nCol, cText, nTargetPage, oFont, nColor, cUnits ) CLASS TKrillaPdfPure
   local nRowCm := If( Upper( hb_defaultValue( cUnits, "PT" ) ) == "CM", nRow, nRow * 2.54 / 72.0 )
   local nColCm := If( Upper( hb_defaultValue( cUnits, "PT" ) ) == "CM", nCol, nCol * 2.54 / 72.0 )
   local nSize  := If( HB_ISARRAY( oFont ), oFont[ 2 ], 10 )
   local nId    := If( HB_ISARRAY( oFont ), oFont[ 1 ], 0 )
   local nWMpt
   ::CmSay( nRowCm, nColCm, cText, oFont, nColor )
   nWMpt := Kr_Call( "remftopdf_kr_measure_text", HB_DYN_CTYPE_INT, ::hPdf, nId, PtToMpt( nSize ), cText )
   Kr_Call( "remftopdf_kr_add_page_link", HB_DYN_CTYPE_INT, ::hPdf, ;
            CmToMpt( nColCm ), CmToMpt( nRowCm ), Max( nWMpt, 10000 ), PtToMpt( nSize ), nTargetPage )
return Self

METHOD SetURLLink( nRow, nCol, cText, cUrl, oFont, nColor, cUnits ) CLASS TKrillaPdfPure
   local nRowCm := If( Upper( hb_defaultValue( cUnits, "PT" ) ) == "CM", nRow, nRow * 2.54 / 72.0 )
   local nColCm := If( Upper( hb_defaultValue( cUnits, "PT" ) ) == "CM", nCol, nCol * 2.54 / 72.0 )
   local nSize  := If( HB_ISARRAY( oFont ), oFont[ 2 ], 10 )
   local nId    := If( HB_ISARRAY( oFont ), oFont[ 1 ], 0 )
   local nWMpt
   ::CmSay( nRowCm, nColCm, cText, oFont, nColor )
   nWMpt := Kr_Call( "remftopdf_kr_measure_text", HB_DYN_CTYPE_INT, ::hPdf, nId, PtToMpt( nSize ), cText )
   Kr_Call( "remftopdf_kr_add_url_link", HB_DYN_CTYPE_INT, ::hPdf, ;
            CmToMpt( nColCm ), CmToMpt( nRowCm ), Max( nWMpt, 10000 ), PtToMpt( nSize ), cUrl )
return Self

METHOD CmDrawBarcode( nTopCm, nLeftCm, nLineW, nLineH, cType, cCode, nFlags, nColor ) CLASS TKrillaPdfPure
   local hZebra
   hb_default( @nLineW, 1 )
   hb_default( @nColor, 0 )
   switch Upper( AllTrim( cType ) )
      case "CODE128" ; hZebra := hb_zebra_create_code128( cCode, nFlags ) ; exit
      case "EAN13"   ; hZebra := hb_zebra_create_ean13( cCode, nFlags )   ; exit
      case "QRCODE"  ; hZebra := hb_zebra_create_qrcode( cCode, nFlags )  ; nLineH := nLineW ; exit
   endswitch
   if hZebra != NIL
      if hb_zebra_geterror( hZebra ) == 0
         hb_default( @nLineH, 16 )
         hb_zebra_draw( hZebra, {| x, y, w, h | Kr_Call( "remftopdf_kr_draw_rect_ex", HB_DYN_CTYPE_INT, ::hPdf, ;
                        PtToMpt( x ), PtToMpt( y ), PtToMpt( w ), PtToMpt( h ), 0, nColor, nColor, 0, 255 ) }, ;
                        nLeftCm * 72.0 / 2.54, nTopCm * 72.0 / 2.54, nLineW, nLineH )
      endif
      hb_zebra_destroy( hZebra )
   endif
return Self

METHOD End() CLASS TKrillaPdfPure
   local nRet := -1
   if ! Empty( ::hPdf )
      nRet := Kr_Call( "remftopdf_kr_finish", HB_DYN_CTYPE_INT, ::hPdf )
      ::hPdf := NIL
      ::lPageOpen := .f.
   endif
return ( nRet == REMF_OK )
