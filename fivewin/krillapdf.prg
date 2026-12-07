//----------------------------------------------------------------------------//
// KrillaPdf - FiveWin / Harbour Wrapper (32-bit & 64-bit)
// Generación directa de PDF mediante krilla (en remftopdf32.dll / remftopdf64.dll)
// Reemplazo moderno de THaruPDF / libhpdf con soporte UTF-8, PDF/A, adjuntos,
// enlaces URL/página, rotación, círculos, esquinas redondeadas y opacidad.
//----------------------------------------------------------------------------//

#include "FiveWin.ch"

#define REMF_OK 0

static hKrillaDll := 0
static s_hCustomFonts := {=>}

function KrillaAddFont( cFontName, cFileName )
   if ! Empty( cFontName ) .and. ! Empty( cFileName )
      s_hCustomFonts[ Lower( AllTrim( cFontName ) ) ] := AllTrim( cFileName )
   endif
return nil

static function CmToMpt( nCm )
return Int( Round( nCm * 72.0 / 2.54 * 1000.0, 0 ) )

static function PtToMpt( nPt )
return Int( Round( nPt * 1000.0, 0 ) )

//----------------------------------------------------------------------------//
CLASS TKrillaPdf

   DATA hPdf        INIT 0
   DATA cFileName   INIT ""
   DATA cLastError  INIT ""
   DATA lPageOpen   INIT .f.
   DATA lPreview    INIT .f.
   DATA nPageW_Pt   INIT 595.2756
   DATA nPageH_Pt   INIT 841.8898
   DATA lLandscape  INIT .f.

   METHOD New( cFileName, cPassword, cOwnerPassword, nPermission, lPreview ) CONSTRUCTOR
   METHOD StartPage( nWidthCm, nHeightCm )
   METHOD EndPage()
   METHOD SetPage( xSize )
   METHOD SetLandscape()
   METHOD SetPortrait()
   METHOD GoToPage( nPage )
   METHOD GoToEndPage()
   METHOD nPageCount()
   METHOD PageNo()
   METHOD SetTitle( cTitle )
   METHOD SetAuthor( cAuthor )
   METHOD SetSubject( cSubject )
   METHOD SetMetadata( cTitle, cAuthor, cSubject, cCreator )
   METHOD SetPdfA( nLevel )
   METHOD AttachFile( cFilePath, cMimeType, cDescription )
   METHOD SetPageLink( nRow, nCol, cText, nPage, oFont, nColor, cUnits, cAlign, lBorder, lColor )
   METHOD SetURLLink( nRow, nCol, cText, cUrl, oFont, nColor, cUnits, cAlign )
   METHOD SetCompression( cMode ) INLINE Self
   METHOD Cmtr2Pix( nRow, nCol )
   METHOD DefineFont( cFontName, nSize )
   METHOD Say( nRow, nCol, cText, oFont, nWidth, nClrText, nBkMode, nPad )
   METHOD CmSay( nRow, nCol, cText, oFont, nWidth, nClrText, nBkMode, nPad, nAlpha, nAngle )
   METHOD CmSayRotate( nRow, nCol, cText, oFont, nClrText, nAngle, nAlpha )
   METHOD Watermark( cText, oFont, nClrText, nAlpha, nAngle )
   METHOD SayText( nRow, nCol, cText, nWidth, nHeight, oFont, cAlign, nClrText, nClrBack, cUnits )
   METHOD TextInBoxCentered( nTop, cText, cmExRow, cmExCol, oFont, xPen, nColor )
   METHOD GetTextWidth( cText, oFont )
   METHOD GetTextHeight( cText, oFont )
   METHOD CmtrGetTextWidth( cText, oFont )
   METHOD nLogPixelX() INLINE 72
   METHOD nLogPixelY() INLINE 72
   METHOD nHorzSize()  INLINE ::nPageW_Pt
   METHOD nVertSize()  INLINE ::nPageH_Pt
   METHOD SayBitmap( nRow, nCol, cImageFile, nWidth, nHeight )
   METHOD CmSayBitmap( nRow, nCol, cImageFile, nWidth, nHeight )
   METHOD CmLine( nTop, nLeft, nBottom, nRight, xPen, nClr )
   METHOD CmBox( nTop, nLeft, nBottom, nRight, xPen, nColor, nBackColor, nAlpha )
   METHOD CmRoundBox( nTop, nLeft, nBottom, nRight, nWidth, nHeight, xPen, nColor, nBackColor, lFondo, nAlpha )
   MESSAGE CmRoundRect METHOD CmRoundBox
   METHOD CmBoxColor( nTop, nLeft, nBottom, nRight, xPen, nBackColor, nAlpha )
   METHOD CmRect( nTop, nLeft, nWidth, nHeight, nLineWidthPt, nClrStroke, nClrFill, nRadiusPt, nAlpha )
   METHOD Circle( nTop, nLeft, nRadio, xPen, nColor, nBackColor, nAlpha )
   METHOD CmCircle( nRowCm, nColCm, nRadioCm, xPen, nColor, nBackColor, nAlpha )
   METHOD DrawBarcode( nTop, nLeft, nLineWidth, nLineHeight, cType, cCode, nFlags, nColor )
   METHOD CmDrawBarcode( nTopCm, nLeftCm, nLineWidth, nLineHeight, cType, cCode, nFlags, nColor )
   METHOD End()
   METHOD Cancel()

