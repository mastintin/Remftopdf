# Remftopdf

[![Build & Test Windows 32/64-bit](https://github.com/mastintin/Remftopdf/actions/workflows/ci.yml/badge.svg)](https://github.com/mastintin/Remftopdf/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Remftopdf** es una librería open-source escrita en **Rust** que genera DLLs nativas de Windows (**32 bits** y **64 bits**) para convertir archivos **EMF** (como los generados por el visualizador de impresión `TPreview` / `rpreview.prg` de **FiveWin**) en archivos **PDF vectoriales nativos** utilizando la API **Direct2D `ID2D1PrintControl`**, eliminando la rasterización a bitmaps.

---

## ¿Por qué Remftopdf?

Tradicionalmente, la exportación de EMF a PDF en entornos Win32 / FiveWin renderiza cada página EMF en un bitmap (`HBITMAP`) e incrusta esa imagen dentro del PDF. Eso provoca:

- Texto **no seleccionable** ni buscable.
- Archivos PDF muy pesados.
- Pérdida de nitidez al hacer zoom o imprimir.

**Remftopdf** resuelve esto usando el pipeline vectorial nativo de Windows:

```text
Archivo .EMF (FiveWin TPrinter / TPreview)
   │
   ▼  Parser nativo de registros EMF ([MS-EMF]) en Rust
Geometrías Direct2D (ID2D1PathGeometry, líneas, cajas, curvas)
   + Texto vectorial DirectWrite (IDWriteTextLayout, alineación, rotación)
   + Imágenes WIC puntuales (solo logos/bitmaps embebidos)
   │
   ▼  Grabación en ID2D1CommandList (evitando DrawGdiMetafile / D1227 rasterization!)
ID2D1CommandList (100% vectorial, independiente de resolución)
   │
   ▼  ID2D1PrintControl::AddPage + IPrintDocumentPackageTargetFactory
      (con IStream directo al .pdf y espera asíncrona IPrintDocumentPackageStatusEvent)
Archivo .PDF vectorial nativo (/Font embebido, texto seleccionable, cero bitmaps de página)
```

### Características principales

- **100% vectorial**: texto seleccionable, subconjunto de fuentes embebido (`D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT`), líneas y polígonos sin pixelado.
- **Sin diálogos emergentes**: escribe directamente al `.pdf` mediante `SHCreateStreamOnFileEx` + `CreateDocumentPackageTargetForPrintJob`.
- **Autodetección multi-idioma**: localiza `"Microsoft Print to PDF"` automáticamente aunque Windows esté en español (`Imprimir en PDF de Microsoft`), inglés, alemán, francés, etc.
- **Seguro para hilos UI (STA) de FiveWin**: todo el pipeline COM/Direct2D/PrintControl se ejecuta en un hilo trabajador **MTA** dedicado y sincroniza la finalización con `IPrintDocumentPackageStatusEvent`, evitando bloqueos de interfaz y conflictos de apartment COM.
- **Fallback automático a WARP**: intenta Direct3D 11 por hardware y cae automáticamente a software (`D3D_DRIVER_TYPE_WARP`), funcionando también en escritorios remotos (RDP), máquinas virtuales y servidores sin GPU.
- **Soporte mixto Portrait / Landscape**: lee `ENHMETAHEADER.rclFrame` y los bounds Direct2D de cada `.emf` para respetar el tamaño y orientación exactos de cada página.
- **Compatible con rutas ANSI (Windows-1252) y UTF-8 / UTF-16**: acepta cadenas ANSI clásicas de Harbour/FiveWin con acentos (`ñ`, `á`, `€`, etc.) así como versiones `_w` en UTF-16.
- **DLLs 32 y 64 bits compiladas en GitHub Actions**: sin necesidad de instalar Rust ni Visual Studio en local.

---

## Requisitos en el equipo destino (Windows)

- **Windows 10 / Windows 11** (o Windows Server 2016+).
- Característica de Windows **Microsoft Print to PDF** habilitada (viene activa por defecto en Windows 10/11) y servicio **Cola de impresión (`Spooler`)** en ejecución.

---

## Descarga (sin compilar nada en local)

Cada push a `main` compila y publica los binarios como artefactos en **GitHub Actions**, y cada tag `v*` crea un **GitHub Release** con:

- **DLLs CRT dinámico (estándar MSVC)**:
  - `remftopdf32.dll` + `remftopdf32.dll.lib` (Windows 32 bits / `i686-pc-windows-msvc`)
  - `remftopdf64.dll` + `remftopdf64.dll.lib` (Windows 64 bits / `x86_64-pc-windows-msvc`)
- **DLLs autónomas sin dependencia de `vcruntime140.dll` (`+crt-static`, recomendadas para despliegues con Borland/Embarcadero BCC)**:
  - `remftopdf32_standalone.dll` (Windows 32 bits, 0 dependencias externas)
  - `remftopdf64_standalone.dll` (Windows 64 bits, 0 dependencias externas)
- **Ejecutables Demo Harbour + PDF vectorial de muestra**:
  - `remftopdf_demo32.exe` / `remftopdf_demo64.exe`
  - `demo_factura_completa.pdf` (PDF multipágina vectorial generado en vivo por el `.exe` de Harbour en CI)
- `include/remftopdf.h`, `fivewin/remftopdf.prg`, `fivewin/example_preview.prg` y `examples/harbour_demo/*`

---

## Ejecutable Demo en Harbour (`remftopdf_demo32.exe` / `remftopdf_demo64.exe`)

En [`examples/harbour_demo/demo_emf_pdf.prg`](examples/harbour_demo/demo_emf_pdf.prg) se incluye un programa autónomo en **Harbour** (compilado automáticamente en GitHub Actions con las builds oficiales de Harbour MSVC de FiveTechSoft) que:

1. **Genera 3 archivos `.emf` reales a 600 DPI** idénticos a los de `TPrinter` en FiveWin:
   - `pagina1_factura_vertical.emf`: Factura comercial A4 vertical con cabecera corporativa, cajas redondeadas, filas cebreadas, importes alineados a la derecha (`TA_RIGHT`) y caracteres en español (`ñ`, `ó`, `ª`, `º`).
   - `pagina2_grafico_horizontal.emf`: Informe A4 apaisado (*Landscape*) con gráfico vectorial de barras, curva Bézier, rejilla discontinua (`PS_DASH`) y eje vertical rotado 90° (`lfEscapement = 900`).
   - `pagina3_albaran_logo.emf`: Albarán mixto con imagen DIB (`StretchDIBits`) combinada con polígonos y texto 100% vectorial.
2. **Exporta los EMFs a PDF vectorial** probando tanto `remftopdf_convert_emf_list()` como la sesión incremental (`Create` -> `AddEmf` -> `Finish`).

Uso en Windows (colocando `remftopdf_demo64.exe` junto a `remftopdf64.dll` o `remftopdf64_standalone.dll`):

```bat
remftopdf_demo64.exe mis_pruebas --open
```

Compilación local de `demo.hbp` con cualquier compilador C soportado por Harbour (sin necesitar `.lib` de Remftopdf):

```bat
:: Con Borland / Embarcadero BCC (32 o 64 bits)
hbmk2 demo.hbp -comp=bcc
hbmk2 demo.hbp -comp=bcc64

:: Con Microsoft Visual C++ (32 o 64 bits)
hbmk2 demo.hbp -comp=msvc
hbmk2 demo.hbp -comp=msvc64

:: Con MinGW (32 o 64 bits)
hbmk2 demo.hbp -comp=mingw
hbmk2 demo.hbp -comp=mingw64
```

---

## Uso desde FiveWin (32 y 64 bits)

1. Copia `remftopdf32.dll` (para ejecutables FiveWin 32 bits) o `remftopdf64.dll` (para 64 bits) junto a tu `.exe`.
2. Añade [`fivewin/remftopdf.prg`](fivewin/remftopdf.prg) a tu proyecto.

### Opción 1: Integración directa con `TPreview` (`rpreview.prg`)

```xbase
TPreview():bSaveAsPDF := { | oPreview, cFile, lOpen | ;
   FWSavePreviewToVectorPDF( oPreview, cFile, lOpen ) }
```

### Opción 2: Conversión directa desde una lista/array de archivos EMF

```xbase
local aEmfs := { "C:\Temp\pag1.emf", "C:\Temp\pag2.emf" }

if ! FW_RemfToPdf( aEmfs, "C:\Facturas\factura_001.pdf" )
   MsgStop( RemfToPdf_LastError(), "Error PDF" )
endif
```

### Opción 3: Sesión incremental página a página

```xbase
local oPdf := TRemfToPdf():New( "C:\Facturas\factura_001.pdf" )

if Empty( oPdf:hSession )
   MsgStop( oPdf:cLastError )
else
   oPdf:AddEmf( "C:\Temp\pag1.emf" )
   oPdf:AddEmf( "C:\Temp\pag2.emf" )
   if ! oPdf:Finish()
      MsgStop( oPdf:cLastError )
   endif
endif
```

### Opción 4: Generación directa de PDF con `krilla` (sin impresora virtual, reemplazo moderno de HaruPDF)

La misma DLL incluye además un motor directo basado en **`krilla`** ([`fivewin/krillapdf.prg`](fivewin/krillapdf.prg), [`fivewin/example_krilla.prg`](fivewin/example_krilla.prg) y [`examples/harbour_krilla_demo/demo_krilla_pdf.prg`](examples/harbour_krilla_demo/demo_krilla_pdf.prg)) con soporte para texto UTF-8, cajas redondeadas, círculos, transparencia/marcas de agua, imágenes, enlaces URL e internos, códigos QR/barras (`hb_zebra`), PDF/A y adjuntos (Factur-X / Verifactu) sin depender de ninguna impresora virtual de Windows.

---

## API C exportada (`include/remftopdf.h`)

Todas las funciones se exportan con convención `__stdcall` (`extern "system"`) y nombres **sin decorar** en 32 y 64 bits (mediante [`remftopdf.def`](remftopdf.def)):

| Función | Descripción |
|---|---|
| `remftopdf_version()` | Versión de la librería (`const char*`). |
| `remftopdf_last_error(buf, len)` / `_w` | Último mensaje de error en el hilo actual. |
| `remftopdf_find_pdf_printer(buf, len)` / `_w` | Detecta el nombre local de Microsoft Print to PDF. |
| `remftopdf_convert_emf_list(emfs, pdf, printer, dpi)` / `_w` | Convierte una lista de `.emf` (`;`, `\n` o `|`) a un PDF vectorial. |
| `remftopdf_session_create(pdf, printer, dpi)` / `_w` | Inicia una sesión incremental y devuelve un handle opaco. |
| `remftopdf_session_add_emf(sess, emf)` / `_w` | Añade un archivo `.emf` como nueva página vectorial. |
| `remftopdf_session_finish(sess)` | Cierra `ID2D1PrintControl`, espera al spooler y libera el handle. |
| `remftopdf_session_cancel(sess)` | Cancela la sesión, borra salida incompleta y libera el handle. |

---

## Compilación en la nube (GitHub Actions)

No hace falta instalar nada localmente. El repositorio incluye dos workflows:

- [`.github/workflows/ci.yml`](.github/workflows/ci.yml): compila en `windows-latest` para `i686-pc-windows-msvc` (32 bits) y `x86_64-pc-windows-msvc` (64 bits), verifica las exportaciones de la DLL con `dumpbin /EXPORTS`, ejecuta tests unitarios y de integración (generando EMFs reales con GDI y validando el PDF vectorial resultante) y sube las DLLs como artefactos.
- [`.github/workflows/release.yml`](.github/workflows/release.yml): al crear un tag `v*` (por ejemplo `v0.1.0`), empaqueta y publica automáticamente un GitHub Release con las DLLs de 32 y 64 bits y sus checksums SHA-256.

---

## Licencia

Distribuido bajo licencia **MIT**. Consulta [`LICENSE`](LICENSE) para más detalles.
