//----------------------------------------------------------------------------//
// Remftopdf - Demo ejecutable en Harbour puro (32 y 64 bits)
//
// 1. Genera 3 archivos .EMF reales a 600 DPI simulando la salida exacta de
//    TPrinter / TPreview en FiveWin:
//      - Pagina 1 (A4 Vertical)   : Factura comercial con cajas, lineas,
//                                   filas cebreadas y columnas alineadas a derecha.
//      - Pagina 2 (A4 Horizontal) : Informe con grafico vectorial de barras,
//                                   curva Bezier, lineas discontinuas y texto rotado 90 grados.
//      - Pagina 3 (A4 Vertical)   : Albaran mixto con sello bitmap (StretchDIBits)
//                                   combinado con texto y tablas 100% vectoriales.
// 2. Convierte los .EMF a PDF vectorial nativo llamando a remftopdf32/64.dll
//    tanto con la API de lista directa como con la API de sesion incremental.
//
// Compilacion con Harbour + MSVC:
//   hbmk2 demo.hbp -oremftopdf_demo64.exe
//----------------------------------------------------------------------------//

#define CRLF Chr( 13 ) + Chr( 10 )

procedure Main( cOutDir, cFlag )

   local cEmf1, cEmf2, cEmf3
   local cPdfList, cPdfSess
   local cPrinter, cVer
   local nRet, pSess
   local nSecStart
   local lCiMode := .f.
   local lOpenPdf := .f.

   if Empty( cOutDir )
      cOutDir := "salida_demo"
   elseif Lower( cOutDir ) == "--ci"
      cOutDir := "salida_demo"
      lCiMode := .t.
   elseif Lower( cOutDir ) == "--open"
      cOutDir := "salida_demo"
      lOpenPdf := .t.
   endif

   if ! Empty( cFlag )
      if Lower( cFlag ) == "--ci"
         lCiMode := .t.
      elseif Lower( cFlag ) == "--open"
         lOpenPdf := .t.
      endif
   endif

   if ! hb_DirExists( cOutDir )
      hb_DirBuild( cOutDir )
   endif

   OutStd( "==============================================================" + CRLF )
   OutStd( " Remftopdf - Demo Harbour (" + If( IsExe64(), "64 bits", "32 bits" ) + ")" + CRLF )
   OutStd( "==============================================================" + CRLF )

   if ! Remf_LoadDll()
      OutErr( "ERROR: No se encontro remftopdf32.dll / remftopdf64.dll / remftopdf.dll" + CRLF )
      ErrorLevel( 1 )
      return
   endif

   cVer := Remf_Version()
   cPrinter := Remf_FindPdfPrinter()

   OutStd( "DLL cargada correctamente. Version : " + cVer + CRLF )
   if Empty( cPrinter )
      OutErr( "AVISO: No se detecto 'Microsoft Print to PDF': " + Remf_LastError() + CRLF )
      ErrorLevel( 2 )
      return
   endif
   OutStd( "Impresora PDF vectorial detectada  : " + cPrinter + CRLF + CRLF )

   cEmf1 := cOutDir + hb_ps() + "pagina1_factura_vertical.emf"
   cEmf2 := cOutDir + hb_ps() + "pagina2_grafico_horizontal.emf"
   cEmf3 := cOutDir + hb_ps() + "pagina3_albaran_con_logo.emf"

   OutStd( "[1/3] Generando EMFs de prueba (600 DPI, estilo FiveWin TPrinter)..." + CRLF )

   if ! GenSampleInvoiceEmf( cEmf1 )
      OutErr( "ERROR generando " + cEmf1 + CRLF )
      ErrorLevel( 3 )
      return
   endif
   OutStd( "  -> " + cEmf1 + " (" + LTrim( Str( hb_vfSize( cEmf1 ) ) ) + " bytes)" + CRLF )

   if ! GenSampleLandscapeChartEmf( cEmf2 )
      OutErr( "ERROR generando " + cEmf2 + CRLF )
      ErrorLevel( 3 )
      return
   endif
   OutStd( "  -> " + cEmf2 + " (" + LTrim( Str( hb_vfSize( cEmf2 ) ) ) + " bytes)" + CRLF )

   if ! GenSampleMixedLogoEmf( cEmf3 )
      OutErr( "ERROR generando " + cEmf3 + CRLF )
      ErrorLevel( 3 )
      return
   endif
   OutStd( "  -> " + cEmf3 + " (" + LTrim( Str( hb_vfSize( cEmf3 ) ) ) + " bytes)" + CRLF + CRLF )

   // -----------------------------------------------------------------------
   // PRUEBA A: API Directa (lista de EMFs -> PDF multipagina mixto V + H + V)
   // -----------------------------------------------------------------------
   cPdfList := cOutDir + hb_ps() + "demo_factura_completa.pdf"
   FErase( cPdfList )

   OutStd( "[2/3] Exportando PDF multipagina con remftopdf_convert_emf_list()..." + CRLF )
   nSecStart := Seconds()
   nRet := Remf_ConvertList( cEmf1 + ";" + cEmf2 + ";" + cEmf3, cPdfList, "", 300 )

   if nRet != 0
      OutErr( "ERROR (" + LTrim( Str( nRet ) ) + "): " + Remf_LastError() + CRLF )
      ErrorLevel( 4 )
      return
   endif

   OutStd( "  -> OK en " + LTrim( Str( Seconds() - nSecStart, 6, 2 ) ) + " s: " + ;
           cPdfList + " (" + LTrim( Str( hb_vfSize( cPdfList ) ) ) + " bytes)" + CRLF + CRLF )

   // -----------------------------------------------------------------------
   // PRUEBA B: API de Sesion Incremental (Create -> AddEmf -> Finish)
   // -----------------------------------------------------------------------
   cPdfSess := cOutDir + hb_ps() + "demo_sesion_incremental.pdf"
   FErase( cPdfSess )

   OutStd( "[3/3] Exportando PDF paso a paso con sesion incremental..." + CRLF )
   nSecStart := Seconds()

   pSess := Remf_SessionCreate( cPdfSess, "", 300 )
   if Empty( pSess )
      OutErr( "ERROR creando sesion: " + Remf_LastError() + CRLF )
      ErrorLevel( 5 )
      return
   endif

   if Remf_SessionAddEmf( pSess, cEmf1 ) != 0 .or. ;
      Remf_SessionAddEmf( pSess, cEmf2 ) != 0 .or. ;
      Remf_SessionAddEmf( pSess, cEmf3 ) != 0
      OutErr( "ERROR anadiendo EMF a la sesion: " + Remf_LastError() + CRLF )
      Remf_SessionCancel( pSess )
      ErrorLevel( 6 )
      return
   endif

   if Remf_SessionFinish( pSess ) != 0
      OutErr( "ERROR cerrando sesion PDF: " + Remf_LastError() + CRLF )
      ErrorLevel( 7 )
      return
   endif

   OutStd( "  -> OK en " + LTrim( Str( Seconds() - nSecStart, 6, 2 ) ) + " s: " + ;
           cPdfSess + " (" + LTrim( Str( hb_vfSize( cPdfSess ) ) ) + " bytes)" + CRLF + CRLF )

   OutStd( "EXITO TOTAL: PDFs vectoriales nativos generados sin rasterizacion." + CRLF )

   if lOpenPdf .and. ! lCiMode
      Remf_OpenFile( cPdfList )
   endif

   Remf_UnloadDll()