ENDCLASS

METHOD New( cFileName, cPassword, cOwnerPassword, nPermission, lPreview ) CLASS TKrillaPdf

   HB_SYMBOL_UNUSED( cPassword )
   HB_SYMBOL_UNUSED( cOwnerPassword )
   HB_SYMBOL_UNUSED( nPermission )

   ::cFileName := cFileName
   ::lPreview  := ! Empty( lPreview )
   ::hPdf := 0

   hKrillaDll := RemfToPdf_Load()
   if hKrillaDll == 0
      ::cLastError := "No se pudo cargar remftopdf32/64.dll"
      return Self
   endif

   if Empty( cFileName )
      ::cLastError := "Nombre de archivo PDF vacío"
      return Self
   endif

   ::hPdf := _kr_create( cFileName, 0, 0 )
   if Empty( ::hPdf )
      ::cLastError := RemfToPdf_LastError()
   endif

return Self

METHOD SetPage( xSize ) CLASS TKrillaPdf

   local nW := 595.2756
   local nH := 841.8898

   if HB_ISCHAR( xSize )
      do case
      case Upper( xSize ) == "A3"
         nW := 841.8898; nH := 1190.5512
      case Upper( xSize ) == "A5"
         nW := 419.5276; nH := 595.2756
      case Upper( xSize ) == "LETTER"
         nW := 612.0; nH := 792.0
      otherwise // A4
         nW := 595.2756; nH := 841.8898
      endcase
   endif

   if ::lLandscape
      ::nPageW_Pt := Max( nW, nH )
      ::nPageH_Pt := Min( nW, nH )
   else
      ::nPageW_Pt := Min( nW, nH )
      ::nPageH_Pt := Max( nW, nH )
   endif

   if ! Empty( ::hPdf )
      _kr_set_default_size( ::hPdf, PtToMpt( ::nPageW_Pt ), PtToMpt( ::nPageH_Pt ) )
   endif

return Self

METHOD SetLandscape() CLASS TKrillaPdf

   local nMax := Max( ::nPageW_Pt, ::nPageH_Pt )
   local nMin := Min( ::nPageW_Pt, ::nPageH_Pt )

   ::lLandscape := .t.
   ::nPageW_Pt  := nMax
   ::nPageH_Pt  := nMin

   if ! Empty( ::hPdf )
      _kr_set_default_size( ::hPdf, PtToMpt( ::nPageW_Pt ), PtToMpt( ::nPageH_Pt ) )
   endif

return Self

METHOD SetPortrait() CLASS TKrillaPdf

   local nMax := Max( ::nPageW_Pt, ::nPageH_Pt )
   local nMin := Min( ::nPageW_Pt, ::nPageH_Pt )

   ::lLandscape := .f.
   ::nPageW_Pt  := nMin
   ::nPageH_Pt  := nMax

   if ! Empty( ::hPdf )
      _kr_set_default_size( ::hPdf, PtToMpt( ::nPageW_Pt ), PtToMpt( ::nPageH_Pt ) )
   endif

return Self

METHOD StartPage( nWidthCm, nHeightCm ) CLASS TKrillaPdf

   local nWMpt := If( HB_ISNUMERIC( nWidthCm ) .and. nWidthCm > 0, CmToMpt( nWidthCm ), PtToMpt( ::nPageW_Pt ) )
   local nHMpt := If( HB_ISNUMERIC( nHeightCm ) .and. nHeightCm > 0, CmToMpt( nHeightCm ), PtToMpt( ::nPageH_Pt ) )

   if ! Empty( ::hPdf )
      _kr_add_page( ::hPdf, nWMpt, nHMpt )
      ::lPageOpen := .t.
   endif

