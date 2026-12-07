# Manual de `TKrillaPdf` — Sustituto moderno de HaruPDF (`libhpdf`) para FiveWin y Harbour

`TKrillaPdf` ([`fivewin/krillapdf.prg`](../fivewin/krillapdf.prg)) es el motor de **generación directa de documentos PDF vectoriales** integrado dentro de la misma librería `remftopdf32.dll` / `remftopdf64.dll` (y sus variantes autónomas `_standalone.dll`), impulsado en Rust por [**krilla**](https://github.com/LaurenzV/krilla), `ttf-parser` e `image`.

A diferencia del conversor EMF (`ID2D1PrintControl`), **`TKrillaPdf` escribe el binario PDF directamente en memoria desde Rust**: **no utiliza GDI, ni spooler de Windows, ni impresoras virtuales** (`Microsoft Print to PDF` no es necesaria).

---

## 1. ¿Por qué sustituir HaruPDF (`THaruPDF` / `libhpdf`) por `TKrillaPdf`?

Durante años `libhpdf` (HaruPDF, cuyo desarrollo original quedó estancado hace más de una década) ha sido la opción habitual en Harbour/FiveWin para generar PDFs por código, pero arrastra limitaciones conocidas en proyectos actuales.

| Característica | HaruPDF (`libhpdf` / `THaruPDF`) | `TKrillaPdf` (`remftopdf` + `krilla`) |
|---|---|---|
| **Codificación UTF-8 y ANSI (`Windows-1252`)** | Problemática: fuentes base Type1 rompen con UTF-8 o pierden el símbolo `€`; exige `HPDF_UseUTFEncodings` y cargar TTF manualmente. | **Automática y transparente**: acepta tanto cadenas UTF-8 como ANSI clásico de FiveWin (`á, é, í, ó, ú, ñ, Ñ, €, º, ª`). |
| **Fuentes del sistema y subconjuntos (*subsetting*)** | Hay que localizar rutas `.ttf` a mano y cuidar el peso del PDF. | **Automático**: mapea `"Helvetica"`, `"Times"`, `"Courier"`, `"Arial"`, etc. a `C:\Windows\Fonts` e incrusta **únicamente los glifos usados**. |
| **Transparencia / Canal Alfa** | Muy limitada (`HPDF_CreateExtGState` manual). | **Nativa (`nAlpha` de `0` a `255`)** en textos, marcas de agua, cajas, rectángulos redondeados y círculos. |
| **PDF/A validado (`PDF/A-2b`, `PDF/A-3b`)** | Soporte parcial PDF/A-1b antiguo. | **Nativo (`oPdf:SetPdfA( 2 )` / `oPdf:SetPdfA( 3 )`)** con validación estructural integrada. |
| **Archivos adjuntos (Factur-X / Verifactu / ZUGFeRD)** | No soportado o requiere parches C externos. | **Nativo (`oPdf:AttachFile( "factura.xml", "application/xml", ... )`)**. |
| **Volver a páginas anteriores ("Página X de N")** | Complejo si el flujo ya cerró la página. | **Directo (`oPdf:GoToPage( n )` y `oPdf:GoToEndPage()`)**: puedes escribir el total de páginas en las cabeceras antes de llamar a `oPdf:End()`. |
| **Códigos QR, DataMatrix, PDF417 y Barras** | Requiere generar bitmaps temporales o código propio. | **100% vectoriales integrados** (`oPdf:CmDrawBarcode(...)` sobre `hb_zebra`: 14 simbologías). |
| **Compilación en FiveWin (BCC / MSVC / MinGW)** | Exige enlazar `hbhpdf.lib`, `libhpdf.lib`, `png.lib`, `zlib.lib` compatibles con tu compilador C y arquitectura (32/64). | **Cero `.lib` adicionales**: carga dinámica de `remftopdf32.dll` o `remftopdf64.dll` (incluye variante `_standalone.dll` sin `vcruntime140.dll` para BCC). |

---

## 2. Integración en tu proyecto

### En FiveWin (32 o 64 bits, con BCC, MSVC o MinGW)

1. Añade a tu `.mak`, `.hbp` o `buildh.bat`:
   - [`fivewin/remftopdf.prg`](../fivewin/remftopdf.prg) *(gestiona la carga automática de la DLL)*
   - [`fivewin/krillapdf.prg`](../fivewin/krillapdf.prg) *(clase `TKrillaPdf`)*
   - La librería estándar de Harbour **`hbzebra`** (`hbzebra.lib` / `-lhbzebra`, ya incluida en toda distribución oficial de Harbour) para códigos QR y de barras.
2. Coloca junto a tu `.exe` la DLL correspondiente a tu arquitectura:
   - **32 bits**: `remftopdf32.dll` *(o `remftopdf32_standalone.dll` si compilas con BCC y no quieres depender de `vcruntime140.dll`)*.
   - **64 bits**: `remftopdf64.dll` *(o `remftopdf64_standalone.dll`)*.

> **No necesitas añadir ninguna `.lib` de Remftopdf** ni ejecutar `implib.exe` en Borland BCC.

### En Harbour puro (consola / CGI / servicios sin FiveWin)

Consulta [`examples/harbour_krilla_demo/demo_krilla_pdf.prg`](../examples/harbour_krilla_demo/demo_krilla_pdf.prg), que implementa la clase `TKrillaPdfPure` usando únicamente `hb_libLoad()` y `hb_DynCall()` del propio Harbour sin depender de `FiveWin.ch`.

---

## 3. Guía rápida de migración desde `THaruPDF` / `TPrinter`

`TKrillaPdf` respeta las firmas y convenciones en centímetros (`CmSay`, `CmBox`, `CmLine`, `CmRoundBox`, `CmSayBitmap`) habituales en `TPrinter` y en wrappers populares de `THaruPDF` en la comunidad FiveWin:

```xbase
// ANTES (THaruPDF)                       // AHORA (TKrillaPdf)
oPdf := THaruPDF():New( cFile, ... )  ->  oPdf := TKrillaPdf():New( cFile, , , , lOpen )
oFont := oPdf:DefineFont( "Arial", 10 )-> oFont := oPdf:DefineFont( "Arial", 10 )
oPdf:StartPage()                      ->  oPdf:StartPage()
oPdf:CmSay( 2.0, 1.5, "Texto €", oFont)-> oPdf:CmSay( 2.0, 1.5, "Texto €", oFont )
oPdf:CmBox( 1.5, 1.5, 4.0, 19.5 )     ->  oPdf:CmBox( 1.5, 1.5, 4.0, 19.5 )
oPdf:EndPage()                        ->  oPdf:EndPage()
oPdf:End()                            ->  oPdf:End()
```

### Coordenadas y colores

- **Métodos `Cm*` (`CmSay`, `CmBox`, `CmLine`, `CmCircle`, `CmSayBitmap`, `CmDrawBarcode`)**: coordenadas en **centímetros** medidas desde la esquina **superior izquierda** `(nRowCm, nColCm)` — igual que `TPrinter` en FiveWin (a diferencia de HaruPDF nativo, donde el origen `(0,0)` estaba abajo a la izquierda).
- **Métodos sin prefijo `Cm` (`Say`, `Circle`, `SayBitmap`, `DrawBarcode`)**: coordenadas en **puntos PDF** (`1 pt = 1/72 pulgada`, `nLogPixelX() == 72`), también desde arriba a la izquierda.
- **Colores**: valores RGB estándar de Windows / FiveWin (`nRgb( r, g, b )`).
- **Alineación horizontal (`nPad`) en `CmSay` / `Say`**:
  - `0` (por defecto): alineación izquierda (`PAD_LEFT`).
  - `1`: alineación derecha (`PAD_RIGHT`, ideal para columnas de importes).
  - `2`: centrado (`PAD_CENTER`).

---

## 4. Referencia completa de `TKrillaPdf`

### 4.1. Creación, configuración de página y ciclo de vida

| Método | Descripción |
|---|---|
| `TKrillaPdf():New( cFileName, [cPass], [cOwnerPass], [nPerm], [lPreview] )` | Crea una nueva sesión PDF hacia `cFileName`. Si `lPreview` es `.T.`, abrirá automáticamente el PDF con el visor predeterminado al llamar a `:End()`. *(Los parámetros de contraseña se aceptan por compatibilidad de firma con `THaruPDF`)*. Si falla la inicialización, `:hPdf` queda en `0` y `:cLastError` contiene el detalle. |
| `:SetPage( cSize )` | Define el formato por defecto de las siguientes páginas: `"A4"` (predeterminado), `"A3"`, `"A5"` o `"LETTER"`. |
| `:SetPortrait()` / `:SetLandscape()` | Cambia la orientación por defecto a vertical (*Portrait*) o apaisada (*Landscape*). Puedes alternar páginas verticales y horizontales dentro del mismo PDF. |
| `:StartPage( [nWidthCm], [nHeightCm] )` | Añade una nueva página con el tamaño actual (o con dimensiones personalizadas en cm para tickets/etiquetas). |
| `:EndPage()` | Marca el cierre lógico de la página actual. |
| `:GoToPage( nPage )` | Salta a una página ya creada (`1..nPageCount()`) para seguir dibujando sobre ella (por ejemplo, numeración `"Página 1 de 5"`). |
| `:GoToEndPage()` | Regresa a la última página creada en el documento. |
| `:nPageCount()` / `:PageNo()` | Devuelve el número total de páginas creadas / el índice (`1-based`) de la página activa. |
| `:End()` | Serializa, valida y escribe el archivo `.pdf` en disco y libera la memoria en Rust. Devuelve `.T.` si tuvo éxito o `.F.` en caso de error (`:cLastError`). |
| `:Cancel()` | Aborta la generación sin escribir el archivo en disco y libera la sesión en Rust. |

---

### 4.2. Fuentes TrueType / OpenType y medición exacta

`krilla` incrusta siempre fuentes reales TrueType/OpenType con subconjunto de glifos y tabla Unicode (requisito indispensable para UTF-8 completo y PDF/A).

```xbase
// Nombres estándar mapeados automáticamente a C:\Windows\Fonts:
oFontReg  := oPdf:DefineFont( "Helvetica", 10 )          // -> arial.ttf
oFontBold := oPdf:DefineFont( "Helvetica-Bold", 11 )     // -> arialbd.ttf
oFontItal := oPdf:DefineFont( "Helvetica-Oblique", 10 )  // -> ariali.ttf
oFontBI   := oPdf:DefineFont( "Helvetica-BoldOblique",10)// -> arialbi.ttf
oFontMono := oPdf:DefineFont( "Courier", 9 )             // -> cour.ttf
oFontMonoB:= oPdf:DefineFont( "Courier-Bold", 9 )        // -> courbd.ttf
oFontSer  := oPdf:DefineFont( "Times-Roman", 11 )        // -> times.ttf
oFontSerB := oPdf:DefineFont( "Times-Bold", 11 )         // -> timesbd.ttf

// También puedes pasar directamente un archivo .ttf / .otf de Windows\Fonts o una ruta completa:
oFontSegoe := oPdf:DefineFont( "segoeui.ttf", 10 )
oFontCorp  := oPdf:DefineFont( "C:\MiApp\fonts\Inter-Regular.ttf", 10 )

// O registrar un alias global al inicio de tu aplicación (compatible con código heredado):
KrillaAddFont( "Verdana", "verdana.ttf" )
KrillaAddFont( "Verdana-Bold", "verdanab.ttf" )
```

| Método | Descripción |
|---|---|
| `:DefineFont( cFontName, nSizePt ) -> aFont` | Carga (con caché interna) la fuente y devuelve `{ nFontId, nSizePt }`. |
| `KrillaAddFont( cAlias, cTtfPathOrFile )` | Función global para registrar alias personalizados de fuentes hacia archivos `.ttf` / `.otf`. |
| `:GetTextWidth( cText, oFont ) -> nPts` | Calcula en Rust (con `ttf-parser` leyendo las métricas reales de avance horizontal del `.ttf`) el ancho exacto del texto en **puntos PDF**. |
| `:CmtrGetTextWidth( cText, oFont ) -> nCm` | Igual que `:GetTextWidth()`, expresado en **centímetros**. |
| `:GetTextHeight( cText, oFont ) -> nPts` | Altura nominal de la fuente en puntos. |

---

### 4.3. Texto, rotación y marcas de agua

| Método | Descripción |
|---|---|
| `:CmSay( nRowCm, nColCm, xText, oFont, [nWidth], [nClrText], [nBkMode], [nPad], [nAlpha], [nAngle] )` | Escribe texto en centímetros. `nPad`: `0`=izquierda, `1`=derecha, `2`=centro. `nAlpha`: opacidad `0..255` (`255`=opaco). `nAngle`: rotación en grados. |
| `:Say( nRowPt, nColPt, xText, oFont, [nWidth], [nClrText], [nBkMode], [nPad] )` | Igual que `:CmSay`, con posición en puntos (`1/72"`). |
| `:CmSayRotate( nRowCm, nColCm, cText, oFont, [nClrText], [nAngle], [nAlpha] )` | Atajo para escribir texto rotado (por defecto `45°`) con opacidad opcional. |
| `:Watermark( cText, oFont, [nClrText], [nAlpha], [nAngle] )` | Dibuja una marca de agua centrada en la página actual (por defecto gris claro, `nAlpha := 90`, `nAngle := 45°`). |
| `:SayText( nRow, nCol, cMultilineText, nWidth, [nHeight], oFont, [cAlign], [nClrText], [nClrBack], [cUnits] )` | Imprime texto multilínea (`CRLF` / `Chr(10)`) con alineación `"L"`, `"R"` o `"C"`. Si `cUnits == "CM"`, interpreta medidas en cm. |
| `:TextInBoxCentered( nTopCm, cText, [cmExRow], [cmExCol], oFont, [xPen], [nColor] )` | Centra horizontalmente un texto en la página rodeado de un recuadro con margen interior. |

---

### 4.4. Líneas, cajas, esquinas redondeadas, círculos y opacidad

`xPen` acepta tanto un grosor numérico en puntos (ej. `0.8`) como un objeto `TPen` de FiveWin (`oPen:nWidth`). Si `nBackColor` se omite (o es `< 0`), la figura no tiene relleno (transparente).

| Método | Descripción |
|---|---|
| `:CmLine( nTopCm, nLeftCm, nBottomCm, nRightCm, [xPen], [nClr] )` | Traza una línea vectorial entre dos puntos en cm. |
| `:CmBox( nTopCm, nLeftCm, nBottomCm, nRightCm, [xPen], [nColor], [nBackColor], [nAlpha] )` | Dibuja un rectángulo con borde `nColor`, relleno opcional `nBackColor` y opacidad `nAlpha` (`0..255`). |
| `:CmBoxColor( nTopCm, nLeftCm, nBottomCm, nRightCm, [xPen], nBackColor, [nAlpha] )` | Rectángulo sombreado de fondo (muy útil para cabeceras y filas cebreadas). |
| `:CmRoundBox( nTop, nLeft, nBottom, nRight, [nW], [nH], [xPen], [nColor], [nBackColor], [lFondo], [nAlpha] )` | Rectángulo con esquinas redondeadas mediante curvas Bézier cúbicas exactas (alias `:CmRoundRect`). |
| `:CmRect( nTopCm, nLeftCm, nWidthCm, nHeightCm, [nLinePt], [nStroke], [nFill], [nRadiusPt], [nAlpha] )` | Variante por ancho/alto en cm y radio de esquina explícito en puntos. |
| `:CmCircle( nRowCm, nColCm, nRadioCm, [xPen], [nColor], [nBackColor], [nAlpha] )` | Círculo vectorial centrado en `(nRowCm, nColCm)` con radio `nRadioCm` (versión en puntos: `:Circle(...)`). |

---

### 4.5. Imágenes (`PNG`, `JPEG`, `BMP`)

| Método | Descripción |
|---|---|
| `:CmSayBitmap( nRowCm, nColCm, cImageFile, [nWidthCm], [nHeightCm] )` | Incrusta una imagen `PNG` (con transparencia alfa), `JPG`/`JPEG` (incrustación directa sin recomprimir) o `BMP`. Si `nWidthCm` o `nHeightCm` es `0`, conserva el tamaño/proporción original. |
| `:SayBitmap( nRowPt, nColPt, cImageFile, [nWidthPt], [nHeightPt] )` | Variante en puntos PDF. |

---

### 4.6. Códigos QR y códigos de barras 100% vectoriales (`hb_zebra`)

`TKrillaPdf` dibuja cada módulo de `hb_zebra` directamente como primitivas vectoriales rellenas en el flujo PDF (nitidez infinita a cualquier resolución de impresora térmica o láser, y peso mínimo):

```xbase
// Código QR (ideal para URL de verificación Verifactu / TicketBAI)
oPdf:CmDrawBarcode( 22.0, 2.0, 2.2, 2.2, "QRCODE", "https://verifactu.ejemplo/validar?id=2026-00184" )

// Código de barras lineal Code128 o EAN13
oPdf:CmDrawBarcode( 22.5, 7.0, 0.9, 32, "CODE128", "FAC-2026-00184" )
oPdf:CmDrawBarcode( 24.5, 7.0, 0.9, 32, "EAN13",   "841234567890" )
```

**Tipos `cType` soportados**: `"QRCODE"`, `"DATAMATRIX"`, `"PDF417"`, `"CODE128"`, `"EAN13"`, `"EAN8"`, `"UPCA"`, `"UPCE"`, `"CODE39"`, `"CODE93"`, `"CODE11"`, `"ITF"`, `"MSI"` y `"CODABAR"`.

---

### 4.7. Enlaces clicables, Metadatos, PDF/A y Factura Electrónica (Adjuntos XML)

| Método | Descripción |
|---|---|
| `:SetURLLink( nRow, nCol, cText, cUrl, oFont, [nColor], [cUnits], [cAlign] )` | Escribe `cText` y añade una anotación clicable PDF que abre `cUrl` (pasa `"CM"` en `cUnits` para coordenadas en cm). |
| `:SetPageLink( nRow, nCol, cText, nTargetPage, oFont, [nColor], [cUnits] )` | Escribe `cText` y añade un salto interno clicable hacia la página `nTargetPage` (`1-based`). |
| `:SetMetadata( cTitle, cAuthor, cSubject, cCreator )` | Define los metadatos XMP/Info del documento (también disponibles `:SetTitle`, `:SetAuthor`, `:SetSubject`). |
| `:SetPdfA( nLevel )` | Activa conformidad **PDF/A**: `2` = **PDF/A-2b** (valor por defecto si no se pasa parámetro), `3` = **PDF/A-3b** (requerido cuando se incrustan archivos XML/adjuntos como Factur-X / ZUGFeRD). |
| `:AttachFile( cFilePath, [cMimeType], [cDescription] )` | Incrusta un archivo adjunto dentro del propio PDF (`cMimeType` por defecto `"application/xml"`). |

---

## 5. Recetas prácticas

### Receta A: Factura en PDF/A-3b con XML adjunto y QR vectorial

```xbase
function GenerarFacturaElectronica()

   local oPdf := TKrillaPdf():New( "factura_2026_0184.pdf", , , , .t. )
   local oFnt := oPdf:DefineFont( "Helvetica", 10 )
   local oTit := oPdf:DefineFont( "Helvetica-Bold", 16 )

   oPdf:SetMetadata( "Factura FAC-2026/0184", "Mi Empresa S.L.", "Factura Electrónica", "MiERP FiveWin" )
   oPdf:SetPdfA( 3 ) // PDF/A-3b permite adjuntos estructurados XML
   oPdf:AttachFile( "factura_2026_0184.xml", "application/xml", "Factura estructurada XML" )

   oPdf:StartPage()
   oPdf:CmSay( 2.0, 2.0, "FACTURA FAC-2026/0184", oTit, , nRgb( 20, 55, 110 ) )
   oPdf:CmSay( 3.2, 2.0, "Importe Total (IVA incl.):", oFnt )
   oPdf:CmSay( 3.2, 19.0, "1.452,00 €", oTit, , 0, , 1 ) // Alineado a la derecha

   oPdf:CmDrawBarcode( 23.0, 2.0, 2.4, 2.4, "QRCODE", "https://sede.agenciatributaria.gob.es/..." )
   oPdf:EndPage()

   if ! oPdf:End()
      MsgStop( oPdf:cLastError, "Error PDF/A-3b" )
   endif

return nil
```

### Receta B: Numerar `"Página X de Total"` al final del listado

Gracias a que `KrillaPdfSession` conserva todas las páginas abiertas en memoria hasta `:End()`, puedes recorrerlas con `:GoToPage( n )` al terminar el informe:

```xbase
local nTotal := oPdf:nPageCount()
local nPag

for nPag := 1 to nTotal
   oPdf:GoToPage( nPag )
   oPdf:CmSay( 28.2, 19.5, "Página " + hb_NToS( nPag ) + " de " + hb_NToS( nTotal ), oFontPie, , 0, , 1 )
next

oPdf:End()
```

---

## 6. API C exportada de bajo nivel (`remftopdf_kr_*`)

Para garantizar compatibilidad binaria absoluta entre ejecutables de 32 y 64 bits en cualquier compilador C/xBase (evitando diferencias de paso de `float`/`double` en registros XMM vs pila x87), todas las funciones `remftopdf_kr_*` reciben coordenadas, grosores y tamaños en **milipuntos enteros (`int32_t`, donde `1000 = 1.0 pt = 1/72 pulgada`)** y ángulos en **miligrados (`1000 = 1.0°`)**.

Consulta las declaraciones C completas en [`include/remftopdf.h`](../include/remftopdf.h).
