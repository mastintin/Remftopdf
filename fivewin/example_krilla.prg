//----------------------------------------------------------------------------//
// Remftopdf + krilla - Ejemplo de uso en FiveWin (32 y 64 bits)
//
// Compilación orientativa con hbmk2 + FiveWin:
//   hbmk2 example_krilla.prg krillapdf.prg remftopdf.prg -lFiveH32 -lFiveHC32 -lhbzebra ...
//----------------------------------------------------------------------------//

#include "FiveWin.ch"

function Main()

   local oWnd

   DEFINE WINDOW oWnd TITLE "Remftopdf + krilla (FiveWin Sample)"

   @ 2, 3 BUTTON "Generar PDF con TKrillaPdf" SIZE 240, 36 OF oWnd ;
      ACTION GenerarPdfDemo()

   ACTIVATE WINDOW oWnd CENTERED

return nil

//----------------------------------------------------------------------------//

static function GenerarPdfDemo()

   local cPdfFile := cFilePath( GetModuleFileName( GetInstance() ) ) + "sample_krilla_fw.pdf"
   local oPdf, oFontReg, oFontBold, oFontBig, oFontWm
   local nRow, i

   oPdf := TKrillaPdf():New( cPdfFile, , , , .t. ) // .t. = abrir al finalizar
   if Empty( oPdf:hPdf )
      MsgStop( "No se pudo inicializar TKrillaPdf:" + CRLF + oPdf:cLastError, "Error" )
      return nil
   endif

   oPdf:SetMetadata( "Sample FiveWin TKrillaPdf", "FiveWin + Remftopdf", "Ejemplo vectorial sin impresora", "TKrillaPdf" )

   oFontReg  := oPdf:DefineFont( "Helvetica", 10 )
   oFontBold := oPdf:DefineFont( "Helvetica-Bold", 12 )
   oFontBig  := oPdf:DefineFont( "Helvetica-Bold", 20 )
   oFontWm   := oPdf:DefineFont( "Helvetica-Bold", 48 )

   // --- Página 1: A4 Vertical ---
   oPdf:StartPage()

   oPdf:CmBoxColor( 1.2, 1.5, 2.8, 19.5, 0.5, nRgb( 235, 242, 250 ) )
   oPdf:CmSay( 1.65, 2.0, "Ejemplo FiveWin + TKrillaPdf (krilla)", oFontBig, , nRgb( 20, 60, 120 ) )

   oPdf:CmRoundBox( 3.3, 1.5, 6.4, 19.5, 8, 8, 0.8, nRgb( 160, 180, 200 ), nRgb( 250, 252, 255 ) )
   oPdf:CmSay( 3.8, 2.0, "Generación directa de PDF vectorial sin impresoras virtuales", oFontBold )
   oPdf:CmSay( 4.5, 2.0, "Soporte UTF-8 completo: á é í ó ú ñ Ñ € © ®", oFontReg )
   oPdf:SetURLLink( 5.3, 2.0, "Repositorio Remftopdf en GitHub", "https://github.com/mastintin/Remftopdf", oFontReg, nRgb( 0, 90, 200 ), "CM" )
   oPdf:SetPageLink( 5.3, 13.0, "Ir a Página 2 ->", 2, oFontBold, nRgb( 180, 30, 30 ), "CM" )

   oPdf:CmCircle( 8.5, 3.0, 1.0, 1.2, nRgb( 20, 100, 160 ), nRgb( 210, 235, 255 ), 200 )
   oPdf:CmSay( 8.3, 19.0, "Total documento: 1.234,56 €", oFontBold, , 0, , 1 )

   oPdf:Watermark( "MUESTRA", oFontWm, nRgb( 180, 180, 180 ), 75, 45 )

   oPdf:EndPage()

   // --- Página 2: A4 Apaisada + Códigos de barras vectoriales ---
   oPdf:SetLandscape()
   oPdf:StartPage()

   oPdf:CmSay( 1.5, 1.5, "Página 2 - Apaisada + QR y Code128 Vectoriales", oFontBold, , nRgb( 20, 60, 120 ) )
   oPdf:CmLine( 2.3, 1.5, 2.3, 28.0, 0.8, nRgb( 100, 100, 100 ) )

   nRow := 3.0
   for i := 1 to 5
      oPdf:CmSay( nRow, 2.0, "Concepto de ejemplo nº " + hb_NToS( i ), oFontReg )
      oPdf:CmSay( nRow, 18.0, Transform( i * 100.00, "99,999.99" ) + " €", oFontReg, , 0, , 1 )
      nRow += 0.7
   next

   oPdf:CmDrawBarcode( 8.0, 2.0, 2.5, 2.5, "QRCODE", "https://github.com/mastintin/Remftopdf" )
   oPdf:CmDrawBarcode( 8.5, 8.0, 1.2, 40, "CODE128", "FIVEWIN-KRILLA" )

   oPdf:EndPage()

   if ! oPdf:End()
      MsgStop( "Error al generar PDF:" + CRLF + oPdf:cLastError, "Error" )
   endif

return nil
