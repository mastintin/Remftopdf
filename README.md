# Remftopdf

[![Build & Test Windows 32/64-bit](https://github.com/mastintin/Remftopdf/actions/workflows/ci.yml/badge.svg)](https://github.com/mastintin/Remftopdf/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Remftopdf** es una librería open-source escrita en **Rust** que genera DLLs nativas de Windows (**32 bits** y **64 bits**) para **FiveWin** y **Harbour**, reuniendo **dos motores PDF 100% vectoriales** en una sola DLL sin necesidad de enlazar ninguna `.lib`:

1. **Conversor EMF -> PDF Vectorial (`ID2D1PrintControl`)**: convierte los archivos `.emf` generados por el visualizador de impresión `TPreview` (`rpreview.prg`) de FiveWin en PDFs vectoriales nativos con texto seleccionable, eliminando la clásica rasterización a bitmaps.
2. **Generador PDF Directo `TKrillaPdf` (`krilla`) — Sustituto moderno de HaruPDF (`libhpdf`)**: crea documentos PDF vectoriales directamente por código sin impresoras virtuales, con soporte transparente para UTF-8 y ANSI (`€`, `ñ`), fuentes TrueType de Windows con *subsetting* automático, transparencia/marcas de agua, códigos QR y de barras vectoriales (`hb_zebra`), enlaces clicables, **PDF/A-2b / PDF/A-3b** y adjuntos XML (**Factur-X / Verifactu**).
   - **[Leer el Manual Completo de `TKrillaPdf` y Guía de Migración desde HaruPDF (`docs/TKRILLAPDF.md`)](docs/TKRILLAPDF.md)**

---

## Descarga directa (sin instalar ni compilar nada en local)

En [**GitHub Releases**](https://github.com/mastintin/Remftopdf/releases) tienes listos para descargar:

- **DLLs CRT dinámico (estándar MSVC)**:
  - `remftopdf32.dll` + `remftopdf32.dll.lib` (Windows 32 bits / `i686-pc-windows-msvc`)
  - `remftopdf64.dll` + `remftopdf64.dll.lib` (Windows 64 bits / `x86_64-pc-windows-msvc`)
- **DLLs autónomas sin dependencia de `vcruntime140.dll` (`+crt-static`, ideales para Borland/Embarcadero BCC)**:
  - `remftopdf32_standalone.dll` (Windows 32 bits, 0 dependencias externas)
  - `remftopdf64_standalone.dll` (Windows 64 bits, 0 dependencias externas)
- **Ejecutables Demo Harbour + PDFs vectoriales de muestra**:
  - `remftopdf_demo32.exe` / `remftopdf_demo64.exe` + `demo_factura_completa.pdf` (conversión EMF -> Direct2D)
  - `demo_krilla32.exe` / `demo_krilla64.exe` + `demo_krilla_harbour.pdf` (generación directa con `krilla` + `hb_zebra`)

> **Compatible con BCC, MSVC y MinGW sin `.lib`**: tanto `remftopdf.prg` como `krillapdf.prg` cargan la DLL dinámicamente en tiempo de ejecución (`LoadLibrary`), por lo que basta con añadir los `.prg` a tu proyecto y copiar la DLL junto a tu `.exe`.

---

## Motor 1: Conversión EMF -> PDF Vectorial (`ID2D1PrintControl`)

Tradicionalmente, exportar `TPreview` a PDF en entornos Win32 / FiveWin renderiza cada página `.emf` en un bitmap (`HBITMAP`), produciendo PDFs pesados, sin texto seleccionable y que se pixelan al ampliar.

**Remftopdf** traduce los registros `[MS-EMF]` de FiveWin a primitivas vectoriales nativas de Direct2D y texto DirectWrite:

```text
Archivo .EMF (FiveWin TPrinter / TPreview)
   │
   ▼  Parser nativo de registros EMF ([MS-EMF]) en Rust
Geometrías Direct2D (ID2D1PathGeometry, líneas, cajas, curvas)
   + Texto vectorial DirectWrite (IDWriteTextLayout, alineación, rotación)
   + Imágenes WIC puntuales (solo logos/bitmaps embebidos)
   │
   ▼  Grabación en ID2D1CommandList (evitando DrawGdiMetafile / D1227 rasterization)
ID2D1CommandList (100% vectorial, independiente de resolución)
   │
   ▼  ID2D1PrintControl::AddPage + IPrintDocumentPackageTargetFactory
      (con IStream directo al .pdf y espera asíncrona IPrintDocumentPackageStatusEvent)
Archivo .PDF vectorial nativo (/Font embebido, texto seleccionable, cero bitmaps de página)
```

- **Requisitos para este motor**: Windows 10/11 (o Server 2016+) con la característica nativa *Microsoft Print to PDF* activa (se autodetecta en cualquier idioma, p. ej. *Imprimir en PDF de Microsoft*) y el servicio `Spooler` activo. Funciona también en RDP/VMs sin GPU gracias al fallback automático a `D3D_DRIVER_TYPE_WARP`.

### Uso con `TPreview` de FiveWin ([`fivewin/remftopdf.prg`](fivewin/remftopdf.prg))

```xbase
// 1) Enganchar al botón PDF del visualizador de impresión de FiveWin:
oPreview:bSaveAsPDF := { | oPrev, cFile, lOpen | ;
   FWSavePreviewToVectorPDF( oPrev, cFile, lOpen ) }

// 2) Conversión directa desde un array de archivos .EMF:
if ! FW_RemfToPdf( { "C:\Temp\pag1.emf", "C:\Temp\pag2.emf" }, "C:\Facturas\factura.pdf" )
   MsgStop( RemfToPdf_LastError(), "Error PDF" )
endif

// 3) Sesión incremental página a página:
oPdf := TRemfToPdf():New( "C:\Facturas\factura.pdf" )
oPdf:AddEmf( "C:\Temp\pag1.emf" )
oPdf:AddEmf( "C:\Temp\pag2.emf" )
oPdf:Finish()
```

---

## Motor 2: `TKrillaPdf` — Generación directa de PDF como sustituto de HaruPDF

Cuando prefieres generar el PDF directamente por código (en servidores sin cola de impresión, procesos desatendidos, CGI/web o facturas electrónicas con normativa **PDF/A** y adjuntos XML), [`fivewin/krillapdf.prg`](fivewin/krillapdf.prg) ofrece la clase **`TKrillaPdf`** con una API familiar estilo `TPrinter` / `THaruPDF`.

### Ventajas frente a HaruPDF (`libhpdf` / `THaruPDF`)

| Ventaja | Cómo lo resuelve `TKrillaPdf` |
|---|---|
| **Sin peleas con UTF-8 ni el símbolo `€`** | Acepta cadenas UTF-8 y ANSI (`Windows-1252`) indistintamente sin configuraciones previas. |
| **Fuentes de Windows automáticas y ligeras** | Resuelve `"Helvetica"`, `"Courier"`, `"Times"`, `"Arial"` o cualquier `.ttf`/`.otf` en `C:\Windows\Fonts` haciendo *subsetting* solo de los caracteres usados. |
| **Opacidad real y marcas de agua** | Canal alfa (`0..255`) en textos (`CmSay`), marcas de agua (`Watermark`), cajas (`CmBox`, `CmRoundBox`) y círculos (`CmCircle`). |
| **PDF/A-2b, PDF/A-3b y adjuntos XML** | `:SetPdfA( 2 )`, `:SetPdfA( 3 )` y `:AttachFile( "factura.xml", "application/xml", ... )` listos para Factur-X / Verifactu. |
| **Reescritura en cualquier página** | `:GoToPage( n )` permite volver atrás para estampar `"Página X de Total"` antes de cerrar con `:End()`. |
| **QR y códigos de barras vectoriales** | `:CmDrawBarcode(...)` dibuja 14 tipos de códigos (`QRCODE`, `CODE128`, `EAN13`, `PDF417`, `DATAMATRIX`...) con `hb_zebra` como vectores puros. |
| **Cero librerías `.lib` que enlazar** | Olvídate de recompilar `libhpdf.lib`, `png.lib` y `zlib.lib` cada vez que cambias entre BCC, MSVC, 32 o 64 bits. |

### Ejemplo rápido con `TKrillaPdf` ([`fivewin/example_krilla.prg`](fivewin/example_krilla.prg))

```xbase
local oPdf      := TKrillaPdf():New( "factura_krilla.pdf", , , , .t. ) // .t. = abrir al terminar
local oFontReg  := oPdf:DefineFont( "Helvetica", 10 )
local oFontBold := oPdf:DefineFont( "Helvetica-Bold", 12 )
local oFontBig  := oPdf:DefineFont( "Helvetica-Bold", 20 )
local oFontWm   := oPdf:DefineFont( "Helvetica-Bold", 48 )

oPdf:SetMetadata( "Factura 2026/001", "Mi Empresa S.L.", "Factura Vectorial", "FiveWin + TKrillaPdf" )
oPdf:SetPdfA( 3 ) // Opcional: conformidad PDF/A-3b

oPdf:StartPage()
   oPdf:CmBoxColor( 1.2, 1.5, 2.8, 19.5, 0.5, nRgb( 235, 242, 250 ) )
   oPdf:CmSay( 1.65, 2.0, "FACTURA Nº 2026/001", oFontBig, , nRgb( 20, 60, 120 ) )

   oPdf:CmRoundBox( 3.3, 1.5, 6.2, 19.5, 8, 8, 0.8, nRgb( 160, 180, 200 ), nRgb( 250, 252, 255 ) )
   oPdf:CmSay( 3.9, 2.0, "Cliente: Comercial Ibérica S.A. — España (€ / ñ / á)", oFontBold )
   oPdf:SetURLLink( 4.8, 2.0, "Abrir web corporativa", "https://github.com/mastintin/Remftopdf", oFontReg, nRgb( 0, 90, 200 ), "CM" )

   oPdf:CmSay( 7.5, 19.0, "Total: 1.234,56 €", oFontBold, , 0, , 1 ) // 1 = alineado a la derecha
   oPdf:CmDrawBarcode( 22.0, 2.0, 2.4, 2.4, "QRCODE", "https://github.com/mastintin/Remftopdf" )
   oPdf:Watermark( "COPIA", oFontWm, nRgb( 180, 180, 180 ), 75, 45 )
oPdf:EndPage()

oPdf:End()
```

Documentación detallada de todos los métodos, parámetros, fuentes, códigos de barras y recetas en **[`docs/TKRILLAPDF.md`](docs/TKRILLAPDF.md)**.

---

## Ejecutables Demo en Harbour puro (32 y 64 bits)

El repositorio incluye dos demos autónomas en Harbour puro (sin requerir librerías comerciales de FiveWin) que se compilan y ejecutan automáticamente en cada build de GitHub Actions:

1. **Demo EMF -> Direct2D** ([`examples/harbour_demo/demo_emf_pdf.prg`](examples/harbour_demo/demo_emf_pdf.prg)): genera 3 archivos `.emf` a 600 DPI (factura vertical, gráfico Bézier apaisado con texto a 90° y albarán con logo DIB) y los exporta a PDF vectorial.
2. **Demo directa Krilla + `hb_zebra`** ([`examples/harbour_krilla_demo/demo_krilla_pdf.prg`](examples/harbour_krilla_demo/demo_krilla_pdf.prg)): genera un PDF multipágina vertical + horizontal con enlaces, marca de agua translúcida, código QR y Code128 vectoriales usando `TKrillaPdfPure`.

Ambos proyectos `.hbp` pueden compilarse en local con cualquier compilador C de Harbour:

```bat
:: Borland / Embarcadero BCC (32 o 64 bits)
hbmk2 demo.hbp -comp=bcc
hbmk2 demo_krilla.hbp -comp=bcc

:: Microsoft Visual C++ (32 o 64 bits)
hbmk2 demo.hbp -comp=msvc64
hbmk2 demo_krilla.hbp -comp=msvc64

:: MinGW (32 o 64 bits)
hbmk2 demo.hbp -comp=mingw64
hbmk2 demo_krilla.hbp -comp=mingw64
```

---

## Resumen de la API C exportada ([`include/remftopdf.h`](include/remftopdf.h))

Todas las funciones se exportan con convención `__stdcall` (`PASCAL`) y nombres **sin decorar** en 32 y 64 bits ([`remftopdf.def`](remftopdf.def)):

### Funciones generales y motor EMF (`ID2D1PrintControl`)

| Función | Descripción |
|---|---|
| `remftopdf_version()` | Versión de la librería (`const char*`). |
| `remftopdf_last_error(buf, len)` / `_w` | Último mensaje de error en el hilo actual. |
| `remftopdf_find_pdf_printer(buf, len)` / `_w` | Detecta el nombre local de *Microsoft Print to PDF*. |
| `remftopdf_convert_emf_list(emfs, pdf, printer, dpi)` / `_w` | Convierte una lista de `.emf` (`;`, `\n` o `|`) a un PDF vectorial. |
| `remftopdf_session_create(pdf, printer, dpi)` / `_w` | Inicia una sesión incremental EMF y devuelve un handle opaco. |
| `remftopdf_session_add_emf(sess, emf)` / `_w` | Añade un archivo `.emf` como nueva página vectorial. |
| `remftopdf_session_finish(sess)` / `remftopdf_session_cancel(sess)` | Finaliza esperando al spooler o cancela la sesión y libera el handle. |

### Funciones del motor PDF directo (`krilla`, coordenadas en milipuntos `1000 = 1 pt`)

| Función | Descripción |
|---|---|
| `remftopdf_kr_create(pdf, w_mpt, h_mpt)` | Crea un documento PDF directo en memoria. |
| `remftopdf_kr_set_default_size(sess, w_mpt, h_mpt)` | Cambia el tamaño de página por defecto. |
| `remftopdf_kr_add_page(sess, w_mpt, h_mpt)` / `remftopdf_kr_goto_page(sess, page)` | Añade una página nueva o salta a una página existente (`1-based`). |
| `remftopdf_kr_page_count(sess)` / `remftopdf_kr_current_page(sess)` | Consulta total de páginas o página activa. |
| `remftopdf_kr_define_font(sess, font_name)` / `remftopdf_kr_measure_text(...)` | Carga una fuente TrueType/OpenType y mide el ancho exacto de un texto. |
| `remftopdf_kr_draw_text(...)` / `remftopdf_kr_draw_text_ex(...)` | Dibuja texto UTF-8/ANSI con alineación, color RGB, opacidad alfa y rotación. |
| `remftopdf_kr_draw_line(...)` / `remftopdf_kr_draw_rect(...)` / `remftopdf_kr_draw_rect_ex(...)` | Dibuja líneas, cajas y rectángulos con esquinas redondeadas y opacidad. |
| `remftopdf_kr_draw_circle(...)` / `remftopdf_kr_draw_image(...)` | Dibuja círculos vectoriales e incrusta imágenes (`PNG`, `JPG`, `BMP`). |
| `remftopdf_kr_add_url_link(...)` / `remftopdf_kr_add_page_link(...)` | Añade enlaces clicables externos (URL) o internos a otra página. |
| `remftopdf_kr_set_metadata(...)` / `remftopdf_kr_set_pdfa(sess, level)` | Define metadatos y conformidad `PDF/A-2b` (`2`) o `PDF/A-3b` (`3`). |
| `remftopdf_kr_attach_file(sess, path, mime, desc)` | Incrusta archivos adjuntos en el PDF (ej. XML Factur-X / Verifactu). |
| `remftopdf_kr_finish(sess)` / `remftopdf_kr_cancel(sess)` | Genera el archivo `.pdf` final en disco o cancela liberando memoria. |

---

## Licencia

Distribuido bajo licencia **MIT**. Consulta [`LICENSE`](LICENSE) para más detalles.