return

//----------------------------------------------------------------------------//
// Bloque C nativo:
//  1) Enlace dinamico con remftopdf32.dll / remftopdf64.dll / remftopdf.dll
//  2) Generadores GDI reales a 600 DPI (identicos a TPrinter de FiveWin)
//----------------------------------------------------------------------------//
#pragma BEGINDUMP

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <stdio.h>
#include "hbapi.h"

#ifndef CLEARTYPE_QUALITY
   #define CLEARTYPE_QUALITY 5
#endif

typedef const char* (__stdcall *PFN_VERSION)( void );
typedef HB_I32      (__stdcall *PFN_LAST_ERROR)( char*, HB_U32 );
typedef HB_I32      (__stdcall *PFN_FIND_PRINTER)( char*, HB_U32 );
typedef HB_I32      (__stdcall *PFN_CONVERT_LIST)( const char*, const char*, const char*, HB_U32 );
typedef void*       (__stdcall *PFN_SESS_CREATE)( const char*, const char*, HB_U32 );
typedef HB_I32      (__stdcall *PFN_SESS_ADD)( void*, const char* );
typedef HB_I32      (__stdcall *PFN_SESS_FINISH)( void* );
typedef void        (__stdcall *PFN_SESS_CANCEL)( void* );

static HMODULE          s_hDll         = NULL;
static PFN_VERSION      s_pfnVersion   = NULL;
static PFN_LAST_ERROR   s_pfnLastErr   = NULL;
static PFN_FIND_PRINTER s_pfnFindPrn   = NULL;
static PFN_CONVERT_LIST s_pfnConvList  = NULL;
static PFN_SESS_CREATE  s_pfnSessNew   = NULL;
static PFN_SESS_ADD     s_pfnSessAdd   = NULL;
static PFN_SESS_FINISH  s_pfnSessEnd   = NULL;
static PFN_SESS_CANCEL  s_pfnSessAbort = NULL;

