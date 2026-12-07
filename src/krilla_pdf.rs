use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use krilla::action::{Action, LinkAction};
use krilla::annotation::{LinkAnnotation, Target};
use krilla::color::rgb;
use krilla::configure::{Archival, ConfigurationBuilder};
use krilla::destination::XyzDestination;
use krilla::embed::{AssociationKind, EmbeddedFile, MimeType};
use krilla::geom::{PathBuilder, Point, Rect, Size, Transform};
use krilla::image::Image;
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::text::{Font, TextDirection};
use krilla::{Data, Document, SerializeSettings};

use crate::error::{RemfError, REMF_ERR_FILE_NOT_FOUND, REMF_ERR_INTERNAL, REMF_ERR_INVALID_ARG};

const A4_WIDTH_PT: f32 = 595.2756;
const A4_HEIGHT_PT: f32 = 841.8898;

#[derive(Clone)]
struct FontEntry {
    font: Font,
    raw: Arc<Vec<u8>>,
}

enum DrawOp {
    Text {
        x_pt: f32,
        y_pt: f32,
        text: String,
        font_id: usize,
        font_size: f32,
        align: i32,
        r: u8,
        g: u8,
        b: u8,
        alpha: u8,
        angle_deg: f32,
    },
    Image {
        x_pt: f32,
        y_pt: f32,
        w_pt: f32,
        h_pt: f32,
        path: PathBuf,
    },
    Line {
        x1_pt: f32,
        y1_pt: f32,
        x2_pt: f32,
        y2_pt: f32,
        line_width: f32,
        r: u8,
        g: u8,
        b: u8,
    },
    Rect {
        x_pt: f32,
        y_pt: f32,
        w_pt: f32,
        h_pt: f32,
        line_width: f32,
        stroke_r: u8,
        stroke_g: u8,
        stroke_b: u8,
        fill_rgb: Option<(u8, u8, u8)>,
        radius_pt: f32,
        alpha: u8,
    },
    Circle {
        cx_pt: f32,
        cy_pt: f32,
        r_pt: f32,
        line_width: f32,
        stroke_r: u8,
        stroke_g: u8,
        stroke_b: u8,
        fill_rgb: Option<(u8, u8, u8)>,
        alpha: u8,
    },
}

enum KrillaLinkKind {
    Page(usize),
    Url(String),
}

struct KrillaLink {
    x_pt: f32,
    y_pt: f32,
    w_pt: f32,
    h_pt: f32,
    kind: KrillaLinkKind,
}

struct KrillaAttachment {
    path: PathBuf,
    mime_type: String,
    description: String,
}

struct KrillaPage {
    width_pt: f32,
    height_pt: f32,
    ops: Vec<DrawOp>,
    links: Vec<KrillaLink>,
}

pub struct KrillaPdfSession {
    output_path: PathBuf,
    default_w_pt: f32,
    default_h_pt: f32,
    fonts: Vec<FontEntry>,
    font_cache: HashMap<String, usize>,
    pages: Vec<KrillaPage>,
    current_page: usize,
    title: String,
    author: String,
    subject: String,
    creator: String,
    pdfa_level: i32,
    attachments: Vec<KrillaAttachment>,
}

impl KrillaPdfSession {
    pub fn new(output_path: PathBuf, width_pt: f32, height_pt: f32) -> Self {
        let w = if width_pt > 0.0 { width_pt } else { A4_WIDTH_PT };
        let h = if height_pt > 0.0 { height_pt } else { A4_HEIGHT_PT };
        Self {
            output_path,
            default_w_pt: w,
            default_h_pt: h,
            fonts: Vec::new(),
            font_cache: HashMap::new(),
            pages: Vec::new(),
            current_page: 0,
            title: String::new(),
            author: String::new(),
            subject: String::new(),
            creator: String::from("FiveMsh / krilla"),
            pdfa_level: 0,
            attachments: Vec::new(),
        }
    }