return Self

METHOD EndPage() CLASS TKrillaPdf

   ::lPageOpen := .f.

return Self

METHOD GoToPage( nPage ) CLASS TKrillaPdf

   if ! Empty( ::hPdf ) .and. HB_ISNUMERIC( nPage )
      _kr_goto_page( ::hPdf, nPage )
      ::lPageOpen := .t.
   endif

return Self

METHOD GoToEndPage() CLASS TKrillaPdf

   if ! Empty( ::hPdf )
      _kr_goto_page( ::hPdf, 0 )
      ::lPageOpen := .t.
   endif

return Self

METHOD nPageCount() CLASS TKrillaPdf
return If( ! Empty( ::hPdf ), _kr_page_count( ::hPdf ), 0 )

METHOD PageNo() CLASS TKrillaPdf
return If( ! Empty( ::hPdf ), _kr_current_page( ::hPdf ), 0 )

METHOD SetTitle( cTitle ) CLASS TKrillaPdf
return ::SetMetadata( cTitle, "", "", "" )

METHOD SetAuthor( cAuthor ) CLASS TKrillaPdf
return ::SetMetadata( "", cAuthor, "", "" )

METHOD SetSubject( cSubject ) CLASS TKrillaPdf
return ::SetMetadata( "", "", cSubject, "" )

METHOD SetMetadata( cTitle, cAuthor, cSubject, cCreator ) CLASS TKrillaPdf

   DEFAULT cTitle := "", cAuthor := "", cSubject := "", cCreator := ""

   if ! Empty( ::hPdf )
      _kr_set_metadata( ::hPdf, cTitle, cAuthor, cSubject, cCreator )
   endif

return Self

METHOD SetPdfA( nLevel ) CLASS TKrillaPdf

   DEFAULT nLevel := 2 // 2 = PDF/A-2b, 3 = PDF/A-3b

   if ! Empty( ::hPdf )
      _kr_set_pdfa( ::hPdf, nLevel )
   endif

return Self

METHOD AttachFile( cFilePath, cMimeType, cDescription ) CLASS TKrillaPdf

   DEFAULT cMimeType := "application/xml", cDescription := ""

   if ! Empty( ::hPdf ) .and. ! Empty( cFilePath )
      _kr_attach_file( ::hPdf, cFilePath, cMimeType, cDescription )
   endif

return Self

METHOD SetPageLink( nRow, nCol, cText, nPage, oFont, nColor, cUnits, cAlign, lBorder, lColor ) CLASS TKrillaPdf

   local nRowCm := If( ! Empty( cUnits ) .and. Upper( cUnits ) == "CM", nRow, nRow * 2.54 / 72.0 )
   local nColCm := If( ! Empty( cUnits ) .and. Upper( cUnits ) == "CM", nCol, nCol * 2.54 / 72.0 )
   local nW     := ::GetTextWidth( cText, oFont )
   local nH     := ::GetTextHeight( cText, oFont )

   HB_SYMBOL_UNUSED( cAlign )
   HB_SYMBOL_UNUSED( lBorder )
   HB_SYMBOL_UNUSED( lColor )

   if Empty( ::hPdf ) .or. Empty( cText )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   ::CmSay( nRowCm, nColCm, cText, oFont, , nColor )
   _kr_add_page_link( ::hPdf, CmToMpt( nColCm ), CmToMpt( nRowCm ), PtToMpt( nW ), PtToMpt( nH ), nPage )

return Self

METHOD SetURLLink( nRow, nCol, cText, cUrl, oFont, nColor, cUnits, cAlign ) CLASS TKrillaPdf

   local nRowCm := If( ! Empty( cUnits ) .and. Upper( cUnits ) == "CM", nRow, nRow * 2.54 / 72.0 )
   local nColCm := If( ! Empty( cUnits ) .and. Upper( cUnits ) == "CM", nCol, nCol * 2.54 / 72.0 )
   local nW     := ::GetTextWidth( cText, oFont )
   local nH     := ::GetTextHeight( cText, oFont )
   local nPad   := 0

   DEFAULT nColor := nRgb( 0, 0, 220 )

   if ! Empty( cAlign ) .and. HB_ISCHAR( cAlign )
      if "R" $ Upper( cAlign )
         nPad := 1
      elseif "C" $ Upper( cAlign )
         nPad := 2
      endif
   endif

   if Empty( ::hPdf ) .or. Empty( cText ) .or. Empty( cUrl )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   ::CmSay( nRowCm, nColCm, cText, oFont, , nColor, , nPad )
   _kr_add_url_link( ::hPdf, CmToMpt( nColCm ), CmToMpt( nRowCm ), PtToMpt( nW ), PtToMpt( nH ), cUrl )