HB_FUNC( ISEXE64 )
{
   hb_retl( sizeof( void* ) == 8 );
}

HB_FUNC( REMF_LOADDLL )
{
   if( s_hDll == NULL )
   {
#if defined( _WIN64 )
      s_hDll = LoadLibraryA( "remftopdf64.dll" );
      if( s_hDll == NULL )
         s_hDll = LoadLibraryA( "remftopdf64_standalone.dll" );
#else
      s_hDll = LoadLibraryA( "remftopdf32.dll" );
      if( s_hDll == NULL )
         s_hDll = LoadLibraryA( "remftopdf32_standalone.dll" );
#endif
      if( s_hDll == NULL )
         s_hDll = LoadLibraryA( "remftopdf.dll" );
   }

   if( s_hDll == NULL )
   {
      hb_retl( HB_FALSE );
      return;
   }

   s_pfnVersion   = ( PFN_VERSION )      GetProcAddress( s_hDll, "remftopdf_version" );
   s_pfnLastErr   = ( PFN_LAST_ERROR )   GetProcAddress( s_hDll, "remftopdf_last_error" );
   s_pfnFindPrn   = ( PFN_FIND_PRINTER ) GetProcAddress( s_hDll, "remftopdf_find_pdf_printer" );
   s_pfnConvList  = ( PFN_CONVERT_LIST ) GetProcAddress( s_hDll, "remftopdf_convert_emf_list" );
   s_pfnSessNew   = ( PFN_SESS_CREATE )  GetProcAddress( s_hDll, "remftopdf_session_create" );
   s_pfnSessAdd   = ( PFN_SESS_ADD )     GetProcAddress( s_hDll, "remftopdf_session_add_emf" );
   s_pfnSessEnd   = ( PFN_SESS_FINISH )  GetProcAddress( s_hDll, "remftopdf_session_finish" );
   s_pfnSessAbort = ( PFN_SESS_CANCEL )  GetProcAddress( s_hDll, "remftopdf_session_cancel" );

   hb_retl( s_pfnVersion && s_pfnLastErr && s_pfnFindPrn &&
            s_pfnConvList && s_pfnSessNew && s_pfnSessAdd &&
            s_pfnSessEnd && s_pfnSessAbort );
}

HB_FUNC( REMF_UNLOADDLL )
{
   if( s_hDll != NULL )
   {
      FreeLibrary( s_hDll );
      s_hDll = NULL;
   }
}

HB_FUNC( REMF_VERSION )
{
   hb_retc( s_pfnVersion ? s_pfnVersion() : "" );
}

HB_FUNC( REMF_LASTERROR )
{
   char buf[ 1024 ] = { 0 };
   HB_I32 n = s_pfnLastErr ? s_pfnLastErr( buf, sizeof( buf ) ) : 0;
   hb_retclen( buf, n > 0 ? n : 0 );
}

HB_FUNC( REMF_FINDPDFPRINTER )
{
   char buf[ 256 ] = { 0 };
   HB_I32 n = s_pfnFindPrn ? s_pfnFindPrn( buf, sizeof( buf ) ) : 0;
   hb_retclen( buf, n > 0 ? n : 0 );
}

HB_FUNC( REMF_CONVERTLIST )
{
   const char* szEmfs = hb_parc( 1 );
   const char* szPdf  = hb_parc( 2 );
   const char* szPrn  = hb_parc( 3 );
   HB_U32      nDpi   = ( HB_U32 ) hb_parni( 4 );

   if( ! s_pfnConvList || ! szEmfs || ! szPdf )
   {
      hb_retni( -1 );
      return;
   }
   hb_retni( s_pfnConvList( szEmfs, szPdf, ( szPrn && *szPrn ) ? szPrn : NULL, nDpi ) );
}

HB_FUNC( REMF_SESSIONCREATE )
{
   const char* szPdf = hb_parc( 1 );
   const char* szPrn = hb_parc( 2 );
   HB_U32      nDpi  = ( HB_U32 ) hb_parni( 3 );

   if( ! s_pfnSessNew || ! szPdf )
   {
      hb_retptr( NULL );
      return;
   }
   hb_retptr( s_pfnSessNew( szPdf, ( szPrn && *szPrn ) ? szPrn : NULL, nDpi ) );
}

