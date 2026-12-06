#![cfg(windows)]

use std::collections::HashMap;

use windows::core::{w, PCWSTR};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Globalization::{MultiByteToWideChar, CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN,
    D2D1_FILL_MODE_ALTERNATE, D2D1_FILL_MODE_WINDING, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F,
    D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DeviceContext, ID2D1Factory, ID2D1Factory1, ID2D1GeometrySink,
    ID2D1PathGeometry, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_PROPERTIES, D2D1_CAP_STYLE_FLAT, D2D1_CAP_STYLE_ROUND, D2D1_DASH_STYLE_DASH,
    D2D1_DASH_STYLE_DASH_DOT, D2D1_DASH_STYLE_DASH_DOT_DOT, D2D1_DASH_STYLE_DOT,
    D2D1_DASH_STYLE_SOLID, D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_ELLIPSE, D2D1_LINE_JOIN_MITER,
    D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, IDWriteTextFormat, IDWriteTextLayout, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_ITALIC, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_LINE_METRICS,
    DWRITE_TEXT_METRICS, DWRITE_TEXT_RANGE,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::{
    GUID_WICPixelFormat32bppPBGRA, IWICFormatConverter, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::IStream;
use windows::Win32::UI::Shell::SHCreateMemStream;

use crate::emf::{EmfHeaderInfo, DIPS_PER_INCH};
use crate::error::{RemfError, REMF_ERR_RENDER_PAGE};

// EMF Record Types ([MS-EMF])
const EMR_HEADER: u32 = 1;
const EMR_POLYBEZIER: u32 = 2;
const EMR_POLYGON: u32 = 3;
const EMR_POLYLINE: u32 = 4;
const EMR_POLYBEZIERTO: u32 = 5;
const EMR_POLYLINETO: u32 = 6;
const EMR_POLYPOLYLINE: u32 = 7;
const EMR_POLYPOLYGON: u32 = 8;
const EMR_SETWINDOWEXTEX: u32 = 9;
const EMR_SETWINDOWORGEX: u32 = 10;
const EMR_SETVIEWPORTEXTEX: u32 = 11;
const EMR_SETVIEWPORTORGEX: u32 = 12;
const EMR_EOF: u32 = 14;
const EMR_SETPIXELV: u32 = 15;
const EMR_SETMAPMODE: u32 = 17;
const EMR_SETBKMODE: u32 = 18;
const EMR_SETPOLYFILLMODE: u32 = 19;
const EMR_SETTEXTALIGN: u32 = 22;
const EMR_SETTEXTCOLOR: u32 = 24;
const EMR_SETBKCOLOR: u32 = 25;
const EMR_MOVETOEX: u32 = 27;
const EMR_INTERSECTCLIPRECT: u32 = 30;
const EMR_SAVEDC: u32 = 33;
const EMR_RESTOREDC: u32 = 34;
const EMR_SETWORLDTRANSFORM: u32 = 35;
const EMR_MODIFYWORLDTRANSFORM: u32 = 36;
const EMR_SELECTOBJECT: u32 = 37;
const EMR_CREATEPEN: u32 = 38;
const EMR_CREATEBRUSHINDIRECT: u32 = 39;
const EMR_DELETEOBJECT: u32 = 40;
const EMR_ELLIPSE: u32 = 42;
const EMR_RECTANGLE: u32 = 43;
const EMR_ROUNDRECT: u32 = 44;
const EMR_LINETO: u32 = 54;
const EMR_BEGINPATH: u32 = 59;
const EMR_ENDPATH: u32 = 60;
const EMR_CLOSEFIGURE: u32 = 61;
const EMR_FILLPATH: u32 = 62;
const EMR_STROKEANDFILLPATH: u32 = 63;
const EMR_STROKEPATH: u32 = 64;
const EMR_ABORTPATH: u32 = 68;
const EMR_FILLRGN: u32 = 71;
const EMR_EXTSELECTCLIPRGN: u32 = 75;
const EMR_BITBLT: u32 = 76;
const EMR_STRETCHBLT: u32 = 77;
const EMR_STRETCHDIBITS: u32 = 81;
const EMR_EXTCREATEFONTINDIRECTW: u32 = 82;
const EMR_EXTTEXTOUTA: u32 = 83;
const EMR_EXTTEXTOUTW: u32 = 84;
const EMR_POLYBEZIER16: u32 = 85;
const EMR_POLYGON16: u32 = 86;
const EMR_POLYLINE16: u32 = 87;
const EMR_POLYBEZIERTO16: u32 = 88;
const EMR_POLYLINETO16: u32 = 89;
const EMR_POLYPOLYLINE16: u32 = 90;
const EMR_POLYPOLYGON16: u32 = 91;
const EMR_EXTCREATEPEN: u32 = 95;

// GDI constants
const MM_TEXT: u32 = 1;
const MM_LOMETRIC: u32 = 2;
const MM_HIMETRIC: u32 = 3;
const MM_LOENGLISH: u32 = 4;
const MM_HIENGLISH: u32 = 5;
const MM_TWIPS: u32 = 6;
const MM_ISOTROPIC: u32 = 7;
const MM_ANISOTROPIC: u32 = 8;

const TRANSPARENT_MODE: u32 = 1;
const OPAQUE_MODE: u32 = 2;

const ALTERNATE_FILL: u32 = 1;

const TA_UPDATECP: u32 = 0x0001;
const TA_RIGHT: u32 = 0x0002;
const TA_CENTER: u32 = 0x0006;
const TA_HORZ_MASK: u32 = 0x0006;
const TA_BOTTOM: u32 = 0x0008;
const TA_BASELINE: u32 = 0x0018;
const TA_VERT_MASK: u32 = 0x0018;

const ETO_OPAQUE: u32 = 0x0002;
const ETO_CLIPPED: u32 = 0x0004;
const ETO_GLYPH_INDEX: u32 = 0x0010;

const PS_STYLE_MASK: u32 = 0x0000_000F;
const PS_SOLID_STYLE: u32 = 0;
const PS_DASH_STYLE: u32 = 1;
const PS_DOT_STYLE: u32 = 2;
const PS_DASHDOT_STYLE: u32 = 3;
const PS_DASHDOTDOT_STYLE: u32 = 4;
const PS_NULL_STYLE: u32 = 5;

const BS_SOLID_STYLE: u32 = 0;
const BS_NULL_STYLE: u32 = 1;

const MWT_IDENTITY: u32 = 1;
const MWT_LEFTMULTIPLY: u32 = 2;
const MWT_RIGHTMULTIPLY: u32 = 3;
const MWT_SET: u32 = 4;

const RGN_COPY: u32 = 5;

const PATCOPY_ROP: u32 = 0x00F0_0021;
const BLACKNESS_ROP: u32 = 0x0000_0042;
const WHITENESS_ROP: u32 = 0x00FF_0062;

// Stock Objects (0x80000000 | index)
const STOCK_OBJECT_BASE: u32 = 0x8000_0000;

#[derive(Clone, Copy, Debug)]
struct Xform {
    m11: f32,
    m12: f32,
    m21: f32,
    m22: f32,
    dx: f32,
    dy: f32,
}

impl Default for Xform {
    fn default() -> Self {
        Self {
            m11: 1.0,
            m12: 0.0,
            m21: 0.0,
            m22: 1.0,
            dx: 0.0,
            dy: 0.0,
        }
    }
}

impl Xform {
    fn multiply(a: &Self, b: &Self) -> Self {
        Self {
            m11: a.m11 * b.m11 + a.m12 * b.m21,
            m12: a.m11 * b.m12 + a.m12 * b.m22,
            m21: a.m21 * b.m11 + a.m22 * b.m21,
            m22: a.m21 * b.m12 + a.m22 * b.m22,
            dx: a.dx * b.m11 + a.dy * b.m21 + b.dx,
            dy: a.dx * b.m12 + a.dy * b.m22 + b.dy,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PenSpec {
    style: u32,
    width: f32,
    color: D2D1_COLOR_F,
}

impl Default for PenSpec {
    fn default() -> Self {
        Self {
            style: PS_SOLID_STYLE,
            width: 1.0,
            color: colorref_to_d2d(0x0000_0000),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct BrushSpec {
    hollow: bool,
    color: D2D1_COLOR_F,
}

impl Default for BrushSpec {
    fn default() -> Self {
        Self {
            hollow: false,
            color: colorref_to_d2d(0x00FF_FFFF),
        }
    }
}

#[derive(Clone, Debug)]
struct FontSpec {
    face_name: String,
    height: i32,
    escapement: i32,
    weight: i32,
    italic: bool,
    underline: bool,
    strikeout: bool,
}

impl Default for FontSpec {
    fn default() -> Self {
        Self {
            face_name: "Arial".to_string(),
            height: -12,
            escapement: 0,
            weight: 400,
            italic: false,
            underline: false,
            strikeout: false,
        }
    }
}

#[derive(Clone, Debug)]
enum GdiObject {
    Pen(PenSpec),
    Brush(BrushSpec),
    Font(FontSpec),
}

#[derive(Clone, Debug)]
struct DcState {
    map_mode: u32,
    window_org: (i32, i32),
    window_ext: (i32, i32),
    viewport_org: (i32, i32),
    viewport_ext: (i32, i32),
    world_xform: Xform,
    pen: PenSpec,
    brush: BrushSpec,
    font: FontSpec,
    text_color: D2D1_COLOR_F,
    bk_color: D2D1_COLOR_F,
    bk_mode: u32,
    poly_fill_mode: u32,
    text_align: u32,
    cur_pos: (i32, i32),
    active_clips: u32,
}

impl Default for DcState {
    fn default() -> Self {
        Self {
            map_mode: MM_TEXT,
            window_org: (0, 0),
            window_ext: (1, 1),
            viewport_org: (0, 0),
            viewport_ext: (1, 1),
            world_xform: Xform::default(),
            pen: PenSpec::default(),
            brush: BrushSpec::default(),
            font: FontSpec::default(),
            text_color: colorref_to_d2d(0x0000_0000),
            bk_color: colorref_to_d2d(0x00FF_FFFF),
            bk_mode: OPAQUE_MODE,
            poly_fill_mode: ALTERNATE_FILL,
            text_align: 0,
            cur_pos: (0, 0),
            active_clips: 0,
        }
    }
}

#[derive(Clone, Debug)]
enum PathOp {
    MoveTo(D2D_POINT_2F),
    LineTo(D2D_POINT_2F),
    BezierTo(D2D_POINT_2F, D2D_POINT_2F, D2D_POINT_2F),
    CloseFigure,
}

fn colorref_to_d2d(cr: u32) -> D2D1_COLOR_F {
    let r = (cr & 0xFF) as f32 / 255.0;
    let g = ((cr >> 8) & 0xFF) as f32 / 255.0;
    let b = ((cr >> 16) & 0xFF) as f32 / 255.0;
    D2D1_COLOR_F { r, g, b, a: 1.0 }
}

fn u16_le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn i16_le(b: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([b[off], b[off + 1]])
}

fn u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn i32_le(b: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn f32_le(b: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn read_xform(b: &[u8], off: usize) -> Xform {
    Xform {
        m11: f32_le(b, off),
        m12: f32_le(b, off + 4),
        m21: f32_le(b, off + 8),
        m22: f32_le(b, off + 12),
        dx: f32_le(b, off + 16),
        dy: f32_le(b, off + 20),
    }
}

fn decode_ansi_bytes(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    unsafe {
        let len = MultiByteToWideChar(CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), bytes, None);
        if len > 0 {
            let mut wide = vec![0u16; len as usize];
            let written = MultiByteToWideChar(
                CP_ACP,
                MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0),
                bytes,
                Some(&mut wide),
            );
            if written > 0 {
                return String::from_utf16_lossy(&wide[..written as usize]);
            }
        }
    }
    String::from_utf8_lossy(bytes).into_owned()
}

pub struct EmfVectorPlayer<'a> {
    d2d_factory: &'a ID2D1Factory1,
    d2d_context: &'a ID2D1DeviceContext,
    dwrite_factory: &'a IDWriteFactory,
    wic_factory: &'a IWICImagingFactory,
    dpi_x: f32,
    dpi_y: f32,
    offset_x: f32,
    offset_y: f32,
    state: DcState,
    saved_stack: Vec<DcState>,
    objects: HashMap<u32, GdiObject>,
    in_path: bool,
    path_ops: Vec<PathOp>,
}

impl<'a> EmfVectorPlayer<'a> {
    pub fn new(
        d2d_factory: &'a ID2D1Factory1,
        d2d_context: &'a ID2D1DeviceContext,
        dwrite_factory: &'a IDWriteFactory,
        wic_factory: &'a IWICImagingFactory,
        header: &EmfHeaderInfo,
        offset: (f32, f32),
    ) -> Self {
        let (dev_cx, dev_cy) = header.szl_device;
        let (mm_cx, mm_cy) = header.szl_millimeters;

        let dpi_x = if dev_cx > 0 && mm_cx > 0 {
            (dev_cx as f32) / ((mm_cx as f32) / 25.4)
        } else {
            DIPS_PER_INCH
        };
        let dpi_y = if dev_cy > 0 && mm_cy > 0 {
            (dev_cy as f32) / ((mm_cy as f32) / 25.4)
        } else {
            DIPS_PER_INCH
        };

        Self {
            d2d_factory,
            d2d_context,
            dwrite_factory,
            wic_factory,
            dpi_x: if dpi_x > 1.0 { dpi_x } else { DIPS_PER_INCH },
            dpi_y: if dpi_y > 1.0 { dpi_y } else { DIPS_PER_INCH },
            offset_x: offset.0,
            offset_y: offset.1,
            state: DcState::default(),
            saved_stack: Vec::new(),
            objects: HashMap::new(),
            in_path: false,
            path_ops: Vec::new(),
        }
    }

    /// Maps logical GDI `(lx, ly)` coordinates to Direct2D DIPs `(px, py)`.
    fn lp_to_dip(&self, lx: i32, ly: i32) -> D2D_POINT_2F {
        let x = lx as f32;
        let y = ly as f32;
        let xf = &self.state.world_xform;
        let wx = x * xf.m11 + y * xf.m21 + xf.dx;
        let wy = x * xf.m12 + y * xf.m22 + xf.dy;

        let wo_x = self.state.window_org.0 as f32;
        let wo_y = self.state.window_org.1 as f32;
        let vo_x = self.state.viewport_org.0 as f32;
        let vo_y = self.state.viewport_org.1 as f32;

        let (dx, dy) = match self.state.map_mode {
            MM_ANISOTROPIC | MM_ISOTROPIC => {
                let we_x = (self.state.window_ext.0 as f32).abs().max(1.0)
                    * if self.state.window_ext.0 < 0 { -1.0 } else { 1.0 };
                let we_y = (self.state.window_ext.1 as f32).abs().max(1.0)
                    * if self.state.window_ext.1 < 0 { -1.0 } else { 1.0 };
                let ve_x = self.state.viewport_ext.0 as f32;
                let ve_y = self.state.viewport_ext.1 as f32;
                (
                    (wx - wo_x) * (ve_x / we_x) + vo_x,
                    (wy - wo_y) * (ve_y / we_y) + vo_y,
                )
            }
            MM_LOMETRIC => (
                (wx - wo_x) * (self.dpi_x / 254.0) + vo_x,
                -(wy - wo_y) * (self.dpi_y / 254.0) + vo_y,
            ),
            MM_HIMETRIC => (
                (wx - wo_x) * (self.dpi_x / 2540.0) + vo_x,
                -(wy - wo_y) * (self.dpi_y / 2540.0) + vo_y,
            ),
            MM_LOENGLISH => (
                (wx - wo_x) * (self.dpi_x / 100.0) + vo_x,
                -(wy - wo_y) * (self.dpi_y / 100.0) + vo_y,
            ),
            MM_HIENGLISH => (
                (wx - wo_x) * (self.dpi_x / 1000.0) + vo_x,
                -(wy - wo_y) * (self.dpi_y / 1000.0) + vo_y,
            ),
            MM_TWIPS => (
                (wx - wo_x) * (self.dpi_x / 1440.0) + vo_x,
                -(wy - wo_y) * (self.dpi_y / 1440.0) + vo_y,
            ),
            _ => (wx - wo_x + vo_x, wy - wo_y + vo_y), // MM_TEXT
        };

        D2D_POINT_2F {
            x: dx * (DIPS_PER_INCH / self.dpi_x) + self.offset_x,
            y: dy * (DIPS_PER_INCH / self.dpi_y) + self.offset_y,
        }
    }

    fn logical_length_y_to_dip(&self, len: f32) -> f32 {
        let p0 = self.lp_to_dip(0, 0);
        let p1 = self.lp_to_dip(0, len.round() as i32);
        let d = ((p1.x - p0.x).hypot(p1.y - p0.y)).abs();
        if d > 0.1 {
            d
        } else {
            (len.abs() * (DIPS_PER_INCH / self.dpi_y)).max(0.5)
        }
    }

    fn logical_pen_width_to_dip(&self, w: f32) -> f32 {
        if w <= 1.0 {
            // Cosmetic / 1-device-unit pen: render as crisp 0.75 DIP (~0.56 pt) hairline
            let dev_dip = DIPS_PER_INCH / self.dpi_x;
            return dev_dip.clamp(0.5, 1.0);
        }
        let p0 = self.lp_to_dip(0, 0);
        let p1 = self.lp_to_dip(w.round() as i32, 0);
        ((p1.x - p0.x).hypot(p1.y - p0.y)).max(0.5)
    }

    fn rect_to_dip(&self, l: i32, t: i32, r: i32, b: i32) -> D2D_RECT_F {
        let p1 = self.lp_to_dip(l, t);
        let p2 = self.lp_to_dip(r, b);
        D2D_RECT_F {
            left: p1.x.min(p2.x),
            top: p1.y.min(p2.y),
            right: p1.x.max(p2.x),
            bottom: p1.y.max(p2.y),
        }
    }

    fn make_solid_brush(&self, color: D2D1_COLOR_F) -> Option<ID2D1SolidColorBrush> {
        unsafe { self.d2d_context.CreateSolidColorBrush(&color, None).ok() }
    }

    fn make_stroke_style(&self, pen_style: u32) -> Option<ID2D1StrokeStyle> {
        let base_style = pen_style & PS_STYLE_MASK;
        if base_style == PS_SOLID_STYLE {
            return None;
        }
        let dash_style = match base_style {
            PS_DASH_STYLE => D2D1_DASH_STYLE_DASH,
            PS_DOT_STYLE => D2D1_DASH_STYLE_DOT,
            PS_DASHDOT_STYLE => D2D1_DASH_STYLE_DASH_DOT,
            PS_DASHDOTDOT_STYLE => D2D1_DASH_STYLE_DASH_DOT_DOT,
            _ => D2D1_DASH_STYLE_SOLID,
        };
        let props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_FLAT,
            endCap: D2D1_CAP_STYLE_FLAT,
            dashCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_MITER,
            miterLimit: 10.0,
            dashStyle: dash_style,
            dashOffset: 0.0,
        };
        unsafe { ID2D1Factory::CreateStrokeStyle(self.d2d_factory, &props, None).ok() }
    }

    fn select_stock_object(&mut self, idx: u32) {
        match idx {
            0 => {
                self.state.brush = BrushSpec {
                    hollow: false,
                    color: colorref_to_d2d(0x00FF_FFFF),
                };
            }
            1 => {
                self.state.brush = BrushSpec {
                    hollow: false,
                    color: colorref_to_d2d(0x00C0_C0C0),
                };
            }
            2 => {
                self.state.brush = BrushSpec {
                    hollow: false,
                    color: colorref_to_d2d(0x0080_8080),
                };
            }
            3 => {
                self.state.brush = BrushSpec {
                    hollow: false,
                    color: colorref_to_d2d(0x0040_4040),
                };
            }
            4 => {
                self.state.brush = BrushSpec {
                    hollow: false,
                    color: colorref_to_d2d(0x0000_0000),
                };
            }
            5 => {
                self.state.brush = BrushSpec {
                    hollow: true,
                    color: colorref_to_d2d(0),
                };
            }
            6 => {
                self.state.pen = PenSpec {
                    style: PS_SOLID_STYLE,
                    width: 1.0,
                    color: colorref_to_d2d(0x00FF_FFFF),
                };
            }
            7 => {
                self.state.pen = PenSpec {
                    style: PS_SOLID_STYLE,
                    width: 1.0,
                    color: colorref_to_d2d(0x0000_0000),
                };
            }
            8 => {
                self.state.pen = PenSpec {
                    style: PS_NULL_STYLE,
                    width: 0.0,
                    color: colorref_to_d2d(0),
                };
            }
            10 | 11 | 16 => {
                self.state.font = FontSpec {
                    face_name: "Courier New".to_string(),
                    ..FontSpec::default()
                };
            }
            12 | 13 | 14 | 17 => {
                self.state.font = FontSpec::default();
            }
            _ => {}
        }
    }

    fn stroke_and_fill_rect(&self, rect: &D2D_RECT_F) {
        unsafe {
            if !self.state.brush.hollow {
                if let Some(fill_brush) = self.make_solid_brush(self.state.brush.color) {
                    self.d2d_context.FillRectangle(rect, &fill_brush);
                }
            }
            if (self.state.pen.style & PS_STYLE_MASK) != PS_NULL_STYLE {
                if let Some(pen_brush) = self.make_solid_brush(self.state.pen.color) {
                    let w = self.logical_pen_width_to_dip(self.state.pen.width);
                    let style = self.make_stroke_style(self.state.pen.style);
                    self.d2d_context
                        .DrawRectangle(rect, &pen_brush, w, style.as_ref());
                }
            }
        }
    }

    fn build_poly_geometry(
        &self,
        polys: &[Vec<D2D_POINT_2F>],
        closed: bool,
        filled: bool,
    ) -> Option<ID2D1PathGeometry> {
        let geom: ID2D1PathGeometry =
            unsafe { ID2D1Factory::CreatePathGeometry(self.d2d_factory).ok()? };
        let sink: ID2D1GeometrySink = unsafe { geom.Open().ok()? };

        unsafe {
            sink.SetFillMode(if self.state.poly_fill_mode == ALTERNATE_FILL {
                D2D1_FILL_MODE_ALTERNATE
            } else {
                D2D1_FILL_MODE_WINDING
            });

            for pts in polys {
                if pts.len() < 2 {
                    continue;
                }
                sink.BeginFigure(
                    pts[0],
                    if filled {
                        D2D1_FIGURE_BEGIN_FILLED
                    } else {
                        D2D1_FIGURE_BEGIN_HOLLOW
                    },
                );
                sink.AddLines(&pts[1..]);
                sink.EndFigure(if closed {
                    D2D1_FIGURE_END_CLOSED
                } else {
                    D2D1_FIGURE_END_OPEN
                });
            }

            sink.Close().ok()?;
        }

        Some(geom)
    }

    fn build_recorded_path_geometry(&self, filled: bool) -> Option<ID2D1PathGeometry> {
        if self.path_ops.is_empty() {
            return None;
        }
        let geom: ID2D1PathGeometry =
            unsafe { ID2D1Factory::CreatePathGeometry(self.d2d_factory).ok()? };
        let sink: ID2D1GeometrySink = unsafe { geom.Open().ok()? };

        unsafe {
            sink.SetFillMode(if self.state.poly_fill_mode == ALTERNATE_FILL {
                D2D1_FILL_MODE_ALTERNATE
            } else {
                D2D1_FILL_MODE_WINDING
            });

            let mut figure_open = false;
            for op in &self.path_ops {
                match *op {
                    PathOp::MoveTo(pt) => {
                        if figure_open {
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        sink.BeginFigure(
                            pt,
                            if filled {
                                D2D1_FIGURE_BEGIN_FILLED
                            } else {
                                D2D1_FIGURE_BEGIN_HOLLOW
                            },
                        );
                        figure_open = true;
                    }
                    PathOp::LineTo(pt) => {
                        if !figure_open {
                            sink.BeginFigure(
                                pt,
                                if filled {
                                    D2D1_FIGURE_BEGIN_FILLED
                                } else {
                                    D2D1_FIGURE_BEGIN_HOLLOW
                                },
                            );
                            figure_open = true;
                        } else {
                            sink.AddLines(std::slice::from_ref(&pt));
                        }
                    }
                    PathOp::BezierTo(p1, p2, p3) => {
                        if figure_open {
                            let seg = D2D1_BEZIER_SEGMENT {
                                point1: p1,
                                point2: p2,
                                point3: p3,
                            };
                            sink.AddBeziers(std::slice::from_ref(&seg));
                        }
                    }
                    PathOp::CloseFigure => {
                        if figure_open {
                            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                            figure_open = false;
                        }
                    }
                }
            }

            if figure_open {
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
            }
            sink.Close().ok()?;
        }

        Some(geom)
    }

    fn render_geometry(&self, geom: &ID2D1PathGeometry, do_fill: bool, do_stroke: bool) {
        unsafe {
            if do_fill && !self.state.brush.hollow {
                if let Some(fill_brush) = self.make_solid_brush(self.state.brush.color) {
                    self.d2d_context.FillGeometry(geom, &fill_brush, None);
                }
            }
            if do_stroke && (self.state.pen.style & PS_STYLE_MASK) != PS_NULL_STYLE {
                if let Some(pen_brush) = self.make_solid_brush(self.state.pen.color) {
                    let w = self.logical_pen_width_to_dip(self.state.pen.width);
                    let style = self.make_stroke_style(self.state.pen.style);
                    self.d2d_context
                        .DrawGeometry(geom, &pen_brush, w, style.as_ref());
                }
            }
        }
    }

    fn draw_ext_text(&mut self, rec: &[u8], is_wide: bool) {
        if rec.len() < 76 {
            return;
        }
        let mut ref_x = i32_le(rec, 36);
        let mut ref_y = i32_le(rec, 40);
        let n_chars = u32_le(rec, 44) as usize;
        let off_string = u32_le(rec, 48) as usize;
        let f_options = u32_le(rec, 52);
        let rcl = (
            i32_le(rec, 56),
            i32_le(rec, 60),
            i32_le(rec, 64),
            i32_le(rec, 68),
        );

        if (self.state.text_align & TA_UPDATECP) != 0 {
            ref_x = self.state.cur_pos.0;
            ref_y = self.state.cur_pos.1;
        }

        let clip_rect = self.rect_to_dip(rcl.0, rcl.1, rcl.2, rcl.3);
        let has_valid_rect = clip_rect.right > clip_rect.left && clip_rect.bottom > clip_rect.top;

        // Handle ETO_OPAQUE background box (frequently used by FiveWin to clear cells!)
        if (f_options & ETO_OPAQUE) != 0 && has_valid_rect {
            if let Some(bg_brush) = self.make_solid_brush(self.state.bk_color) {
                unsafe {
                    self.d2d_context.FillRectangle(&clip_rect, &bg_brush);
                }
            }
        }

        if n_chars == 0 || (f_options & ETO_GLYPH_INDEX) != 0 {
            return;
        }

        let text_utf16: Vec<u16> = if is_wide {
            let byte_len = n_chars.saturating_mul(2);
            if off_string == 0 || off_string + byte_len > rec.len() {
                return;
            }
            (0..n_chars)
                .map(|i| u16_le(rec, off_string + i * 2))
                .take_while(|&ch| ch != 0)
                .collect()
        } else {
            if off_string == 0 || off_string + n_chars > rec.len() {
                return;
            }
            let raw = &rec[off_string..off_string + n_chars];
            let trimmed = raw.split(|&b| b == 0).next().unwrap_or(raw);
            decode_ansi_bytes(trimmed).encode_utf16().collect()
        };

        if text_utf16.is_empty() {
            return;
        }

        let raw_h = self.state.font.height as f32;
        // Negative lfHeight = character em-height; positive lfHeight = cell height (~1.13 * em).
        let em_logical = if raw_h < 0.0 {
            raw_h.abs()
        } else if raw_h > 0.0 {
            raw_h * 0.88
        } else {
            12.0
        };
        let font_size_dip = self.logical_length_y_to_dip(em_logical).max(1.0);

        let weight = DWRITE_FONT_WEIGHT(self.state.font.weight.clamp(100, 950) as i32);
        let style = if self.state.font.italic {
            DWRITE_FONT_STYLE_ITALIC
        } else {
            DWRITE_FONT_STYLE_NORMAL
        };

        let face_wide: Vec<u16> = if self.state.font.face_name.trim().is_empty() {
            "Arial\0".encode_utf16().collect()
        } else {
            self.state
                .font
                .face_name
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect()
        };

        let format: IDWriteTextFormat = unsafe {
            match self.dwrite_factory.CreateTextFormat(
                PCWSTR(face_wide.as_ptr()),
                None,
                weight,
                style,
                DWRITE_FONT_STRETCH_NORMAL,
                font_size_dip,
                w!(""),
            ) {
                Ok(f) => f,
                Err(_) => match self.dwrite_factory.CreateTextFormat(
                    w!("Arial"),
                    None,
                    weight,
                    style,
                    DWRITE_FONT_STRETCH_NORMAL,
                    font_size_dip,
                    w!(""),
                ) {
                    Ok(f) => f,
                    Err(_) => return,
                },
            }
        };

        let layout: IDWriteTextLayout = unsafe {
            match self
                .dwrite_factory
                .CreateTextLayout(&text_utf16, &format, 32_768.0, 32_768.0)
            {
                Ok(l) => l,
                Err(_) => return,
            }
        };

        let range = DWRITE_TEXT_RANGE {
            startPosition: 0,
            length: text_utf16.len() as u32,
        };
        unsafe {
            if self.state.font.underline {
                let _ = layout.SetUnderline(true, range);
            }
            if self.state.font.strikeout {
                let _ = layout.SetStrikethrough(true, range);
            }
        }

        let anchor = self.lp_to_dip(ref_x, ref_y);
        let mut draw_x = anchor.x;
        let mut draw_y = anchor.y;
        let mut layout_w = 0.0_f32;
        let mut layout_h = font_size_dip;

        let mut metrics = DWRITE_TEXT_METRICS::default();
        if unsafe { layout.GetMetrics(&mut metrics) }.is_ok() {
            layout_w = metrics.widthIncludingTrailingWhitespace;
            layout_h = metrics.height;

            match self.state.text_align & TA_HORZ_MASK {
                TA_RIGHT => draw_x -= layout_w,
                TA_CENTER => draw_x -= layout_w * 0.5,
                _ => {}
            }

            match self.state.text_align & TA_VERT_MASK {
                TA_BOTTOM => draw_y -= layout_h,
                TA_BASELINE => {
                    let mut line_metrics = [DWRITE_LINE_METRICS::default(); 1];
                    let mut count = 0u32;
                    if unsafe { layout.GetLineMetrics(Some(&mut line_metrics), &mut count) }.is_ok()
                        && count > 0
                    {
                        draw_y -= line_metrics[0].baseline;
                    } else {
                        draw_y -= layout_h * 0.8;
                    }
                }
                _ => {}
            }
        }

        let pushed_clip = (f_options & ETO_CLIPPED) != 0 && has_valid_rect;
        unsafe {
            if pushed_clip {
                self.d2d_context
                    .PushAxisAlignedClip(&clip_rect, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            }

            // Paint opaque text background cell when bk_mode == OPAQUE and ETO_OPAQUE wasn't already full-rect
            if self.state.bk_mode == OPAQUE_MODE && (f_options & ETO_OPAQUE) == 0 && layout_w > 0.0
            {
                if let Some(bg_brush) = self.make_solid_brush(self.state.bk_color) {
                    let bg_rect = D2D_RECT_F {
                        left: draw_x,
                        top: draw_y,
                        right: draw_x + layout_w,
                        bottom: draw_y + layout_h,
                    };
                    self.d2d_context.FillRectangle(&bg_rect, &bg_brush);
                }
            }

            if let Some(text_brush) = self.make_solid_brush(self.state.text_color) {
                if self.state.font.escapement != 0 {
                    // GDI lfEscapement is counter-clockwise in tenths of a degree.
                    let angle_rad = -(self.state.font.escapement as f32 / 10.0).to_radians();
                    let (sin_a, cos_a) = angle_rad.sin_cos();
                    let dx = draw_x - anchor.x;
                    let dy = draw_y - anchor.y;
                    let rot = Matrix3x2 {
                        M11: cos_a,
                        M12: sin_a,
                        M21: -sin_a,
                        M22: cos_a,
                        M31: anchor.x + dx * cos_a - dy * sin_a,
                        M32: anchor.y + dx * sin_a + dy * cos_a,
                    };
                    self.d2d_context.SetTransform(&rot);
                    self.d2d_context.DrawTextLayout(
                        D2D_POINT_2F { x: 0.0, y: 0.0 },
                        &layout,
                        &text_brush,
                        D2D1_DRAW_TEXT_OPTIONS_NONE,
                    );
                    self.d2d_context.SetTransform(&Matrix3x2::identity());
                } else {
                    self.d2d_context.DrawTextLayout(
                        D2D_POINT_2F {
                            x: draw_x,
                            y: draw_y,
                        },
                        &layout,
                        &text_brush,
                        D2D1_DRAW_TEXT_OPTIONS_NONE,
                    );
                }
            }

            if pushed_clip {
                self.d2d_context.PopAxisAlignedClip();
            }
        }

        if (self.state.text_align & TA_UPDATECP) != 0 && layout_w > 0.0 {
            let advance_lp = (layout_w * (self.dpi_x / DIPS_PER_INCH)).round() as i32;
            self.state.cur_pos.0 += advance_lp;
        }
    }

    fn draw_dib(
        &self,
        rec: &[u8],
        dest: (i32, i32, i32, i32),
        off_bmi: usize,
        cb_bmi: usize,
        off_bits: usize,
        cb_bits: usize,
        dw_rop: u32,
    ) {
        let dest_rect =
            self.rect_to_dip(dest.0, dest.1, dest.0 + dest.2, dest.1 + dest.3);

        // Pattern/solid fills encoded via BitBlt/StretchBlt with no source bitmap
        if cb_bmi == 0 || cb_bits == 0 {
            let fill_color = match dw_rop {
                PATCOPY_ROP if !self.state.brush.hollow => Some(self.state.brush.color),
                WHITENESS_ROP => Some(colorref_to_d2d(0x00FF_FFFF)),
                BLACKNESS_ROP => Some(colorref_to_d2d(0x0000_0000)),
                _ => None,
            };
            if let Some(color) = fill_color {
                if let Some(b) = self.make_solid_brush(color) {
                    unsafe {
                        self.d2d_context.FillRectangle(&dest_rect, &b);
                    }
                }
            }
            return;
        }

        if off_bmi + cb_bmi > rec.len() || off_bits + cb_bits > rec.len() {
            return;
        }

        // Synthesize a valid in-memory BMP container (14-byte BITMAPFILEHEADER + BMI + Bits)
        let bf_off_bits = (14 + cb_bmi) as u32;
        let file_size = bf_off_bits.saturating_add(cb_bits as u32);
        let mut bmp = Vec::with_capacity(file_size as usize);
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&file_size.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&bf_off_bits.to_le_bytes());
        bmp.extend_from_slice(&rec[off_bmi..off_bmi + cb_bmi]);
        bmp.extend_from_slice(&rec[off_bits..off_bits + cb_bits]);

        unsafe {
            let Some(stream): Option<IStream> = SHCreateMemStream(Some(&bmp)) else {
                return;
            };
            let Ok(decoder) = self.wic_factory.CreateDecoderFromStream(
                &stream,
                std::ptr::null(),
                WICDecodeMetadataCacheOnDemand,
            ) else {
                return;
            };
            let Ok(frame) = decoder.GetFrame(0) else {
                return;
            };
            let Ok(converter): Result<IWICFormatConverter, _> =
                self.wic_factory.CreateFormatConverter()
            else {
                return;
            };
            if converter
                .Initialize(
                    &frame,
                    &GUID_WICPixelFormat32bppPBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeCustom,
                )
                .is_err()
            {
                return;
            };
            let mut width = 0u32;
            let mut height = 0u32;
            if converter.GetSize(&mut width, &mut height).is_err() || width == 0 || height == 0 {
                return;
            }
            let stride = width.saturating_mul(4);
            let buf_size = (stride as usize).saturating_mul(height as usize);
            let mut pixels = vec![0u8; buf_size];
            if converter
                .CopyPixels(std::ptr::null(), stride, &mut pixels)
                .is_err()
            {
                return;
            }
            let bmp_props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: DIPS_PER_INCH,
                dpiY: DIPS_PER_INCH,
            };
            let Ok(d2d_bmp): Result<ID2D1Bitmap, _> = ID2D1RenderTarget::CreateBitmap(
                self.d2d_context,
                D2D_SIZE_U { width, height },
                Some(pixels.as_ptr() as *const std::ffi::c_void),
                stride,
                &bmp_props,
            ) else {
                return;
            };

            ID2D1RenderTarget::DrawBitmap(
                self.d2d_context,
                &d2d_bmp,
                Some(&dest_rect),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    }

    fn parse_points32(&self, rec: &[u8], count_off: usize, pts_off: usize) -> Vec<D2D_POINT_2F> {
        if rec.len() < pts_off {
            return Vec::new();
        }
        let count = u32_le(rec, count_off) as usize;
        let needed = pts_off.saturating_add(count.saturating_mul(8));
        if rec.len() < needed {
            return Vec::new();
        }
        (0..count)
            .map(|i| {
                let x = i32_le(rec, pts_off + i * 8);
                let y = i32_le(rec, pts_off + i * 8 + 4);
                self.lp_to_dip(x, y)
            })
            .collect()
    }

    fn parse_points16(&self, rec: &[u8], count_off: usize, pts_off: usize) -> Vec<D2D_POINT_2F> {
        if rec.len() < pts_off {
            return Vec::new();
        }
        let count = u32_le(rec, count_off) as usize;
        let needed = pts_off.saturating_add(count.saturating_mul(4));
        if rec.len() < needed {
            return Vec::new();
        }
        (0..count)
            .map(|i| {
                let x = i16_le(rec, pts_off + i * 4) as i32;
                let y = i16_le(rec, pts_off + i * 4 + 2) as i32;
                self.lp_to_dip(x, y)
            })
            .collect()
    }

    fn parse_poly_polys(
        &self,
        rec: &[u8],
        is_16bit: bool,
    ) -> Vec<Vec<D2D_POINT_2F>> {
        if rec.len() < 32 {
            return Vec::new();
        }
        let n_polys = u32_le(rec, 24) as usize;
        let counts_end = 32usize.saturating_add(n_polys.saturating_mul(4));
        if rec.len() < counts_end {
            return Vec::new();
        }
        let counts: Vec<usize> = (0..n_polys)
            .map(|i| u32_le(rec, 32 + i * 4) as usize)
            .collect();

        let stride = if is_16bit { 4usize } else { 8usize };
        let mut cursor = counts_end;
        let mut out = Vec::with_capacity(n_polys);

        for c in counts {
            let end = cursor.saturating_add(c.saturating_mul(stride));
            if end > rec.len() {
                break;
            }
            let mut poly = Vec::with_capacity(c);
            for i in 0..c {
                let off = cursor + i * stride;
                let (x, y) = if is_16bit {
                    (i16_le(rec, off) as i32, i16_le(rec, off + 2) as i32)
                } else {
                    (i32_le(rec, off), i32_le(rec, off + 4))
                };
                poly.push(self.lp_to_dip(x, y));
            }
            out.push(poly);
            cursor = end;
        }
        out
    }

    fn pop_clips(&mut self, count: u32) {
        for _ in 0..count {
            unsafe {
                self.d2d_context.PopAxisAlignedClip();
            }
        }
    }

    /// Plays all EMF records as native Direct2D vector geometries and DirectWrite text layouts.
    pub fn play(&mut self, emf_bytes: &[u8]) -> Result<(), RemfError> {
        let mut pos = 0usize;

        while pos + 8 <= emf_bytes.len() {
            let rec_type = u32_le(emf_bytes, pos);
            let rec_size = u32_le(emf_bytes, pos + 4) as usize;
            if rec_size < 8 || pos + rec_size > emf_bytes.len() {
                break;
            }
            let rec = &emf_bytes[pos..pos + rec_size];
            pos += rec_size;

            match rec_type {
                EMR_HEADER => {}
                EMR_EOF => break,

                EMR_SAVEDC => {
                    let mut snapshot = self.state.clone();
                    snapshot.active_clips = 0;
                    self.saved_stack.push(snapshot);
                }
                EMR_RESTOREDC => {
                    if rec.len() >= 12 {
                        let rel = i32_le(rec, 8);
                        let pops = if rel < 0 {
                            (-rel) as usize
                        } else {
                            1
                        };
                        for _ in 0..pops {
                            if let Some(prev) = self.saved_stack.pop() {
                                self.pop_clips(self.state.active_clips);
                                self.state = prev;
                            }
                        }
                    }
                }

                EMR_SETMAPMODE => {
                    if rec.len() >= 12 {
                        self.state.map_mode = u32_le(rec, 8);
                    }
                }
                EMR_SETWINDOWEXTEX => {
                    if rec.len() >= 16 {
                        self.state.window_ext = (i32_le(rec, 8), i32_le(rec, 12));
                    }
                }
                EMR_SETWINDOWORGEX => {
                    if rec.len() >= 16 {
                        self.state.window_org = (i32_le(rec, 8), i32_le(rec, 12));
                    }
                }
                EMR_SETVIEWPORTEXTEX => {
                    if rec.len() >= 16 {
                        self.state.viewport_ext = (i32_le(rec, 8), i32_le(rec, 12));
                    }
                }
                EMR_SETVIEWPORTORGEX => {
                    if rec.len() >= 16 {
                        self.state.viewport_org = (i32_le(rec, 8), i32_le(rec, 12));
                    }
                }
                EMR_SETWORLDTRANSFORM => {
                    if rec.len() >= 32 {
                        self.state.world_xform = read_xform(rec, 8);
                    }
                }
                EMR_MODIFYWORLDTRANSFORM => {
                    if rec.len() >= 36 {
                        let xf = read_xform(rec, 8);
                        let mode = u32_le(rec, 32);
                        match mode {
                            MWT_IDENTITY => self.state.world_xform = Xform::default(),
                            MWT_LEFTMULTIPLY => {
                                self.state.world_xform =
                                    Xform::multiply(&xf, &self.state.world_xform);
                            }
                            MWT_RIGHTMULTIPLY => {
                                self.state.world_xform =
                                    Xform::multiply(&self.state.world_xform, &xf);
                            }
                            MWT_SET => self.state.world_xform = xf,
                            _ => {}
                        }
                    }
                }

                EMR_SETBKMODE => {
                    if rec.len() >= 12 {
                        self.state.bk_mode = u32_le(rec, 8);
                    }
                }
                EMR_SETPOLYFILLMODE => {
                    if rec.len() >= 12 {
                        self.state.poly_fill_mode = u32_le(rec, 8);
                    }
                }
                EMR_SETTEXTALIGN => {
                    if rec.len() >= 12 {
                        self.state.text_align = u32_le(rec, 8);
                    }
                }
                EMR_SETTEXTCOLOR => {
                    if rec.len() >= 12 {
                        self.state.text_color = colorref_to_d2d(u32_le(rec, 8));
                    }
                }
                EMR_SETBKCOLOR => {
                    if rec.len() >= 12 {
                        self.state.bk_color = colorref_to_d2d(u32_le(rec, 8));
                    }
                }

                EMR_CREATEPEN => {
                    if rec.len() >= 28 {
                        let ih = u32_le(rec, 8);
                        let style = u32_le(rec, 12);
                        let width = i32_le(rec, 16).max(0) as f32;
                        let color = colorref_to_d2d(u32_le(rec, 24));
                        self.objects
                            .insert(ih, GdiObject::Pen(PenSpec { style, width, color }));
                    }
                }
                EMR_EXTCREATEPEN => {
                    if rec.len() >= 44 {
                        let ih = u32_le(rec, 8);
                        let style = u32_le(rec, 28);
                        let width = u32_le(rec, 32) as f32;
                        let brush_style = u32_le(rec, 36);
                        let final_style = if brush_style == BS_NULL_STYLE {
                            PS_NULL_STYLE
                        } else {
                            style
                        };
                        let color = colorref_to_d2d(u32_le(rec, 40));
                        self.objects.insert(
                            ih,
                            GdiObject::Pen(PenSpec {
                                style: final_style,
                                width,
                                color,
                            }),
                        );
                    }
                }
                EMR_CREATEBRUSHINDIRECT => {
                    if rec.len() >= 24 {
                        let ih = u32_le(rec, 8);
                        let lb_style = u32_le(rec, 12);
                        let color = colorref_to_d2d(u32_le(rec, 16));
                        self.objects.insert(
                            ih,
                            GdiObject::Brush(BrushSpec {
                                hollow: lb_style == BS_NULL_STYLE,
                                color,
                            }),
                        );
                    }
                }
                EMR_EXTCREATEFONTINDIRECTW => {
                    if rec.len() >= 104 {
                        let ih = u32_le(rec, 8);
                        let height = i32_le(rec, 12);
                        let escapement = i32_le(rec, 20);
                        let weight = i32_le(rec, 28);
                        let italic = rec[32] != 0;
                        let underline = rec[33] != 0;
                        let strikeout = rec[34] != 0;
                        let name_units: Vec<u16> = (0..32)
                            .map(|i| u16_le(rec, 40 + i * 2))
                            .take_while(|&c| c != 0)
                            .collect();
                        let face_name = String::from_utf16_lossy(&name_units);
                        self.objects.insert(
                            ih,
                            GdiObject::Font(FontSpec {
                                face_name,
                                height,
                                escapement,
                                weight: if weight > 0 { weight } else { 400 },
                                italic,
                                underline,
                                strikeout,
                            }),
                        );
                    }
                }
                EMR_SELECTOBJECT => {
                    if rec.len() >= 12 {
                        let ih = u32_le(rec, 8);
                        if (ih & STOCK_OBJECT_BASE) != 0 {
                            self.select_stock_object(ih & !STOCK_OBJECT_BASE);
                        } else if let Some(obj) = self.objects.get(&ih).cloned() {
                            match obj {
                                GdiObject::Pen(p) => self.state.pen = p,
                                GdiObject::Brush(b) => self.state.brush = b,
                                GdiObject::Font(f) => self.state.font = f,
                            }
                        }
                    }
                }
                EMR_DELETEOBJECT => {
                    if rec.len() >= 12 {
                        let ih = u32_le(rec, 8);
                        self.objects.remove(&ih);
                    }
                }

                EMR_INTERSECTCLIPRECT => {
                    if rec.len() >= 24 {
                        let clip = self.rect_to_dip(
                            i32_le(rec, 8),
                            i32_le(rec, 12),
                            i32_le(rec, 16),
                            i32_le(rec, 20),
                        );
                        unsafe {
                            self.d2d_context
                                .PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                        }
                        self.state.active_clips += 1;
                    }
                }
                EMR_EXTSELECTCLIPRGN => {
                    if rec.len() >= 16 {
                        let cb_rgn = u32_le(rec, 8);
                        let mode = u32_le(rec, 12);
                        if mode == RGN_COPY && cb_rgn == 0 {
                            let n = self.state.active_clips;
                            self.pop_clips(n);
                            self.state.active_clips = 0;
                        }
                    }
                }

                // Path bracket controls
                EMR_BEGINPATH => {
                    self.in_path = true;
                    self.path_ops.clear();
                }
                EMR_ENDPATH => {
                    self.in_path = false;
                }
                EMR_ABORTPATH => {
                    self.in_path = false;
                    self.path_ops.clear();
                }
                EMR_CLOSEFIGURE => {
                    if self.in_path {
                        self.path_ops.push(PathOp::CloseFigure);
                    }
                }
                EMR_FILLPATH => {
                    if let Some(geom) = self.build_recorded_path_geometry(true) {
                        self.render_geometry(&geom, true, false);
                    }
                    self.path_ops.clear();
                }
                EMR_STROKEPATH => {
                    if let Some(geom) = self.build_recorded_path_geometry(false) {
                        self.render_geometry(&geom, false, true);
                    }
                    self.path_ops.clear();
                }
                EMR_STROKEANDFILLPATH => {
                    if let Some(geom) = self.build_recorded_path_geometry(true) {
                        self.render_geometry(&geom, true, true);
                    }
                    self.path_ops.clear();
                }

                EMR_MOVETOEX => {
                    if rec.len() >= 16 {
                        let x = i32_le(rec, 8);
                        let y = i32_le(rec, 12);
                        self.state.cur_pos = (x, y);
                        if self.in_path {
                            let pt = self.lp_to_dip(x, y);
                            self.path_ops.push(PathOp::MoveTo(pt));
                        }
                    }
                }
                EMR_LINETO => {
                    if rec.len() >= 16 {
                        let x = i32_le(rec, 8);
                        let y = i32_le(rec, 12);
                        let p0 = self.lp_to_dip(self.state.cur_pos.0, self.state.cur_pos.1);
                        let p1 = self.lp_to_dip(x, y);
                        self.state.cur_pos = (x, y);

                        if self.in_path {
                            self.path_ops.push(PathOp::LineTo(p1));
                        } else if (self.state.pen.style & PS_STYLE_MASK) != PS_NULL_STYLE {
                            if let Some(pen_brush) = self.make_solid_brush(self.state.pen.color) {
                                let w = self.logical_pen_width_to_dip(self.state.pen.width);
                                let style = self.make_stroke_style(self.state.pen.style);
                                unsafe {
                                    self.d2d_context
                                        .DrawLine(p0, p1, &pen_brush, w, style.as_ref());
                                }
                            }
                        }
                    }
                }
                EMR_SETPIXELV => {
                    if rec.len() >= 20 {
                        let pt = self.lp_to_dip(i32_le(rec, 8), i32_le(rec, 12));
                        let color = colorref_to_d2d(u32_le(rec, 16));
                        if let Some(b) = self.make_solid_brush(color) {
                            let r = D2D_RECT_F {
                                left: pt.x,
                                top: pt.y,
                                right: pt.x + 0.75,
                                bottom: pt.y + 0.75,
                            };
                            unsafe {
                                self.d2d_context.FillRectangle(&r, &b);
                            }
                        }
                    }
                }

                EMR_RECTANGLE => {
                    if rec.len() >= 24 {
                        let r = self.rect_to_dip(
                            i32_le(rec, 8),
                            i32_le(rec, 12),
                            i32_le(rec, 16),
                            i32_le(rec, 20),
                        );
                        if self.in_path {
                            self.path_ops.push(PathOp::MoveTo(D2D_POINT_2F {
                                x: r.left,
                                y: r.top,
                            }));
                            self.path_ops.push(PathOp::LineTo(D2D_POINT_2F {
                                x: r.right,
                                y: r.top,
                            }));
                            self.path_ops.push(PathOp::LineTo(D2D_POINT_2F {
                                x: r.right,
                                y: r.bottom,
                            }));
                            self.path_ops.push(PathOp::LineTo(D2D_POINT_2F {
                                x: r.left,
                                y: r.bottom,
                            }));
                            self.path_ops.push(PathOp::CloseFigure);
                        } else {
                            self.stroke_and_fill_rect(&r);
                        }
                    }
                }
                EMR_ROUNDRECT => {
                    if rec.len() >= 32 {
                        let r = self.rect_to_dip(
                            i32_le(rec, 8),
                            i32_le(rec, 12),
                            i32_le(rec, 16),
                            i32_le(rec, 20),
                        );
                        let c0 = self.lp_to_dip(0, 0);
                        let c1 = self.lp_to_dip(i32_le(rec, 24), i32_le(rec, 28));
                        let rr = D2D1_ROUNDED_RECT {
                            rect: r,
                            radiusX: ((c1.x - c0.x).abs() * 0.5).max(0.0),
                            radiusY: ((c1.y - c0.y).abs() * 0.5).max(0.0),
                        };
                        unsafe {
                            if !self.state.brush.hollow {
                                if let Some(b) = self.make_solid_brush(self.state.brush.color) {
                                    self.d2d_context.FillRoundedRectangle(&rr, &b);
                                }
                            }
                            if (self.state.pen.style & PS_STYLE_MASK) != PS_NULL_STYLE {
                                if let Some(b) = self.make_solid_brush(self.state.pen.color) {
                                    let w = self.logical_pen_width_to_dip(self.state.pen.width);
                                    let style = self.make_stroke_style(self.state.pen.style);
                                    self.d2d_context
                                        .DrawRoundedRectangle(&rr, &b, w, style.as_ref());
                                }
                            }
                        }
                    }
                }
                EMR_ELLIPSE => {
                    if rec.len() >= 24 {
                        let r = self.rect_to_dip(
                            i32_le(rec, 8),
                            i32_le(rec, 12),
                            i32_le(rec, 16),
                            i32_le(rec, 20),
                        );
                        let el = D2D1_ELLIPSE {
                            point: D2D_POINT_2F {
                                x: (r.left + r.right) * 0.5,
                                y: (r.top + r.bottom) * 0.5,
                            },
                            radiusX: (r.right - r.left) * 0.5,
                            radiusY: (r.bottom - r.top) * 0.5,
                        };
                        unsafe {
                            if !self.state.brush.hollow {
                                if let Some(b) = self.make_solid_brush(self.state.brush.color) {
                                    self.d2d_context.FillEllipse(&el, &b);
                                }
                            }
                            if (self.state.pen.style & PS_STYLE_MASK) != PS_NULL_STYLE {
                                if let Some(b) = self.make_solid_brush(self.state.pen.color) {
                                    let w = self.logical_pen_width_to_dip(self.state.pen.width);
                                    let style = self.make_stroke_style(self.state.pen.style);
                                    self.d2d_context.DrawEllipse(&el, &b, w, style.as_ref());
                                }
                            }
                        }
                    }
                }

                EMR_POLYLINE | EMR_POLYLINE16 => {
                    let pts = if rec_type == EMR_POLYLINE16 {
                        self.parse_points16(rec, 24, 28)
                    } else {
                        self.parse_points32(rec, 24, 28)
                    };
                    if self.in_path {
                        if let Some((&first, rest)) = pts.split_first() {
                            self.path_ops.push(PathOp::MoveTo(first));
                            for &p in rest {
                                self.path_ops.push(PathOp::LineTo(p));
                            }
                        }
                    } else if let Some(geom) = self.build_poly_geometry(&[pts], false, false) {
                        self.render_geometry(&geom, false, true);
                    }
                }
                EMR_POLYLINETO | EMR_POLYLINETO16 => {
                    let is16 = rec_type == EMR_POLYLINETO16;
                    let pts = if is16 {
                        self.parse_points16(rec, 24, 28)
                    } else {
                        self.parse_points32(rec, 24, 28)
                    };
                    if !pts.is_empty() {
                        let start = self.lp_to_dip(self.state.cur_pos.0, self.state.cur_pos.1);
                        // Update cur_pos to last raw logical point
                        let cnt = u32_le(rec, 24) as usize;
                        if is16 {
                            let off = 28 + (cnt - 1) * 4;
                            self.state.cur_pos =
                                (i16_le(rec, off) as i32, i16_le(rec, off + 2) as i32);
                        } else {
                            let off = 28 + (cnt - 1) * 8;
                            self.state.cur_pos = (i32_le(rec, off), i32_le(rec, off + 4));
                        }

                        if self.in_path {
                            for &p in &pts {
                                self.path_ops.push(PathOp::LineTo(p));
                            }
                        } else {
                            let mut all = Vec::with_capacity(pts.len() + 1);
                            all.push(start);
                            all.extend_from_slice(&pts);
                            if let Some(geom) = self.build_poly_geometry(&[all], false, false) {
                                self.render_geometry(&geom, false, true);
                            }
                        }
                    }
                }
                EMR_POLYGON | EMR_POLYGON16 => {
                    let pts = if rec_type == EMR_POLYGON16 {
                        self.parse_points16(rec, 24, 28)
                    } else {
                        self.parse_points32(rec, 24, 28)
                    };
                    if self.in_path {
                        if let Some((&first, rest)) = pts.split_first() {
                            self.path_ops.push(PathOp::MoveTo(first));
                            for &p in rest {
                                self.path_ops.push(PathOp::LineTo(p));
                            }
                            self.path_ops.push(PathOp::CloseFigure);
                        }
                    } else if let Some(geom) = self.build_poly_geometry(&[pts], true, true) {
                        self.render_geometry(&geom, true, true);
                    }
                }
                EMR_POLYPOLYLINE | EMR_POLYPOLYLINE16 => {
                    let polys = self.parse_poly_polys(rec, rec_type == EMR_POLYPOLYLINE16);
                    if let Some(geom) = self.build_poly_geometry(&polys, false, false) {
                        self.render_geometry(&geom, false, true);
                    }
                }
                EMR_POLYPOLYGON | EMR_POLYPOLYGON16 => {
                    let polys = self.parse_poly_polys(rec, rec_type == EMR_POLYPOLYGON16);
                    if let Some(geom) = self.build_poly_geometry(&polys, true, true) {
                        self.render_geometry(&geom, true, true);
                    }
                }
                EMR_POLYBEZIER | EMR_POLYBEZIER16 | EMR_POLYBEZIERTO | EMR_POLYBEZIERTO16 => {
                    let is16 = matches!(rec_type, EMR_POLYBEZIER16 | EMR_POLYBEZIERTO16);
                    let is_to = matches!(rec_type, EMR_POLYBEZIERTO | EMR_POLYBEZIERTO16);
                    let raw_pts = if is16 {
                        self.parse_points16(rec, 24, 28)
                    } else {
                        self.parse_points32(rec, 24, 28)
                    };
                    let (start, seg_pts) = if is_to {
                        let s = self.lp_to_dip(self.state.cur_pos.0, self.state.cur_pos.1);
                        let cnt = u32_le(rec, 24) as usize;
                        if cnt > 0 {
                            if is16 {
                                let off = 28 + (cnt - 1) * 4;
                                self.state.cur_pos =
                                    (i16_le(rec, off) as i32, i16_le(rec, off + 2) as i32);
                            } else {
                                let off = 28 + (cnt - 1) * 8;
                                self.state.cur_pos = (i32_le(rec, off), i32_le(rec, off + 4));
                            }
                        }
                        (Some(s), raw_pts.as_slice())
                    } else if let Some((&first, rest)) = raw_pts.split_first() {
                        (Some(first), rest)
                    } else {
                        (None, &[][..])
                    };

                    if let Some(p0) = start {
                        if self.in_path {
                            if !is_to {
                                self.path_ops.push(PathOp::MoveTo(p0));
                            }
                            for chunk in seg_pts.chunks_exact(3) {
                                self.path_ops
                                    .push(PathOp::BezierTo(chunk[0], chunk[1], chunk[2]));
                            }
                        } else if seg_pts.len() >= 3 {
                            if let Ok(geom) =
                                unsafe { ID2D1Factory::CreatePathGeometry(self.d2d_factory) }
                            {
                                if let Ok(sink) = unsafe { geom.Open() } {
                                    unsafe {
                                        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
                                        for chunk in seg_pts.chunks_exact(3) {
                                            let seg = D2D1_BEZIER_SEGMENT {
                                                point1: chunk[0],
                                                point2: chunk[1],
                                                point3: chunk[2],
                                            };
                                            sink.AddBeziers(std::slice::from_ref(&seg));
                                        }
                                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                                        if sink.Close().is_ok() {
                                            self.render_geometry(&geom, false, true);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                EMR_FILLRGN => {
                    if rec.len() >= 64 {
                        let cb_rgn = u32_le(rec, 24) as usize;
                        let ih_brush = u32_le(rec, 28);
                        let brush = if (ih_brush & STOCK_OBJECT_BASE) != 0 {
                            self.state.brush
                        } else if let Some(GdiObject::Brush(b)) = self.objects.get(&ih_brush) {
                            *b
                        } else {
                            self.state.brush
                        };
                        if !brush.hollow && 32 + cb_rgn <= rec.len() && cb_rgn >= 32 {
                            let n_rects = u32_le(rec, 32 + 8) as usize;
                            if let Some(fill_b) = self.make_solid_brush(brush.color) {
                                for i in 0..n_rects {
                                    let roff = 64 + i * 16;
                                    if roff + 16 > 32 + cb_rgn {
                                        break;
                                    }
                                    let r = self.rect_to_dip(
                                        i32_le(rec, roff),
                                        i32_le(rec, roff + 4),
                                        i32_le(rec, roff + 8),
                                        i32_le(rec, roff + 12),
                                    );
                                    unsafe {
                                        self.d2d_context.FillRectangle(&r, &fill_b);
                                    }
                                }
                            }
                        }
                    }
                }

                EMR_EXTTEXTOUTW => self.draw_ext_text(rec, true),
                EMR_EXTTEXTOUTA => self.draw_ext_text(rec, false),

                EMR_STRETCHDIBITS => {
                    if rec.len() >= 80 {
                        let dest = (
                            i32_le(rec, 24),
                            i32_le(rec, 28),
                            i32_le(rec, 72),
                            i32_le(rec, 76),
                        );
                        let off_bmi = u32_le(rec, 48) as usize;
                        let cb_bmi = u32_le(rec, 52) as usize;
                        let off_bits = u32_le(rec, 56) as usize;
                        let cb_bits = u32_le(rec, 60) as usize;
                        let rop = u32_le(rec, 68);
                        self.draw_dib(rec, dest, off_bmi, cb_bmi, off_bits, cb_bits, rop);
                    }
                }
                EMR_BITBLT => {
                    if rec.len() >= 100 {
                        let dest = (
                            i32_le(rec, 24),
                            i32_le(rec, 28),
                            i32_le(rec, 32),
                            i32_le(rec, 36),
                        );
                        let rop = u32_le(rec, 40);
                        let off_bmi = u32_le(rec, 84) as usize;
                        let cb_bmi = u32_le(rec, 88) as usize;
                        let off_bits = u32_le(rec, 92) as usize;
                        let cb_bits = u32_le(rec, 96) as usize;
                        self.draw_dib(rec, dest, off_bmi, cb_bmi, off_bits, cb_bits, rop);
                    }
                }
                EMR_STRETCHBLT => {
                    if rec.len() >= 108 {
                        let dest = (
                            i32_le(rec, 24),
                            i32_le(rec, 28),
                            i32_le(rec, 32),
                            i32_le(rec, 36),
                        );
                        let rop = u32_le(rec, 40);
                        let off_bmi = u32_le(rec, 84) as usize;
                        let cb_bmi = u32_le(rec, 88) as usize;
                        let off_bits = u32_le(rec, 92) as usize;
                        let cb_bits = u32_le(rec, 96) as usize;
                        self.draw_dib(rec, dest, off_bmi, cb_bmi, off_bits, cb_bits, rop);
                    }
                }

                _ => {
                    // Unhandled optional metadata/comment records are safely skipped.
                }
            }
        }

        // Balance any clips still open at EOF
        let total_remaining_clips: u32 = self.state.active_clips
            + self.saved_stack.iter().map(|s| s.active_clips).sum::<u32>();
        self.pop_clips(total_remaining_clips);
        self.state.active_clips = 0;

        let _ = REMF_ERR_RENDER_PAGE;
        Ok(())
    }
}