    pub fn set_default_size(&mut self, width_pt: f32, height_pt: f32) {
        if width_pt > 0.0 {
            self.default_w_pt = width_pt;
        }
        if height_pt > 0.0 {
            self.default_h_pt = height_pt;
        }
        if let Some(p) = self.pages.get_mut(self.current_page) {
            if p.ops.is_empty() && p.links.is_empty() {
                p.width_pt = self.default_w_pt;
                p.height_pt = self.default_h_pt;
            }
        }
    }

    pub fn set_metadata(&mut self, title: String, author: String, subject: String, creator: String) {
        if !title.is_empty() {
            self.title = title;
        }
        if !author.is_empty() {
            self.author = author;
        }
        if !subject.is_empty() {
            self.subject = subject;
        }
        if !creator.is_empty() {
            self.creator = creator;
        }
    }

    pub fn set_pdfa(&mut self, level: i32) {
        self.pdfa_level = level;
    }

    pub fn attach_file(&mut self, path: PathBuf, mime_type: String, description: String) {
        self.attachments.push(KrillaAttachment {
            path,
            mime_type,
            description,
        });
    }

    pub fn add_page(&mut self, width_pt: f32, height_pt: f32) {
        let w = if width_pt > 0.0 { width_pt } else { self.default_w_pt };
        let h = if height_pt > 0.0 { height_pt } else { self.default_h_pt };
        self.pages.push(KrillaPage {
            width_pt: w,
            height_pt: h,
            ops: Vec::new(),
            links: Vec::new(),
        });
        self.current_page = self.pages.len() - 1;
    }