HB_FUNC( REMF_SESSIONADDEMF )
{
   void*       pSess = hb_parptr( 1 );
   const char* szEmf = hb_parc( 2 );
   hb_retni( ( s_pfnSessAdd && pSess && szEmf ) ? s_pfnSessAdd( pSess, szEmf ) : -1 );
}

HB_FUNC( REMF_SESSIONFINISH )
{
   void* pSess = hb_parptr( 1 );
   hb_retni( ( s_pfnSessEnd && pSess ) ? s_pfnSessEnd( pSess ) : -1 );
}

HB_FUNC( REMF_SESSIONCANCEL )
{
   void* pSess = hb_parptr( 1 );
   if( s_pfnSessAbort && pSess )
      s_pfnSessAbort( pSess );
}

HB_FUNC( REMF_OPENFILE )
{
   const char* szFile = hb_parc( 1 );
   if( szFile )
      ShellExecuteA( NULL, "open", szFile, NULL, NULL, SW_SHOWNORMAL );
}

/* Helper para crear un HDC de metafile escalado a 600 DPI logicos sobre el frame fisico */
static HDC Create600DpiEmf( const char* szPath, int widthMm100, int heightMm100, int pagePxW, int pagePxH )
{
   RECT rcFrame;
   HDC hdcRef = GetDC( NULL );
   HDC hdcEmf;
   int refDpiX = GetDeviceCaps( hdcRef, LOGPIXELSX );
   int refDpiY = GetDeviceCaps( hdcRef, LOGPIXELSY );

   rcFrame.left   = 0;
   rcFrame.top    = 0;
   rcFrame.right  = widthMm100;
   rcFrame.bottom = heightMm100;

   hdcEmf = CreateEnhMetaFileA( hdcRef, szPath, &rcFrame, "FiveWin Harbour Demo\0Factura\0" );
   ReleaseDC( NULL, hdcRef );

   if( hdcEmf != NULL )
   {
      int physPxW = ( int ) ( ( double ) widthMm100  / 2540.0 * refDpiX + 0.5 );
      int physPxH = ( int ) ( ( double ) heightMm100 / 2540.0 * refDpiY + 0.5 );
      SetMapMode( hdcEmf, MM_ANISOTROPIC );
      SetWindowOrgEx( hdcEmf, 0, 0, NULL );
      SetWindowExtEx( hdcEmf, pagePxW, pagePxH, NULL );
      SetViewportOrgEx( hdcEmf, 0, 0, NULL );
      SetViewportExtEx( hdcEmf, physPxW, physPxH, NULL );
      SetBkMode( hdcEmf, TRANSPARENT );
   }
   return hdcEmf;
}

static HFONT MakeFont600( int heightPx, int weight, BOOL bItalic, BOOL bUnderline, int escapement, const wchar_t* face )
{
   return CreateFontW(
      -heightPx, 0, escapement, escapement, weight,
      bItalic ? TRUE : FALSE,
      bUnderline ? TRUE : FALSE,
      FALSE, DEFAULT_CHARSET,
      OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
      DEFAULT_PITCH | FF_SWISS, face );
}

static void DrawWText( HDC hdc, int x, int y, const wchar_t* text )
{
   TextOutW( hdc, x, y, text, ( int ) lstrlenW( text ) );
}

/* --------------------------------------------------------------------------
 * PAGINA 1: Factura comercial A4 Vertical (4960 x 7016 unidades @ 600 DPI)
 * -------------------------------------------------------------------------- */
