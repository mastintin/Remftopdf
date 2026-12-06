use crate::error::{RemfError, REMF_ERR_INVALID_EMF};

/// Standard EMF header record type (`EMR_HEADER`).
const EMR_HEADER: u32 = 1;
/// Little-endian ASCII `" EMF"` (`0x464D4520`).
const ENHMETA_SIGNATURE: u32 = 0x464D_4520;
/// Aldus Placeable WMF signature (`0x9AC6CDD7`).
const ALDUS_WMF_SIGNATURE: u32 = 0x9AC6_CDD7;
/// Minimum size in bytes of a Windows `ENHMETAHEADER` structure.
const MIN_ENHMETAHEADER_SIZE: usize = 88;

/// Direct2D DIPs per inch (1/96th inch).
pub const DIPS_PER_INCH: f32 = 96.0;
/// HIMETRIC units (0.01 mm) per inch.
const HIMETRIC_PER_INCH: f32 = 2540.0;
/// Millimeters per inch.
const MM_PER_INCH: f32 = 25.4;

/// Default fallback A4 size in Direct2D DIPs (210mm x 297mm).
pub const A4_WIDTH_DIPS: f32 = 210.0 / MM_PER_INCH * DIPS_PER_INCH;
pub const A4_HEIGHT_DIPS: f32 = 297.0 / MM_PER_INCH * DIPS_PER_INCH;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmfHeaderInfo {
    /// Device-unit bounding rectangle (left, top, right, bottom).
    pub rcl_bounds: (i32, i32, i32, i32),
    /// Inclusive-inclusive frame rectangle in 0.01 mm (HIMETRIC) units.
    pub rcl_frame: (i32, i32, i32, i32),
    /// Reference device pixel dimensions (cx, cy).
    pub szl_device: (i32, i32),
    /// Reference device millimeter dimensions (cx, cy).
    pub szl_millimeters: (i32, i32),
}

impl EmfHeaderInfo {
    /// Computes the metafile frame width & height in Direct2D DIPs (1/96 inch).
    pub fn frame_size_dips(&self) -> Option<(f32, f32)> {
        let w_hm = (self.rcl_frame.2 as i64) - (self.rcl_frame.0 as i64);
        let h_hm = (self.rcl_frame.3 as i64) - (self.rcl_frame.1 as i64);
        if w_hm > 0 && h_hm > 0 {
            let w_dips = (w_hm as f32) * (DIPS_PER_INCH / HIMETRIC_PER_INCH);
            let h_dips = (h_hm as f32) * (DIPS_PER_INCH / HIMETRIC_PER_INCH);
            Some((w_dips, h_dips))
        } else {
            None
        }
    }

    /// Computes the right/bottom extent of `rclFrame` from origin (0,0) in DIPs.
    pub fn frame_extent_dips(&self) -> Option<(f32, f32)> {
        let r_hm = self.rcl_frame.2 as i64;
        let b_hm = self.rcl_frame.3 as i64;
        if r_hm > 0 && b_hm > 0 {
            let w_dips = (r_hm as f32) * (DIPS_PER_INCH / HIMETRIC_PER_INCH);
            let h_dips = (b_hm as f32) * (DIPS_PER_INCH / HIMETRIC_PER_INCH);
            Some((w_dips, h_dips))
        } else {
            None
        }
    }

    /// Computes the reference device sheet size in DIPs if present and plausible.
    pub fn device_page_size_dips(&self) -> Option<(f32, f32)> {
        let (w_mm, h_mm) = self.szl_millimeters;
        if w_mm > 0 && h_mm > 0 {
            Some((
                (w_mm as f32) * (DIPS_PER_INCH / MM_PER_INCH),
                (h_mm as f32) * (DIPS_PER_INCH / MM_PER_INCH),
            ))
        } else {
            None
        }
    }
}

fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn read_i32_le(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// Parses and validates a Windows Enhanced Metafile (`ENHMETAHEADER`) from raw bytes.
pub fn parse_emf_header(bytes: &[u8]) -> Result<EmfHeaderInfo, RemfError> {
    if bytes.len() < 4 {
        return Err(RemfError::new(
            REMF_ERR_INVALID_EMF,
            "EMF file is empty or truncated (< 4 bytes)",
        ));
    }

    let first_u32 = read_u32_le(bytes, 0);
    if first_u32 == ALDUS_WMF_SIGNATURE {
        return Err(RemfError::new(
            REMF_ERR_INVALID_EMF,
            "Input file is a legacy 16-bit WMF (Aldus Placeable Metafile); expected 32-bit EMF",
        ));
    }

    if bytes.len() < MIN_ENHMETAHEADER_SIZE {
        return Err(RemfError::new(
            REMF_ERR_INVALID_EMF,
            format!(
                "EMF file is too small ({} bytes, minimum ENHMETAHEADER is {} bytes)",
                bytes.len(),
                MIN_ENHMETAHEADER_SIZE
            ),
        ));
    }

    let i_type = first_u32;
    if i_type != EMR_HEADER {
        return Err(RemfError::new(
            REMF_ERR_INVALID_EMF,
            format!("Invalid EMF record type: expected 1 (EMR_HEADER), found {i_type}"),
        ));
    }

    let d_signature = read_u32_le(bytes, 40);
    if d_signature != ENHMETA_SIGNATURE {
        return Err(RemfError::new(
            REMF_ERR_INVALID_EMF,
            format!(
                "Invalid EMF signature: expected 0x{ENHMETA_SIGNATURE:08X} (' EMF'), found 0x{d_signature:08X}"
            ),
        ));
    }

    let rcl_bounds = (
        read_i32_le(bytes, 8),
        read_i32_le(bytes, 12),
        read_i32_le(bytes, 16),
        read_i32_le(bytes, 20),
    );
    let rcl_frame = (
        read_i32_le(bytes, 24),
        read_i32_le(bytes, 28),
        read_i32_le(bytes, 32),
        read_i32_le(bytes, 36),
    );
    let szl_device = (read_i32_le(bytes, 72), read_i32_le(bytes, 76));
    let szl_millimeters = (read_i32_le(bytes, 80), read_i32_le(bytes, 84));

    Ok(EmfHeaderInfo {
        rcl_bounds,
        rcl_frame,
        szl_device,
        szl_millimeters,
    })
}

/// Computes the target Direct2D page size `(width, height)` in DIPs and the
/// `(offset_x, offset_y)` translation needed to render the metafile cleanly
/// without clipping while preserving its physical page dimensions.
pub fn resolve_page_layout(
    header: &EmfHeaderInfo,
    d2d_bounds: Option<(f32, f32, f32, f32)>,
) -> ((f32, f32), (f32, f32)) {
    let mut offset_x = 0.0_f32;
    let mut offset_y = 0.0_f32;

    if let Some((left, top, _right, _bottom)) = d2d_bounds {
        if left < 0.0 {
            offset_x = -left;
        }
        if top < 0.0 {
            offset_y = -top;
        }
    }

    // Primary source: EMF rclFrame (exact 0.01mm physical page/frame recorded by FiveWin/GDI).
    let (mut width, mut height) = if let Some((fw, fh)) = header.frame_extent_dips() {
        // When rclFrame starts at (0,0) (the standard FiveWin TPrinter layout),
        // frame_extent_dips equals the full sheet/frame extent including left/top margins.
        let (span_w, span_h) = header.frame_size_dips().unwrap_or((fw, fh));
        (fw.max(span_w), fh.max(span_h))
    } else if let Some((fw, fh)) = header.frame_size_dips() {
        (fw, fh)
    } else if let Some((left, top, right, bottom)) = d2d_bounds {
        let w = (right - left).max(right);
        let h = (bottom - top).max(bottom);
        if w > 0.0 && h > 0.0 {
            (w, h)
        } else {
            header
                .device_page_size_dips()
                .unwrap_or((A4_WIDTH_DIPS, A4_HEIGHT_DIPS))
        }
    } else {
        header
            .device_page_size_dips()
            .unwrap_or((A4_WIDTH_DIPS, A4_HEIGHT_DIPS))
    };

    // Ensure shifted Direct2D bounds fit inside the page without clipping.
    if let Some((_left, _top, right, bottom)) = d2d_bounds {
        let needed_w = right + offset_x;
        let needed_h = bottom + offset_y;
        if needed_w.is_finite() && needed_w > width {
            width = needed_w;
        }
        if needed_h.is_finite() && needed_h > height {
            height = needed_h;
        }
    }

    if !width.is_finite() || width <= 1.0 {
        width = A4_WIDTH_DIPS;
    }
    if !height.is_finite() || height <= 1.0 {
        height = A4_HEIGHT_DIPS;
    }

    ((width, height), (offset_x, offset_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_synthetic_emf_header(
        frame: (i32, i32, i32, i32),
        dev_mm: (i32, i32),
    ) -> Vec<u8> {
        let mut buf = vec![0u8; 88];
        buf[0..4].copy_from_slice(&EMR_HEADER.to_le_bytes());
        buf[4..8].copy_from_slice(&88u32.to_le_bytes());
        buf[24..28].copy_from_slice(&frame.0.to_le_bytes());
        buf[28..32].copy_from_slice(&frame.1.to_le_bytes());
        buf[32..36].copy_from_slice(&frame.2.to_le_bytes());
        buf[36..40].copy_from_slice(&frame.3.to_le_bytes());
        buf[40..44].copy_from_slice(&ENHMETA_SIGNATURE.to_le_bytes());
        buf[80..84].copy_from_slice(&dev_mm.0.to_le_bytes());
        buf[84..88].copy_from_slice(&dev_mm.1.to_le_bytes());
        buf
    }

    #[test]
    fn parses_a4_portrait_header() {
        let raw = make_synthetic_emf_header((0, 0, 21000, 29700), (210, 297));
        let info = parse_emf_header(&raw).expect("valid A4 EMF header");
        let (w, h) = info.frame_size_dips().unwrap();
        assert!((w - A4_WIDTH_DIPS).abs() < 0.01);
        assert!((h - A4_HEIGHT_DIPS).abs() < 0.01);
    }

    #[test]
    fn parses_a4_landscape_header() {
        let raw = make_synthetic_emf_header((0, 0, 29700, 21000), (297, 210));
        let info = parse_emf_header(&raw).expect("valid Landscape EMF header");
        let ((w, h), (ox, oy)) = resolve_page_layout(&info, Some((10.0, 10.0, 1100.0, 780.0)));
        assert!(w > h);
        assert!((w - A4_HEIGHT_DIPS).abs() < 0.01);
        assert!((h - A4_WIDTH_DIPS).abs() < 0.01);
        assert_eq!((ox, oy), (0.0, 0.0));
    }

    #[test]
    fn rejects_wmf_signature() {
        let mut raw = vec![0u8; 88];
        raw[0..4].copy_from_slice(&ALDUS_WMF_SIGNATURE.to_le_bytes());
        let err = parse_emf_header(&raw).unwrap_err();
        assert_eq!(err.code, REMF_ERR_INVALID_EMF);
        assert!(err.message.contains("WMF"));
    }

    #[test]
    fn rejects_corrupt_signature() {
        let mut raw = vec![0u8; 88];
        raw[0..4].copy_from_slice(&EMR_HEADER.to_le_bytes());
        let err = parse_emf_header(&raw).unwrap_err();
        assert_eq!(err.code, REMF_ERR_INVALID_EMF);
    }
}