return Self

METHOD Cmtr2Pix( nRow, nCol ) CLASS TKrillaPdf

   local nColPt := If( HB_ISNUMERIC( nCol ), nCol * 72.0 / 2.54, 0 )
   local nRowPt := If( HB_ISNUMERIC( nRow ), nRow * 72.0 / 2.54, 0 )

   nRow := nRowPt
   nCol := nColPt

return { nColPt, nRowPt }

METHOD DefineFont( cFontName, nSize ) CLASS TKrillaPdf

   local nFontId := 0
   local cKey

   DEFAULT cFontName := "Helvetica", nSize := 10

   cKey := Lower( AllTrim( cFontName ) )
   if hb_HHasKey( s_hCustomFonts, cKey )
      cFontName := s_hCustomFonts[ cKey ]
   endif

   if ! Empty( ::hPdf )
      nFontId := _kr_define_font( ::hPdf, cFontName )
      if nFontId < 0
         nFontId := 0
      endif
   endif

return { nFontId, nSize }

METHOD Say( nRow, nCol, cText, oFont, nWidth, nClrText, nBkMode, nPad ) CLASS TKrillaPdf

return ::CmSay( nRow * 2.54 / 72.0, nCol * 2.54 / 72.0, cText, oFont, nWidth, nClrText, nBkMode, nPad )

METHOD CmSay( nRow, nCol, cText, oFont, nWidth, nClrText, nBkMode, nPad, nAlpha, nAngle ) CLASS TKrillaPdf

   local nFontId   := 0
   local nSize     := 10
   local nAlign    := 0
   local nColor    := 0
   local nBaseline := 0
   local nOpac     := If( HB_ISNUMERIC( nAlpha ), nAlpha, 255 )
   local nAngMdeg  := If( HB_ISNUMERIC( nAngle ), Int( Round( nAngle * 1000.0, 0 ) ), 0 )

   HB_SYMBOL_UNUSED( nWidth )
   HB_SYMBOL_UNUSED( nBkMode )

   if Empty( ::hPdf ) .or. Empty( cText )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   if HB_ISARRAY( oFont ) .and. Len( oFont ) >= 2
      nFontId := oFont[ 1 ]
      nSize   := oFont[ 2 ]
   endif

   if HB_ISNUMERIC( nPad )
      nAlign := nPad
   endif

   if HB_ISNUMERIC( nClrText )
      nColor := nClrText
   endif

   nBaseline := CmToMpt( nRow ) + Int( Round( nSize * 800.0, 0 ) )
   _kr_draw_text_ex( ::hPdf, CmToMpt( nCol ), nBaseline, cValToChar( cText ), nFontId, PtToMpt( nSize ), nAlign, nColor, nOpac, nAngMdeg )

return Self

METHOD CmSayRotate( nRow, nCol, cText, oFont, nClrText, nAngle, nAlpha ) CLASS TKrillaPdf

   DEFAULT nAngle := 45, nAlpha := 255

return ::CmSay( nRow, nCol, cText, oFont, , nClrText, , 0, nAlpha, nAngle )

METHOD Watermark( cText, oFont, nClrText, nAlpha, nAngle ) CLASS TKrillaPdf

   local nCenterRowCm := ( ::nPageH_Pt * 2.54 / 72.0 ) * 0.5
   local nCenterColCm := ( ::nPageW_Pt * 2.54 / 72.0 ) * 0.5

   DEFAULT nClrText := nRgb( 180, 180, 180 ), nAlpha := 90, nAngle := 45

return ::CmSay( nCenterRowCm, nCenterColCm, cText, oFont, , nClrText, , 2, nAlpha, nAngle )