HB_FUNC( GENSAMPLEINVOICEEMF )
{
   const char* szPath = hb_parc( 1 );
   HDC hdc = Create600DpiEmf( szPath, 21000, 29700, 4960, 7016 );
   HPEN hPenNavy, hPenGray, hOldPen;
   HBRUSH hBrHeader, hBrZebra, hBrWhite, hBrNull, hOldBrush;
   HFONT hFontTitle, hFontSub, hFontBold, hFontNorm, hFontSmall, hOldFont;
   int i, yRow;

   const wchar_t* items[][ 4 ] = {
      { L"LIC-FW64", L"Licencia Desarrollo FiveWin + Harbour 64-bit",    L"2",   L"450,00 EUR" },
      { L"MOD-PDF",  L"Modulo Exportacion PDF Vectorial ID2D1PrintCtrl", L"1",   L"280,00 EUR" },
      { L"SOP-ANU",  L"Soporte Tecnico Prioritario y Actualizaciones",   L"1",   L"190,00 EUR" },
      { L"FOR-REM",  L"Sesion Formacion Integracion rpreview.prg (4h)",  L"4",    L"75,00 EUR" },
      { L"MIG-3264", L"Auditoria Migracion Aplicaciones 32 -> 64 bits",  L"1",   L"320,00 EUR" }
   };

   if( ! hdc )
   {
      hb_retl( HB_FALSE );
      return;
   }

   hPenNavy   = CreatePen( PS_SOLID, 6, RGB( 22, 58, 112 ) );
   hPenGray   = CreatePen( PS_SOLID, 2, RGB( 180, 190, 205 ) );
   hBrHeader  = CreateSolidBrush( RGB( 22, 58, 112 ) );
   hBrZebra   = CreateSolidBrush( RGB( 241, 245, 251 ) );
   hBrWhite   = CreateSolidBrush( RGB( 255, 255, 255 ) );
   hBrNull    = ( HBRUSH ) GetStockObject( NULL_BRUSH );

   hFontTitle = MakeFont600( 130, FW_BOLD,   FALSE, FALSE, 0, L"Arial" );
   hFontSub   = MakeFont600(  72, FW_BOLD,   FALSE, FALSE, 0, L"Arial" );
   hFontBold  = MakeFont600(  58, FW_BOLD,   FALSE, FALSE, 0, L"Arial" );
   hFontNorm  = MakeFont600(  54, FW_NORMAL, FALSE, FALSE, 0, L"Arial" );
   hFontSmall = MakeFont600(  44, FW_NORMAL, TRUE,  TRUE,  0, L"Arial" );

   /* Cabecera corporativa azul oscuro */
   hOldPen   = ( HPEN )   SelectObject( hdc, hPenNavy );
   hOldBrush = ( HBRUSH ) SelectObject( hdc, hBrHeader );
   Rectangle( hdc, 250, 220, 4710, 780 );

   /* Icono vectorial en cabecera */
   SelectObject( hdc, hBrWhite );
   Ellipse( hdc, 330, 310, 690, 670 );
   SelectObject( hdc, hBrHeader );
   Ellipse( hdc, 410, 390, 610, 590 );

   SetTextColor( hdc, RGB( 255, 255, 255 ) );
   hOldFont = ( HFONT ) SelectObject( hdc, hFontTitle );
   DrawWText( hdc, 780, 310, L"FACTURA VECTORIAL" );
   SelectObject( hdc, hFontNorm );
   DrawWText( hdc, 785, 500, L"Generada desde Harbour -> EMF -> Direct2D ID2D1PrintControl (Texto seleccionable)" );

   /* Cajas de Emisor y Cliente */
   SelectObject( hdc, hPenGray );
   SelectObject( hdc, hBrNull );
   RoundRect( hdc, 250, 900, 2400, 1650, 50, 50 );
   RoundRect( hdc, 2560, 900, 4710, 1650, 50, 50 );

   SetTextColor( hdc, RGB( 22, 58, 112 ) );
   SelectObject( hdc, hFontSub );
   DrawWText( hdc, 320, 955, L"EMISOR" );
   DrawWText( hdc, 2630, 955, L"CLIENTE / DATOS FACTURA" );

   SetTextColor( hdc, RGB( 35, 35, 35 ) );
   SelectObject( hdc, hFontNorm );
   DrawWText( hdc, 320, 1080, L"Soluciones FiveWin & Rust S.L." );
   DrawWText( hdc, 320, 1175, L"NIF: B-12345678  -  Madrid (Espa\x00F1a)" );
   DrawWText( hdc, 320, 1270, L"Avda. de la Innovaci\x00F3n, 42 - Planta 3\x00AA" );
   DrawWText( hdc, 320, 1365, L"soporte@remftopdf.example" );

   DrawWText( hdc, 2630, 1080, L"Factura N.\x00BA :  FAC-2026/00184" );
   DrawWText( hdc, 2630, 1175, L"Fecha emisi\x00F3n:  06/12/2026" );
   DrawWText( hdc, 2630, 1270, L"Cliente      :  Comercial Ib\x00E9rica de Software S.A." );
   DrawWText( hdc, 2630, 1365, L"CIF          :  A-87654321" );

   /* Cabecera de tabla */
   SelectObject( hdc, hPenNavy );
   SelectObject( hdc, hBrHeader );
   Rectangle( hdc, 250, 1820, 4710, 1980 );

   SetTextColor( hdc, RGB( 255, 255, 255 ) );
   SelectObject( hdc, hFontBold );
   SetTextAlign( hdc, TA_LEFT | TA_TOP );
   DrawWText( hdc, 300, 1865, L"CODIGO" );
   DrawWText( hdc, 900, 1865, L"DESCRIPCION DEL CONCEPTO" );
   SetTextAlign( hdc, TA_RIGHT | TA_TOP );
   DrawWText( hdc, 3650, 1865, L"CANT." );
   DrawWText( hdc, 4640, 1865, L"IMPORTE" );

   /* Filas de detalle con cebreado y columnas alineadas a derecha */
   yRow = 1980;
   for( i = 0; i < 5; i++ )
   {
      RECT rcRow = { 250, yRow, 4710, yRow + 170 };
      if( i % 2 == 1 )
      {
         SelectObject( hdc, hPenGray );
         SelectObject( hdc, hBrZebra );
         Rectangle( hdc, rcRow.left, rcRow.top, rcRow.right, rcRow.bottom );
      }
      else
      {
         SelectObject( hdc, hPenGray );
         SelectObject( hdc, hBrWhite );
         Rectangle( hdc, rcRow.left, rcRow.top, rcRow.right, rcRow.bottom );
      }

      SetTextColor( hdc, RGB( 30, 30, 30 ) );
      SelectObject( hdc, hFontBold );
      SetTextAlign( hdc, TA_LEFT | TA_TOP );
      DrawWText( hdc, 300, yRow + 50, items[ i ][ 0 ] );

      SelectObject( hdc, hFontNorm );
      DrawWText( hdc, 900, yRow + 50, items[ i ][ 1 ] );

      SetTextAlign( hdc, TA_RIGHT | TA_TOP );
      DrawWText( hdc, 3650, yRow + 50, items[ i ][ 2 ] );
      SelectObject( hdc, hFontBold );
      DrawWText( hdc, 4640, yRow + 50, items[ i ][ 3 ] );

      yRow += 170;
   }

   /* Cuadro resumen de Totales */
   SelectObject( hdc, hPenNavy );
   SelectObject( hdc, hBrZebra );
   RoundRect( hdc, 2900, 3050, 4710, 3780, 40, 40 );

   SetTextColor( hdc, RGB( 30, 30, 30 ) );
   SelectObject( hdc, hFontNorm );
   SetTextAlign( hdc, TA_LEFT | TA_TOP );
   DrawWText( hdc, 3000, 3130, L"Base Imponible:" );
   DrawWText( hdc, 3000, 3260, L"I.V.A. (21%):" );
   SetTextAlign( hdc, TA_RIGHT | TA_TOP );
   DrawWText( hdc, 4630, 3130, L"1.990,00 EUR" );
   DrawWText( hdc, 4630, 3260, L"  417,90 EUR" );

   MoveToEx( hdc, 3000, 3400, NULL );
   LineTo( hdc, 4630, 3400 );

   SetTextColor( hdc, RGB( 22, 58, 112 ) );
   SelectObject( hdc, hFontSub );
   SetTextAlign( hdc, TA_LEFT | TA_TOP );
   DrawWText( hdc, 3000, 3480, L"TOTAL FACTURA:" );
   SetTextAlign( hdc, TA_RIGHT | TA_TOP );
   DrawWText( hdc, 4630, 3480, L"2.407,90 EUR" );

   /* Pie subrayado */
   SetTextAlign( hdc, TA_LEFT | TA_TOP );
   SetTextColor( hdc, RGB( 90, 100, 115 ) );
   SelectObject( hdc, hFontSmall );
   DrawWText( hdc, 250, 6650, L"Prueba hacer zoom al 800% o buscar texto con Ctrl+F en este PDF: 0% bitmaps de pagina, 100% vectores Direct2D." );

   SelectObject( hdc, hOldFont );
   SelectObject( hdc, hOldPen );
   SelectObject( hdc, hOldBrush );

   DeleteObject( hFontTitle );
   DeleteObject( hFontSub );
   DeleteObject( hFontBold );
   DeleteObject( hFontNorm );
   DeleteObject( hFontSmall );
   DeleteObject( hPenNavy );
   DeleteObject( hPenGray );
   DeleteObject( hBrHeader );
   DeleteObject( hBrZebra );
   DeleteObject( hBrWhite );

   {
      HENHMETAFILE hEmf = CloseEnhMetaFile( hdc );
      if( hEmf )
      {
         DeleteEnhMetaFile( hEmf );
         hb_retl( HB_TRUE );
         return;
      }
   }
   hb_retl( HB_FALSE );
}