    pub fn go_to_page(&mut self, page_1based: usize) {
        if self.pages.is_empty() {
            return;
        }
        if page_1based == 0 || page_1based > self.pages.len() {
            self.current_page = self.pages.len() - 1;
        } else {
            self.current_page = page_1based - 1;
        }
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn current_page_1based(&self) -> usize {
        if self.pages.is_empty() {
            0
        } else {
            self.current_page + 1
        }
    }

    pub fn add_page_link(
        &mut self,
        x_pt: f32,
        y_pt: f32,
        w_pt: f32,
        h_pt: f32,
        target_page_1based: usize,
    ) {
        let page = self.ensure_page();
        page.links.push(KrillaLink {
            x_pt,
            y_pt,
            w_pt,
            h_pt,
            kind: KrillaLinkKind::Page(target_page_1based),
        });
    }

    pub fn add_url_link(&mut self, x_pt: f32, y_pt: f32, w_pt: f32, h_pt: f32, url: String) {
        let page = self.ensure_page();
        page.links.push(KrillaLink {
            x_pt,
            y_pt,
            w_pt,
            h_pt,
            kind: KrillaLinkKind::Url(url),
        });
    }

    fn ensure_page(&mut self) -> &mut KrillaPage {
        if self.pages.is_empty() {
            self.add_page(self.default_w_pt, self.default_h_pt);
        }
        &mut self.pages[self.current_page]
    }

    pub fn define_font(&mut self, font_name: &str) -> Result<usize, RemfError> {
        let key = font_name.trim().to_ascii_lowercase();
        if let Some(&id) = self.font_cache.get(&key) {
            return Ok(id);
        }

        let candidates = resolve_font_paths(font_name);
        let mut loaded_bytes: Option<Vec<u8>> = None;
        for path in candidates {
            if let Ok(bytes) = fs::read(&path) {
                loaded_bytes = Some(bytes);
                break;
            }
        }

        let bytes = loaded_bytes.ok_or_else(|| {
            RemfError::new(
                REMF_ERR_FILE_NOT_FOUND,
                format!("Could not find font file for '{}'", font_name),
            )
        })?;

        let raw = Arc::new(bytes);
        let data: Data = Arc::clone(&raw).into();
        let font = Font::new(data, 0).ok_or_else(|| {
            RemfError::new(
                REMF_ERR_INVALID_ARG,
                format!("Invalid TrueType/OpenType font '{}'", font_name),
            )
        })?;

        let id = self.fonts.len();
        self.fonts.push(FontEntry { font, raw });
        self.font_cache.insert(key, id);
        Ok(id)
    }

    pub fn measure_text(&self, font_id: usize, font_size: f32, text: &str) -> f32 {
        if let Some(entry) = self.fonts.get(font_id) {
            measure_text_width(&entry.raw, text, font_size)
        } else {
            text.chars().count() as f32 * font_size * 0.5
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &mut self,
        x_pt: f32,
        y_pt: f32,
        text: String,
        font_id: usize,
        font_size: f32,
        align: i32,
        r: u8,
        g: u8,
        b: u8,
        alpha: u8,
        angle_deg: f32,
    ) -> Result<(), RemfError> {
        if font_id >= self.fonts.len() {
            return Err(RemfError::new(
                REMF_ERR_INVALID_ARG,
                format!("Invalid font_id {}", font_id),
            ));
        }
        let page = self.ensure_page();
        page.ops.push(DrawOp::Text {
            x_pt,
            y_pt,
            text,
            font_id,
            font_size,
            align,
            r,
            g,
            b,
            alpha,
            angle_deg,
        });
        Ok(())
    }

    pub fn draw_image(&mut self, x_pt: f32, y_pt: f32, w_pt: f32, h_pt: f32, path: PathBuf) {
        let page = self.ensure_page();
        page.ops.push(DrawOp::Image {
            x_pt,
            y_pt,
            w_pt,
            h_pt,
            path,
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_line(
        &mut self,
        x1_pt: f32,
        y1_pt: f32,
        x2_pt: f32,
        y2_pt: f32,
        line_width: f32,
        r: u8,
        g: u8,
        b: u8,
    ) {
        let page = self.ensure_page();
        page.ops.push(DrawOp::Line {
            x1_pt,
            y1_pt,
            x2_pt,
            y2_pt,
            line_width,
            r,
            g,
            b,
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_rect(
        &mut self,
        x_pt: f32,
        y_pt: f32,
        w_pt: f32,
        h_pt: f32,
        line_width: f32,
        stroke_r: u8,
        stroke_g: u8,
        stroke_b: u8,
        fill_rgb: Option<(u8, u8, u8)>,
        radius_pt: f32,
        alpha: u8,
    ) {
        let page = self.ensure_page();
        page.ops.push(DrawOp::Rect {
            x_pt,
            y_pt,
            w_pt,
            h_pt,
            line_width,
            stroke_r,
            stroke_g,
            stroke_b,
            fill_rgb,
            radius_pt,
            alpha,
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_circle(
        &mut self,
        cx_pt: f32,
        cy_pt: f32,
        r_pt: f32,
        line_width: f32,
        stroke_r: u8,
        stroke_g: u8,
        stroke_b: u8,
        fill_rgb: Option<(u8, u8, u8)>,
        alpha: u8,
    ) {
        let page = self.ensure_page();
        page.ops.push(DrawOp::Circle {
            cx_pt,
            cy_pt,
            r_pt,
            line_width,
            stroke_r,
            stroke_g,
            stroke_b,
            fill_rgb,
            alpha,
        });
    }

    pub fn finish(self) -> Result<(), RemfError> {
        let archival = match self.pdfa_level {
            2 => Some(Archival::A2_B),
            3 => Some(Archival::A3_B),
            _ => None,
        };
        let mut doc = if let Some(a) = archival {
            let cfg = ConfigurationBuilder::new()
                .with_archival_validator(a)
                .finish()
                .unwrap_or_default();
            Document::new_with(SerializeSettings {
                configuration: cfg,
                ..Default::default()
            })
        } else {
            Document::new()
        };

        let mut meta = Metadata::new();
        if !self.title.is_empty() {
            meta = meta.title(self.title.clone());
        }
        if !self.author.is_empty() {
            meta = meta.authors(vec![self.author.clone()]);
        }
        if !self.subject.is_empty() {
            meta = meta.description(self.subject.clone());
        }
        if !self.creator.is_empty() {
            meta = meta.creator(self.creator.clone());
        }
        doc.set_metadata(meta);

        for att in &self.attachments {
            let bytes = fs::read(&att.path).map_err(|e| {
                RemfError::new(
                    REMF_ERR_FILE_NOT_FOUND,
                    format!("Failed to read attachment '{}': {}", att.path.display(), e),
                )
            })?;
            let fname = att
                .path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("attachment.bin")
                .to_string();
            let mime = if att.mime_type.is_empty() {
                None
            } else {
                MimeType::new(&att.mime_type)
            };
            let embedded = EmbeddedFile {
                path: fname,
                mime_type: mime,
                description: if att.description.is_empty() {
                    None
                } else {
                    Some(att.description.clone())
                },
                association_kind: AssociationKind::Supplement,
                data: Arc::new(bytes).into(),
                modification_date: None,
                compress: None,
                location: None,
            };
            doc.embed_file(embedded);
        }

        let mut image_cache: HashMap<PathBuf, Image> = HashMap::new();
        let total_pages = self.pages.len();

        for page_data in &self.pages {
            let settings = PageSettings::from_wh(page_data.width_pt, page_data.height_pt)
                .ok_or_else(|| {
                    RemfError::new(REMF_ERR_INVALID_ARG, "Invalid PDF page dimensions")
                })?;
            let mut page = doc.start_page_with(settings);
            let mut surface = page.surface();

            for op in &page_data.ops {
                match op {
                    DrawOp::Text {
                        x_pt,
                        y_pt,
                        text,
                        font_id,
                        font_size,
                        align,
                        r,
                        g,
                        b,
                        alpha,
                        angle_deg,
                    } => {
                        if text.is_empty() {
                            continue;
                        }
                        let entry = &self.fonts[*font_id];
                        let x_adj = match *align {
                            1 => *x_pt - measure_text_width(&entry.raw, text, *font_size),
                            2 => *x_pt - measure_text_width(&entry.raw, text, *font_size) * 0.5,
                            _ => *x_pt,
                        };
                        let opacity = NormalizedF32::new((*alpha as f32) / 255.0)
                            .unwrap_or(NormalizedF32::ONE);
                        surface.set_stroke(None);
                        surface.set_fill(Some(Fill {
                            paint: rgb::Color::new(*r, *g, *b).into(),
                            opacity,
                            ..Default::default()
                        }));
                        let rotated = angle_deg.abs() > 0.001;
                        if rotated {
                            surface.push_transform(&Transform::from_rotate_at(
                                -(*angle_deg),
                                x_adj,
                                *y_pt,
                            ));
                        }
                        surface.draw_text(
                            Point::from_xy(x_adj, *y_pt),
                            entry.font.clone(),
                            *font_size,
                            text,
                            false,
                            TextDirection::Auto,
                        );
                        if rotated {
                            surface.pop();
                        }
                    }
                    DrawOp::Image {
                        x_pt,
                        y_pt,
                        w_pt,
                        h_pt,
                        path,
                    } => {
                        let img = if let Some(cached) = image_cache.get(path) {
                            cached.clone()
                        } else {
                            let loaded = load_krilla_image(path)?;
                            image_cache.insert(path.clone(), loaded.clone());
                            loaded
                        };
                        let img_size = img.size();
                        let target_w = if *w_pt > 0.0 { *w_pt } else { img_size.0 as f32 };
                        let target_h = if *h_pt > 0.0 { *h_pt } else { img_size.1 as f32 };
                        if let Some(size) = Size::from_wh(target_w, target_h) {
                            surface.push_transform(&Transform::from_translate(*x_pt, *y_pt));
                            surface.draw_image(img, size);
                            surface.pop();
                        }
                    }
                    DrawOp::Line {
                        x1_pt,
                        y1_pt,
                        x2_pt,
                        y2_pt,
                        line_width,
                        r,
                        g,
                        b,
                    } => {
                        let mut pb = PathBuilder::new();
                        pb.move_to(*x1_pt, *y1_pt);
                        pb.line_to(*x2_pt, *y2_pt);
                        if let Some(path) = pb.finish() {
                            surface.set_fill(None);
                            surface.set_stroke(Some(Stroke {
                                paint: rgb::Color::new(*r, *g, *b).into(),
                                width: (*line_width).max(0.1),
                                ..Default::default()
                            }));
                            surface.draw_path(&path);
                        }
                    }
                    DrawOp::Rect {
                        x_pt,
                        y_pt,
                        w_pt,
                        h_pt,
                        line_width,
                        stroke_r,
                        stroke_g,
                        stroke_b,
                        fill_rgb,
                        radius_pt,
                        alpha,
                    } => {
                        let path_opt = if *radius_pt > 0.0 {
                            build_rounded_rect_path(*x_pt, *y_pt, *w_pt, *h_pt, *radius_pt)
                        } else if let Some(rect) = Rect::from_xywh(*x_pt, *y_pt, *w_pt, *h_pt) {
                            let mut pb = PathBuilder::new();
                            pb.push_rect(rect);
                            pb.finish()
                        } else {
                            None
                        };
                        if let Some(path) = path_opt {
                            let opacity = NormalizedF32::new((*alpha as f32) / 255.0)
                                .unwrap_or(NormalizedF32::ONE);
                            surface.set_fill(fill_rgb.map(|(fr, fg, fb)| Fill {
                                paint: rgb::Color::new(fr, fg, fb).into(),
                                opacity,
                                ..Default::default()
                            }));
                            surface.set_stroke(if *line_width > 0.0 {
                                Some(Stroke {
                                    paint: rgb::Color::new(*stroke_r, *stroke_g, *stroke_b).into(),
                                    width: *line_width,
                                    opacity,
                                    ..Default::default()
                                })
                            } else {
                                None
                            });
                            surface.draw_path(&path);
                        }
                    }
                    DrawOp::Circle {
                        cx_pt,
                        cy_pt,
                        r_pt,
                        line_width,
                        stroke_r,
                        stroke_g,
                        stroke_b,
                        fill_rgb,
                        alpha,
                    } => {
                        if let Some(path) = build_circle_path(*cx_pt, *cy_pt, *r_pt) {
                            let opacity = NormalizedF32::new((*alpha as f32) / 255.0)
                                .unwrap_or(NormalizedF32::ONE);
                            surface.set_fill(fill_rgb.map(|(fr, fg, fb)| Fill {
                                paint: rgb::Color::new(fr, fg, fb).into(),
                                opacity,
                                ..Default::default()
                            }));
                            surface.set_stroke(if *line_width > 0.0 {
                                Some(Stroke {
                                    paint: rgb::Color::new(*stroke_r, *stroke_g, *stroke_b).into(),
                                    width: *line_width,
                                    opacity,
                                    ..Default::default()
                                })
                            } else {
                                None
                            });
                            surface.draw_path(&path);
                        }
                    }
                }
            }

            surface.finish();

            for link in &page_data.links {
                if let Some(rect) =
                    Rect::from_xywh(link.x_pt, link.y_pt, link.w_pt.max(1.0), link.h_pt.max(1.0))
                {
                    match &link.kind {
                        KrillaLinkKind::Page(target_page_1based) => {
                            if *target_page_1based >= 1 && *target_page_1based <= total_pages {
                                let dest = XyzDestination::new(
                                    *target_page_1based - 1,
                                    Point::from_xy(0.0, 0.0),
                                );
                                page.add_annotation(
                                    LinkAnnotation::new(rect, Target::Destination(dest.into()))
                                        .into(),
                                );
                            }
                        }
                        KrillaLinkKind::Url(url) => {
                            let act = Action::Link(LinkAction::new(url.clone()));
                            page.add_annotation(
                                LinkAnnotation::new(rect, Target::Action(act)).into(),
                            );
                        }
                    }
                }
            }

            page.finish();
        }

        let pdf_bytes = doc.finish().map_err(|e| {
            RemfError::new(
                REMF_ERR_INTERNAL,
                format!("krilla failed to finalize PDF: {:?}", e),
            )
        })?;

        if let Some(parent) = self.output_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        fs::write(&self.output_path, &pdf_bytes).map_err(|e| {
            RemfError::new(
                REMF_ERR_INTERNAL,
                format!("Failed to write PDF '{}': {}", self.output_path.display(), e),
            )
        })?;

        Ok(())
    }
}

fn build_rounded_rect_path(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
) -> Option<krilla::geom::Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let k = 0.552_284_8 * rad;
    let mut pb = PathBuilder::new();
    pb.move_to(x + rad, y);
    pb.line_to(x + w - rad, y);
    pb.cubic_to(x + w - rad + k, y, x + w, y + rad - k, x + w, y + rad);
    pb.line_to(x + w, y + h - rad);
    pb.cubic_to(x + w, y + h - rad + k, x + w - rad + k, y + h, x + w - rad, y + h);
    pb.line_to(x + rad, y + h);
    pb.cubic_to(x + rad - k, y + h, x, y + h - rad + k, x, y + h - rad);
    pb.line_to(x, y + rad);
    pb.cubic_to(x, y + rad - k, x + rad - k, y, x + rad, y);
    pb.close();
    pb.finish()
}

fn build_circle_path(cx: f32, cy: f32, r: f32) -> Option<krilla::geom::Path> {
    if r <= 0.0 {
        return None;
    }
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(cx + r, cy);
    pb.cubic_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r);
    pb.cubic_to(cx - k, cy + r, cx - r, cy + k, cx - r, cy);
    pb.cubic_to(cx - r, cy - k, cx - k, cy - r, cx, cy - r);
    pb.cubic_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy);
    pb.close();
    pb.finish()
}

fn resolve_font_paths(name: &str) -> Vec<PathBuf> {
    let trimmed = name.trim();
    let p = PathBuf::from(trimmed);
    if p.exists() {
        return vec![p];
    }

    let win_fonts = std::env::var("WINDIR")
        .map(|w| PathBuf::from(w).join("Fonts"))
        .unwrap_or_else(|_| PathBuf::from(r"C:\Windows\Fonts"));

    let lower = trimmed.to_ascii_lowercase();
    let files: &[&str] = match lower.as_str() {
        "helvetica-bold" | "arial-bold" | "arial bold" => &["arialbd.ttf", "arial.ttf"],
        "helvetica-oblique" | "arial-italic" | "arial italic" => &["ariali.ttf", "arial.ttf"],
        "helvetica-boldoblique" | "arial-bolditalic" => &["arialbi.ttf", "arial.ttf"],
        "courier" | "courier new" => &["cour.ttf", "lucon.ttf"],
        "courier-bold" | "courier new bold" => &["courbd.ttf", "cour.ttf"],
        "times" | "times-roman" | "times new roman" => &["times.ttf", "arial.ttf"],
        "times-bold" | "times new roman bold" => &["timesbd.ttf", "times.ttf"],
        _ => &["arial.ttf", "segoeui.ttf", "tahoma.ttf"],
    };

    let mut out: Vec<PathBuf> = files.iter().map(|f| win_fonts.join(f)).collect();
    if lower.ends_with(".ttf") || lower.ends_with(".otf") {
        out.insert(0, win_fonts.join(trimmed));
    }
    out
}

fn measure_text_width(font_bytes: &[u8], text: &str, font_size: f32) -> f32 {
    if let Ok(face) = ttf_parser::Face::parse(font_bytes, 0) {
        let upem = face.units_per_em() as f32;
        if upem > 0.0 {
            let mut units: u32 = 0;
            for ch in text.chars() {
                if let Some(gid) = face.glyph_index(ch) {
                    units += face.glyph_hor_advance(gid).unwrap_or(0) as u32;
                }
            }
            return (units as f32) * font_size / upem;
        }
    }
    text.chars().count() as f32 * font_size * 0.5
}

fn load_krilla_image(path: &PathBuf) -> Result<Image, RemfError> {
    let bytes = fs::read(path).map_err(|e| {
        RemfError::new(
            REMF_ERR_FILE_NOT_FOUND,
            format!("Failed to read image '{}': {}", path.display(), e),
        )
    })?;

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let data: Data = Arc::new(bytes.clone()).into();
    if ext == "png" {
        if let Ok(img) = Image::from_png(data, true) {
            return Ok(img);
        }
    } else if ext == "jpg" || ext == "jpeg" {
        if let Ok(img) = Image::from_jpeg(data, true) {
            return Ok(img);
        }
    }

    let dyn_img = image::load_from_memory(&bytes).map_err(|e| {
        RemfError::new(
            REMF_ERR_INVALID_ARG,
            format!("Failed to decode image '{}': {}", path.display(), e),
        )
    })?;
    let rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok(Image::from_rgba8(rgba.into_raw(), w, h))
}