METHOD SayText( nRow, nCol, cText, nWidth, nHeight, oFont, cAlign, nClrText, nClrBack, cUnits ) CLASS TKrillaPdf

   local nPad      := 0
   local nRowCm    := If( ! Empty( cUnits ) .and. Upper( cUnits ) == "CM", nRow, nRow * 2.54 / 72.0 )
   local nColCm    := If( ! Empty( cUnits ) .and. Upper( cUnits ) == "CM", nCol, nCol * 2.54 / 72.0 )
   local nWidthCm  := If( HB_ISNUMERIC( nWidth ), If( ! Empty( cUnits ) .and. Upper( cUnits ) == "CM", nWidth, nWidth * 2.54 / 72.0 ), 0 )
   local nX        := nColCm
   local nSize     := 10
   local nStepCm
   local aLines, cLine

   HB_SYMBOL_UNUSED( nHeight )
   HB_SYMBOL_UNUSED( nClrBack )

   if HB_ISARRAY( oFont ) .and. Len( oFont ) >= 2
      nSize := oFont[ 2 ]
   endif
   nStepCm := nSize * 1.3 * 2.54 / 72.0

   if ! Empty( cAlign ) .and. HB_ISCHAR( cAlign )
      cAlign := Upper( cAlign )
      if "R" $ cAlign
         nPad := 1
         nX   := nColCm + nWidthCm
      elseif "C" $ cAlign
         nPad := 2
         nX   := nColCm + ( nWidthCm / 2 )
      endif
   endif

   aLines := hb_ATokens( StrTran( cValToChar( cText ), CRLF, Chr( 10 ) ), Chr( 10 ) )
   for each cLine in aLines
      if ! Empty( cLine )
         ::CmSay( nRowCm, nX, cLine, oFont, , nClrText, , nPad )
      endif
      nRowCm += nStepCm
   next

return Self

METHOD TextInBoxCentered( nTop, cText, cmExRow, cmExCol, oFont, xPen, nColor ) CLASS TKrillaPdf

   local nTextW  := ::CmtrGetTextWidth( cText, oFont )
   local nTextH  := ::GetTextHeight( cText, oFont ) * 2.54 / 72.0
   local nPageW  := ::nHorzSize() * 2.54 / 72.0
   local nLeft   := ( nPageW - nTextW ) / 2.0
   local nExR    := If( HB_ISNUMERIC( cmExRow ), cmExRow, 0.2 )
   local nExC    := If( HB_ISNUMERIC( cmExCol ), cmExCol, 0.2 )

   ::CmBox( nTop - nExR, nLeft - nExC, nTop + nTextH + nExR, nLeft + nTextW + nExC, xPen, nColor )
   ::CmSay( nTop, nLeft, cText, oFont, , nColor )

return Self

METHOD GetTextWidth( cText, oFont ) CLASS TKrillaPdf

   local nFontId := 0
   local nSize   := 10
   local nWMpt

   if HB_ISARRAY( oFont ) .and. Len( oFont ) >= 2
      nFontId := oFont[ 1 ]
      nSize   := oFont[ 2 ]
   endif

   if ! Empty( ::hPdf ) .and. ! Empty( cText )
      nWMpt := _kr_measure_text( ::hPdf, nFontId, PtToMpt( nSize ), cValToChar( cText ) )
      if nWMpt > 0
         return nWMpt / 1000.0
      endif
   endif

return Len( cValToChar( cText ) ) * nSize * 0.52

METHOD GetTextHeight( cText, oFont ) CLASS TKrillaPdf

   local nSize := 10

   HB_SYMBOL_UNUSED( cText )

   if HB_ISARRAY( oFont ) .and. Len( oFont ) >= 2
      nSize := oFont[ 2 ]
   endif

return nSize

METHOD CmtrGetTextWidth( cText, oFont ) CLASS TKrillaPdf

return ::GetTextWidth( cText, oFont ) * 2.54 / 72.0

METHOD SayBitmap( nRow, nCol, cImageFile, nWidth, nHeight ) CLASS TKrillaPdf

   local nRowCm := If( HB_ISNUMERIC( nRow ), nRow * 2.54 / 72.0, 0 )
   local nColCm := If( HB_ISNUMERIC( nCol ), nCol * 2.54 / 72.0, 0 )
   local nWCm   := If( HB_ISNUMERIC( nWidth ) .and. nWidth > 0, nWidth * 2.54 / 72.0, 0 )
   local nHCm   := If( HB_ISNUMERIC( nHeight ) .and. nHeight > 0, nHeight * 2.54 / 72.0, 0 )

return ::CmSayBitmap( nRowCm, nColCm, cImageFile, nWCm, nHCm )

