//----------------------------------------------------------------------------//
// Ejemplo de integración de Remftopdf con el visualizador de impresión FiveWin
//----------------------------------------------------------------------------//

#include "FiveWin.ch"

function Main()

   local oPrn, oFont
   local cPdf := "factura_vectorial.pdf"

   // 1) Registrar nuestro generador vectorial como backend PDF de FiveWin Preview
   //    Nota: rpreview.prg pasa oPreview (TPreview) como primer argumento a bSaveAsPDF.
   //    FWSavePreviewToVectorPDF acepta tanto oPreview como oPreview:oDevice.
   TPreview():bSaveAsPDF := { | oPreview, cFile, lOpen | ;
      FWSavePreviewToVectorPDF( oPreview, cFile, lOpen ) }

   // 2) Crear un documento de prueba con PRINT ... PREVIEW
   PRINT oPrn NAME "Factura Vectorial FiveWin" PREVIEW
      DEFINE FONT oFont NAME "Arial" SIZE 0, -14 BOLD OF oPrn

      PAGE
         oPrn:Box( 200, 200, 900, 2200 )
         oPrn:Say( 300, 300, "FACTURA N.º 2026-0001 (Texto 100% seleccionable)", oFont )
         oPrn:Say( 500, 300, "Generado con Direct2D ID2D1PrintControl desde EMF de FiveWin", oFont )
      ENDPAGE

      PAGE
         oPrn:Say( 300, 300, "Segunda página vectorial sin rasterización a bitmap", oFont )
      ENDPAGE
   ENDPRINT

   RELEASE FONT oFont

   // 3) También puedes convertir manualmente cualquier lista de EMFs sin abrir preview:
   //    FW_RemfToPdf( { "pagina1.emf", "pagina2.emf" }, cPdf )
   //
   // 4) O usar la API incremental página a página:
   //    oPdf := TRemfToPdf():New( cPdf )
   //    oPdf:AddEmf( "pagina1.emf" )
   //    oPdf:AddEmf( "pagina2.emf" )
   //    oPdf:Finish()

   RemfToPdf_Free()

return nil