/* --------------------------------------------------------------------------
 * PAGINA 2: Informe A4 Horizontal (7016 x 4960 unidades @ 600 DPI)
 *           Barras vectoriales, curva Bezier, lineas discontinuas y texto 90 grados
 * -------------------------------------------------------------------------- */
HB_FUNC( GENSAMPLELANDSCAPECHARTEMF )
{
   const char* szPath = hb_parc( 1 );
   HDC hdc = Create600DpiEmf( szPath, 29700, 21000, 7016, 4960 );
   HPEN hPenAxis, hPenDash, hPenCurve, hOldPen;
   HBRUSH hBars[ 4 ], hOldBrush;
   HFONT hFontTitle, hFontVert, hFontLabel, hOldFont;
   int values[ 4 ] = { 1600, 2250, 1950, 2850 };
   const wchar_t* labels[ 4 ] = { L"T1 - Invierno", L"T2 - Primavera", L"T3 - Verano", L"T4 - Oto\x00F1o" };
   POINT bez[ 4 ] = { { 1550, 2600 }, { 2600, 1400 }, { 4200, 2400 }, { 5600, 1150 } };
   int i;

   if( ! hdc )
   {
      hb_retl( HB_FALSE );
      return;
   }

   hPenAxis   = CreatePen( PS_SOLID, 6, RGB( 40, 45, 55 ) );
   hPenDash   = CreatePen( PS_DASH,  2, RGB( 170, 180, 195 ) );
   hPenCurve  = CreatePen( PS_SOLID, 10, RGB( 210, 55, 45 ) );

   hBars[ 0 ] = CreateSolidBrush( RGB( 46, 117, 182 ) );
   hBars[ 1 ] = CreateSolidBrush( RGB( 84, 162, 75 ) );
   hBars[ 2 ] = CreateSolidBrush( RGB( 237, 155, 45 ) );
   hBars[ 3 ] = CreateSolidBrush( RGB( 112, 78, 160 ) );

   hFontTitle = MakeFont600( 110, FW_BOLD,   FALSE, FALSE,   0, L"Arial" );
   hFontVert  = MakeFont600(  64, FW_BOLD,   FALSE, FALSE, 900, L"Arial" );
   hFontLabel = MakeFont600(  58, FW_NORMAL, FALSE, FALSE,   0, L"Arial" );

   hOldPen   = ( HPEN )   SelectObject( hdc, hPenAxis );
   hOldBrush = ( HBRUSH ) SelectObject( hdc, GetStockObject( NULL_BRUSH ) );
   hOldFont  = ( HFONT )  SelectObject( hdc, hFontTitle );

   SetTextColor( hdc, RGB( 22, 58, 112 ) );
   DrawWText( hdc, 900, 260, L"PAGINA 2 (HORIZONTAL / LANDSCAPE) - GRAFICO VECTORIAL Y CURVA BEZIER" );

   /* Texto vertical rotado 90 grados en eje Y */
   SelectObject( hdc, hFontVert );
   SetTextColor( hdc, RGB( 60, 70, 85 ) );
   DrawWText( hdc, 420, 3550, L"Volumen Facturado (Miles EUR)" );

   /* Rejilla horizontal discontinua */
   SelectObject( hdc, hPenDash );
   for( i = 1; i <= 4; i++ )
   {
      int yGrid = 4000 - i * 700;
      MoveToEx( hdc, 900, yGrid, NULL );
      LineTo( hdc, 6400, yGrid );
   }

   /* Barras del grafico */
   SelectObject( hdc, hPenAxis );
   SelectObject( hdc, hFontLabel );
   for( i = 0; i < 4; i++ )
   {
      int xLeft  = 1250 + i * 1300;
      int xRight = xLeft + 650;
      int yTop   = 4000 - values[ i ];

      SelectObject( hdc, hBars[ i ] );
      Rectangle( hdc, xLeft, yTop, xRight, 4000 );

      SetTextAlign( hdc, TA_CENTER | TA_TOP );
      SetTextColor( hdc, RGB( 30, 30, 30 ) );
      DrawWText( hdc, ( xLeft + xRight ) / 2, 4080, labels[ i ] );
   }

   /* Ejes X e Y */
   MoveToEx( hdc, 900, 850, NULL );
   LineTo( hdc, 900, 4000 );
   LineTo( hdc, 6500, 4000 );

   /* Curva Bezier superpuesta */
   SelectObject( hdc, hPenCurve );
   PolyBezier( hdc, bez, 4 );

   SelectObject( hdc, hOldFont );
   SelectObject( hdc, hOldPen );
   SelectObject( hdc, hOldBrush );

   DeleteObject( hPenAxis );
   DeleteObject( hPenDash );
   DeleteObject( hPenCurve );
   for( i = 0; i < 4; i++ )
      DeleteObject( hBars[ i ] );
   DeleteObject( hFontTitle );
   DeleteObject( hFontVert );
   DeleteObject( hFontLabel );

   {
      HENHMETAFILE hEmf = CloseEnhMetaFile( hdc );
      if( hEmf )
      {
         DeleteEnhMetaFile( hEmf );
         hb_retl( HB_TRUE );
         return;
      }
   }
   hb_retl( HB_FALSE );
}