METHOD CmSayBitmap( nRow, nCol, cImageFile, nWidth, nHeight ) CLASS TKrillaPdf

   local nWMpt := If( HB_ISNUMERIC( nWidth ) .and. nWidth > 0, CmToMpt( nWidth ), 0 )
   local nHMpt := If( HB_ISNUMERIC( nHeight ) .and. nHeight > 0, CmToMpt( nHeight ), 0 )

   if Empty( ::hPdf ) .or. Empty( cImageFile )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   _kr_draw_image( ::hPdf, CmToMpt( nCol ), CmToMpt( nRow ), nWMpt, nHMpt, cImageFile )

return Self

METHOD CmLine( nTop, nLeft, nBottom, nRight, xPen, nClr ) CLASS TKrillaPdf

   local nWidthPt := 0.5

   if HB_ISNUMERIC( xPen )
      nWidthPt := xPen
   elseif HB_ISOBJECT( xPen ) .and. __objHasData( xPen, "nWidth" )
      nWidthPt := xPen:nWidth
   endif

   DEFAULT nClr := 0

   if Empty( ::hPdf )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   _kr_draw_line( ::hPdf, CmToMpt( nLeft ), CmToMpt( nTop ), CmToMpt( nRight ), CmToMpt( nBottom ), PtToMpt( nWidthPt ), nClr )

return Self

METHOD CmBox( nTop, nLeft, nBottom, nRight, xPen, nColor, nBackColor, nAlpha ) CLASS TKrillaPdf

   local nWidthPt := 0.5
   local nStroke  := If( HB_ISNUMERIC( nColor ), nColor, 0 )
   local nFill    := If( HB_ISNUMERIC( nBackColor ), nBackColor, -1 )

   if HB_ISNUMERIC( xPen )
      nWidthPt := xPen
   elseif HB_ISOBJECT( xPen ) .and. __objHasData( xPen, "nWidth" )
      nWidthPt := xPen:nWidth
   endif

   ::CmRect( nTop, nLeft, nRight - nLeft, nBottom - nTop, nWidthPt, nStroke, nFill, 0, nAlpha )

return Self

METHOD CmRoundBox( nTop, nLeft, nBottom, nRight, nWidth, nHeight, xPen, nColor, nBackColor, lFondo, nAlpha ) CLASS TKrillaPdf

   local nWidthPt := 0.5
   local nStroke  := If( HB_ISNUMERIC( nColor ), nColor, 0 )
   local nFill    := If( HB_ISNUMERIC( nBackColor ), nBackColor, -1 )
   local nRadius  := 6

   HB_SYMBOL_UNUSED( lFondo )

   if HB_ISNUMERIC( xPen )
      nWidthPt := xPen
   elseif HB_ISOBJECT( xPen ) .and. __objHasData( xPen, "nWidth" )
      nWidthPt := xPen:nWidth
   endif

   if HB_ISNUMERIC( nWidth ) .and. nWidth > 0
      nRadius := Min( nWidth, If( HB_ISNUMERIC( nHeight ) .and. nHeight > 0, nHeight, nWidth ) ) * 0.25
   endif

   ::CmRect( nTop, nLeft, nRight - nLeft, nBottom - nTop, nWidthPt, nStroke, nFill, nRadius, nAlpha )

return Self

METHOD CmBoxColor( nTop, nLeft, nBottom, nRight, xPen, nBackColor, nAlpha ) CLASS TKrillaPdf

   local nWidthPt := 0.0

   if HB_ISNUMERIC( xPen )
      nWidthPt := xPen
   elseif HB_ISOBJECT( xPen ) .and. __objHasData( xPen, "nWidth" )
      nWidthPt := xPen:nWidth
   endif

   ::CmRect( nTop, nLeft, nRight - nLeft, nBottom - nTop, nWidthPt, 0, If( HB_ISNUMERIC( nBackColor ), nBackColor, -1 ), 0, nAlpha )

return Self

METHOD CmRect( nTop, nLeft, nWidth, nHeight, nLineWidthPt, nClrStroke, nClrFill, nRadiusPt, nAlpha ) CLASS TKrillaPdf

   DEFAULT nLineWidthPt := 0.5, nClrStroke := 0, nClrFill := -1, nRadiusPt := 0, nAlpha := 255

   if Empty( ::hPdf )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   _kr_draw_rect_ex( ::hPdf, CmToMpt( nLeft ), CmToMpt( nTop ), CmToMpt( nWidth ), CmToMpt( nHeight ), PtToMpt( nLineWidthPt ), nClrStroke, nClrFill, PtToMpt( nRadiusPt ), nAlpha )

return Self

METHOD Circle( nTop, nLeft, nRadio, xPen, nColor, nBackColor, nAlpha ) CLASS TKrillaPdf
return ::CmCircle( nTop * 2.54 / 72.0, nLeft * 2.54 / 72.0, nRadio * 2.54 / 72.0, xPen, nColor, nBackColor, nAlpha )

METHOD CmCircle( nRowCm, nColCm, nRadioCm, xPen, nColor, nBackColor, nAlpha ) CLASS TKrillaPdf

   local nWidthPt := 0.5
   local nStroke  := If( HB_ISNUMERIC( nColor ), nColor, 0 )
   local nFill    := If( HB_ISNUMERIC( nBackColor ), nBackColor, -1 )

   DEFAULT nAlpha := 255

   if HB_ISNUMERIC( xPen )
      nWidthPt := xPen
   elseif HB_ISOBJECT( xPen ) .and. __objHasData( xPen, "nWidth" )
      nWidthPt := xPen:nWidth
   endif

   if Empty( ::hPdf )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   _kr_draw_circle( ::hPdf, CmToMpt( nColCm ), CmToMpt( nRowCm ), CmToMpt( nRadioCm ), PtToMpt( nWidthPt ), nStroke, nFill, nAlpha )

return Self

METHOD CmDrawBarcode( nTopCm, nLeftCm, nLineWidth, nLineHeight, cType, cCode, nFlags, nColor ) CLASS TKrillaPdf

return ::DrawBarcode( nTopCm * 72.0 / 2.54, nLeftCm * 72.0 / 2.54, nLineWidth, nLineHeight, cType, cCode, nFlags, nColor )

METHOD DrawBarcode( nTop, nLeft, nLineWidth, nLineHeight, cType, cCode, nFlags, nColor ) CLASS TKrillaPdf

   local hZebra

   DEFAULT nLineWidth := 1, nColor := 0, cType := "CODE128"

   if Empty( ::hPdf ) .or. Empty( cCode )
      return Self
   endif

   if ! ::lPageOpen
      ::StartPage()
   endif

   switch Upper( AllTrim( cType ) )
      case "EAN13"      ; hZebra := hb_zebra_create_ean13( cCode, nFlags )      ; exit
      case "EAN8"       ; hZebra := hb_zebra_create_ean8( cCode, nFlags )       ; exit
      case "UPCA"       ; hZebra := hb_zebra_create_upca( cCode, nFlags )       ; exit
      case "UPCE"       ; hZebra := hb_zebra_create_upce( cCode, nFlags )       ; exit
      case "CODE39"     ; hZebra := hb_zebra_create_code39( cCode, nFlags )     ; exit
      case "ITF"        ; hZebra := hb_zebra_create_itf( cCode, nFlags )        ; exit
      case "MSI"        ; hZebra := hb_zebra_create_msi( cCode, nFlags )        ; exit
      case "CODABAR"    ; hZebra := hb_zebra_create_codabar( cCode, nFlags )    ; exit
      case "CODE93"     ; hZebra := hb_zebra_create_code93( cCode, nFlags )     ; exit
      case "CODE11"     ; hZebra := hb_zebra_create_code11( cCode, nFlags )     ; exit
      case "CODE128"    ; hZebra := hb_zebra_create_code128( cCode, nFlags )    ; exit
      case "PDF417"     ; hZebra := hb_zebra_create_pdf417( cCode, nFlags )     ; nLineHeight := nLineWidth * 3 ; exit
      case "DATAMATRIX" ; hZebra := hb_zebra_create_datamatrix( cCode, nFlags ) ; nLineHeight := nLineWidth     ; exit
      case "QRCODE"     ; hZebra := hb_zebra_create_qrcode( cCode, nFlags )     ; nLineHeight := nLineWidth     ; exit
   endswitch

   if hZebra != nil
      if hb_zebra_geterror( hZebra ) == 0
         if Empty( nLineHeight )
            nLineHeight := 16
         endif
         hb_zebra_draw( hZebra, {| x, y, w, h | _kr_draw_rect_ex( ::hPdf, PtToMpt( x ), PtToMpt( y ), PtToMpt( w ), PtToMpt( h ), 0, nColor, nColor, 0, 255 ) }, nLeft, nTop, nLineWidth, nLineHeight )
      endif
      hb_zebra_destroy( hZebra )
   endif