/* --------------------------------------------------------------------------
 * PAGINA 3: Pagina mixta A4 Vertical con sello DIB (StretchDIBits) + Vectores
 * -------------------------------------------------------------------------- */
HB_FUNC( GENSAMPLEMIXEDLOGOEMF )
{
   const char* szPath = hb_parc( 1 );
   HDC hdc = Create600DpiEmf( szPath, 21000, 29700, 4960, 7016 );
   BITMAPINFO bmi;
   HB_U32 pixels[ 32 * 32 ];
   int x, y;
   HPEN hPenBorder, hOldPen;
   HFONT hFontTitle, hFontBody, hOldFont;
   POINT star[ 5 ] = { { 4100, 650 }, { 4350, 1250 }, { 3780, 880 }, { 4420, 880 }, { 3850, 1250 } };

   if( ! hdc )
   {
      hb_retl( HB_FALSE );
      return;
   }

   /* Construir un pequeno logo/patron RGB de 32x32 en memoria (simulando oPrn:SayBitmap) */
   ZeroMemory( &bmi, sizeof( bmi ) );
   bmi.bmiHeader.biSize        = sizeof( BITMAPINFOHEADER );
   bmi.bmiHeader.biWidth       = 32;
   bmi.bmiHeader.biHeight      = 32;
   bmi.bmiHeader.biPlanes      = 1;
   bmi.bmiHeader.biBitCount    = 32;
   bmi.bmiHeader.biCompression = BI_RGB;

   for( y = 0; y < 32; y++ )
   {
      for( x = 0; x < 32; x++ )
      {
         int border = ( x < 3 || x >= 29 || y < 3 || y >= 29 );
         int diag   = ( ( x + y ) % 8 < 4 );
         pixels[ y * 32 + x ] = border ? 0x00163A70 : ( diag ? 0x002E75B6 : 0x00DCE8F5 );
      }
   }

   StretchDIBits( hdc, 300, 320, 520, 520, 0, 0, 32, 32,
                  pixels, &bmi, DIB_RGB_COLORS, SRCCOPY );

   hPenBorder = CreatePen( PS_SOLID, 5, RGB( 22, 58, 112 ) );
   hFontTitle = MakeFont600( 100, FW_BOLD,   FALSE, FALSE, 0, L"Arial" );
   hFontBody  = MakeFont600(  58, FW_NORMAL, FALSE, FALSE, 0, L"Courier New" );

   hOldPen  = ( HPEN )  SelectObject( hdc, hPenBorder );
   hOldFont = ( HFONT ) SelectObject( hdc, hFontTitle );

   SetTextColor( hdc, RGB( 22, 58, 112 ) );
   DrawWText( hdc, 920, 420, L"ALBARAN CON LOGO BITMAP + VECTORES" );

   SelectObject( hdc, hFontBody );
   SetTextColor( hdc, RGB( 30, 30, 30 ) );
   DrawWText( hdc, 920, 600, L"El cuadro izquierdo es un DIB (StretchDIBits)," );
   DrawWText( hdc, 920, 690, L"mientras este texto y el poligono siguen siendo" );
   DrawWText( hdc, 920, 780, L"100% vectoriales en el PDF final." );

   /* Poligono estrella con modo ALTERNATE */
   SetPolyFillMode( hdc, ALTERNATE );
   {
      HBRUSH hGold = CreateSolidBrush( RGB( 242, 183, 5 ) );
      HBRUSH hPrev = ( HBRUSH ) SelectObject( hdc, hGold );
      Polygon( hdc, star, 5 );
      SelectObject( hdc, hPrev );
      DeleteObject( hGold );
   }

   SelectObject( hdc, GetStockObject( NULL_BRUSH ) );
   Rectangle( hdc, 250, 250, 4710, 1500 );

   SelectObject( hdc, hOldFont );
   SelectObject( hdc, hOldPen );
   DeleteObject( hPenBorder );
   DeleteObject( hFontTitle );
   DeleteObject( hFontBody );

   {
      HENHMETAFILE hEmf = CloseEnhMetaFile( hdc );
      if( hEmf )
      {
         DeleteEnhMetaFile( hEmf );
         hb_retl( HB_TRUE );
         return;
      }
   }
   hb_retl( HB_FALSE );
}

#pragma ENDDUMP