return Self

METHOD End() CLASS TKrillaPdf

   local nRet

   if Empty( ::hPdf )
      return .f.
   endif

   nRet := _kr_finish( ::hPdf )
   ::hPdf := 0
   ::lPageOpen := .f.

   if nRet != REMF_OK
      ::cLastError := RemfToPdf_LastError()
      return .f.
   endif

   if ::lPreview .and. File( ::cFileName )
      ShellExecute( 0, "open", ::cFileName, , , 1 )
   endif

return .t.

METHOD Cancel() CLASS TKrillaPdf

   if ! Empty( ::hPdf )
      _kr_cancel( ::hPdf )
      ::hPdf := 0
      ::lPageOpen := .f.
   endif

return nil

//----------------------------------------------------------------------------//
// Declaraciones DLL (stdcall / PASCAL)
//----------------------------------------------------------------------------//
DLL32 STATIC FUNCTION _kr_create( cPdf AS LPSTR, nWMpt AS LONG, nHMpt AS LONG ) AS PTR ;
      PASCAL FROM "remftopdf_kr_create" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_set_default_size( hSess AS PTR, nWMpt AS LONG, nHMpt AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_set_default_size" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_add_page( hSess AS PTR, nWMpt AS LONG, nHMpt AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_add_page" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_goto_page( hSess AS PTR, nPage AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_goto_page" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_page_count( hSess AS PTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_page_count" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_current_page( hSess AS PTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_current_page" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_set_metadata( hSess AS PTR, cTitle AS LPSTR, cAuthor AS LPSTR, cSubject AS LPSTR, cCreator AS LPSTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_set_metadata" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_set_pdfa( hSess AS PTR, nLevel AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_set_pdfa" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_attach_file( hSess AS PTR, cPath AS LPSTR, cMime AS LPSTR, cDesc AS LPSTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_attach_file" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_add_page_link( hSess AS PTR, nXMpt AS LONG, nYMpt AS LONG, nWMpt AS LONG, nHMpt AS LONG, nTarget AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_add_page_link" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_add_url_link( hSess AS PTR, nXMpt AS LONG, nYMpt AS LONG, nWMpt AS LONG, nHMpt AS LONG, cUrl AS LPSTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_add_url_link" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_define_font( hSess AS PTR, cFont AS LPSTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_define_font" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_measure_text( hSess AS PTR, nFontId AS LONG, nSizeMpt AS LONG, cText AS LPSTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_measure_text" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_draw_text_ex( hSess AS PTR, nXMpt AS LONG, nYMpt AS LONG, cText AS LPSTR, nFontId AS LONG, nSizeMpt AS LONG, nAlign AS LONG, nColor AS DWORD, nAlpha AS LONG, nAngleMdeg AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_draw_text_ex" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_draw_image( hSess AS PTR, nXMpt AS LONG, nYMpt AS LONG, nWMpt AS LONG, nHMpt AS LONG, cImg AS LPSTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_draw_image" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_draw_line( hSess AS PTR, nX1Mpt AS LONG, nY1Mpt AS LONG, nX2Mpt AS LONG, nY2Mpt AS LONG, nWMpt AS LONG, nColor AS DWORD ) AS LONG ;
      PASCAL FROM "remftopdf_kr_draw_line" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_draw_rect_ex( hSess AS PTR, nXMpt AS LONG, nYMpt AS LONG, nWMpt AS LONG, nHMpt AS LONG, nLineMpt AS LONG, nStroke AS DWORD, nFill AS LONG, nRadiusMpt AS LONG, nAlpha AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_draw_rect_ex" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_draw_circle( hSess AS PTR, nCxMpt AS LONG, nCyMpt AS LONG, nRMpt AS LONG, nLineMpt AS LONG, nStroke AS DWORD, nFill AS LONG, nAlpha AS LONG ) AS LONG ;
      PASCAL FROM "remftopdf_kr_draw_circle" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_finish( hSess AS PTR ) AS LONG ;
      PASCAL FROM "remftopdf_kr_finish" LIB hKrillaDll

DLL32 STATIC FUNCTION _kr_cancel( hSess AS PTR ) AS VOID ;
      PASCAL FROM "remftopdf_kr_cancel" LIB hKrillaDll
