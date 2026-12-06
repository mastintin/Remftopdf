#![cfg(windows)]

use std::ffi::{CStr, CString};
use std::path::{Path, PathBuf};

use windows::core::PCWSTR;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    CloseEnhMetaFile, CreateEnhMetaFileW, CreateFontW, CreatePen, CreateSolidBrush,
    DeleteEnhMetaFile, DeleteObject, Ellipse, LineTo, MoveToEx, Rectangle, SelectObject,
    SetBkMode, SetTextColor, TextOutW, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH,
    FF_SWISS, FW_BOLD, OUT_DEFAULT_PRECIS, PS_SOLID, TRANSPARENT,
};

use remftopdf::error::{REMF_ERR_FILE_NOT_FOUND, REMF_ERR_INVALID_EMF, REMF_OK};
use remftopdf::{
    remftopdf_convert_emf_list, remftopdf_find_pdf_printer, remftopdf_last_error,
    remftopdf_session_add_emf, remftopdf_session_create, remftopdf_session_finish,
    remftopdf_version,
};

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn last_error_string() -> String {
    let mut buf = vec![0i8; 1024];
    let len = unsafe { remftopdf_last_error(buf.as_mut_ptr(), buf.len() as u32) };
    if len <= 0 {
        return String::new();
    }
    unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() }
}

/// Generates a real vector Windows EMF file using GDI calls (mirroring what FiveWin TPrinter emits).
fn create_sample_vector_emf(path: &Path, landscape: bool, title: &str) {
    let path_w = to_wide_null(&path.to_string_lossy());
    // A4 in 0.01 mm (HIMETRIC): 21000 x 29700 (portrait) or 29700 x 21000 (landscape)
    let frame = if landscape {
        RECT {
            left: 0,
            top: 0,
            right: 29700,
            bottom: 21000,
        }
    } else {
        RECT {
            left: 0,
            top: 0,
            right: 21000,
            bottom: 29700,
        }
    };

    unsafe {
        let hdc = CreateEnhMetaFileW(None, PCWSTR(path_w.as_ptr()), Some(&frame), PCWSTR::null());
        assert!(!hdc.is_invalid(), "CreateEnhMetaFileW failed");

        let pen = CreatePen(PS_SOLID, 2, windows::Win32::Foundation::COLORREF(0x0080_3010));
        let brush = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x00F5_EFE6));
        let old_pen = SelectObject(hdc, pen);
        let old_brush = SelectObject(hdc, brush);

        let _ = Rectangle(hdc, 40, 40, 520, 160);
        let _ = Ellipse(hdc, 60, 200, 240, 320);
        let _ = MoveToEx(hdc, 40, 180, None);
        let _ = LineTo(hdc, 520, 180);

        let font_face = to_wide_null("Arial");
        let font = CreateFontW(
            -28,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            0,
            (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
            PCWSTR(font_face.as_ptr()),
        );
        let old_font = SelectObject(hdc, font);
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x0020_2020));

        let text_w: Vec<u16> = title.encode_utf16().collect();
        let _ = TextOutW(hdc, 65, 80, &text_w);

        let sub_w: Vec<u16> = "FiveWin -> ID2D1PrintControl Vector PDF".encode_utf16().collect();
        let _ = TextOutW(hdc, 65, 120, &sub_w);

        SelectObject(hdc, old_font);
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        let _ = DeleteObject(font);
        let _ = DeleteObject(pen);
        let _ = DeleteObject(brush);

        let hemf = CloseEnhMetaFile(hdc);
        assert!(!hemf.is_invalid(), "CloseEnhMetaFile failed");
        let _ = DeleteEnhMetaFile(hemf);
    }
}

fn find_pdf_printer_name() -> Option<String> {
    let mut buf = vec![0i8; 256];
    let rc = unsafe { remftopdf_find_pdf_printer(buf.as_mut_ptr(), buf.len() as u32) };
    if rc > 0 {
        let name = unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() };
        Some(name)
    } else {
        None
    }
}

#[test]
fn version_and_error_handling_work() {
    let ver = unsafe { CStr::from_ptr(remftopdf_version()).to_str().unwrap() };
    assert!(!ver.is_empty());

    let tmp_dir = std::env::temp_dir().join("remftopdf_test_errors");
    let _ = std::fs::create_dir_all(&tmp_dir);

    // Invalid EMF file check
    let bad_emf = tmp_dir.join("not_an_emf.emf");
    std::fs::write(&bad_emf, b"not a valid emf header at all").unwrap();
    let out_pdf = tmp_dir.join("bad_out.pdf");

    if find_pdf_printer_name().is_some() {
        let c_emf = CString::new(bad_emf.to_string_lossy().as_ref()).unwrap();
        let c_pdf = CString::new(out_pdf.to_string_lossy().as_ref()).unwrap();
        let rc = unsafe {
            remftopdf_convert_emf_list(c_emf.as_ptr(), c_pdf.as_ptr(), std::ptr::null(), 300)
        };
        assert_eq!(rc, REMF_ERR_INVALID_EMF, "err={}", last_error_string());

        let missing = tmp_dir.join("does_not_exist.emf");
        let c_missing = CString::new(missing.to_string_lossy().as_ref()).unwrap();
        let rc2 = unsafe {
            remftopdf_convert_emf_list(c_missing.as_ptr(), c_pdf.as_ptr(), std::ptr::null(), 300)
        };
        assert_eq!(rc2, REMF_ERR_FILE_NOT_FOUND, "err={}", last_error_string());
    }
}

#[test]
fn converts_multipage_emf_to_native_vector_pdf() {
    let Some(printer) = find_pdf_printer_name() else {
        eprintln!(
            "Skipping PDF conversion integration test: Microsoft Print to PDF is not available ({})",
            last_error_string()
        );
        return;
    };
    println!("Detected PDF printer: {printer}");

    let tmp_dir: PathBuf = std::env::temp_dir().join("remftopdf_integration_test");
    let _ = std::fs::create_dir_all(&tmp_dir);

    let emf1 = tmp_dir.join("page1_portrait.emf");
    let emf2 = tmp_dir.join("page2_landscape.emf");
    create_sample_vector_emf(&emf1, false, "Pagina 1 - Factura Vectorial");
    create_sample_vector_emf(&emf2, true, "Pagina 2 - Grafico Horizontal");

    // 1. Direct list API
    let pdf_list = tmp_dir.join("output_list.pdf");
    let _ = std::fs::remove_file(&pdf_list);

    let list_str = format!("{};{}", emf1.display(), emf2.display());
    let c_list = CString::new(list_str).unwrap();
    let c_pdf = CString::new(pdf_list.to_string_lossy().as_ref()).unwrap();

    let rc = unsafe {
        remftopdf_convert_emf_list(c_list.as_ptr(), c_pdf.as_ptr(), std::ptr::null(), 300)
    };
    assert_eq!(
        rc,
        REMF_OK,
        "remftopdf_convert_emf_list failed: {}",
        last_error_string()
    );

    let pdf_bytes = std::fs::read(&pdf_list).expect("output_list.pdf must exist");
    assert!(
        pdf_bytes.starts_with(b"%PDF-"),
        "Output must be a valid PDF starting with %PDF-, got {} bytes",
        pdf_bytes.len()
    );
    let pdf_ascii = String::from_utf8_lossy(&pdf_bytes);
    println!("Generated PDF size: {} bytes", pdf_bytes.len());
    assert!(
        pdf_ascii.contains("/Font"),
        "Generated PDF must contain embedded vector /Font objects (not a rasterized bitmap)"
    );
    assert!(
        !pdf_ascii.contains("/Subtype /Image") && !pdf_ascii.contains("/Subtype/Image"),
        "Pure vector EMF must NOT produce rasterized /Image XObjects in the PDF"
    );

    // 2. Incremental session API
    let pdf_sess = tmp_dir.join("output_session.pdf");
    let _ = std::fs::remove_file(&pdf_sess);
    let c_pdf_sess = CString::new(pdf_sess.to_string_lossy().as_ref()).unwrap();
    let c_emf1 = CString::new(emf1.to_string_lossy().as_ref()).unwrap();
    let c_emf2 = CString::new(emf2.to_string_lossy().as_ref()).unwrap();

    let handle = unsafe { remftopdf_session_create(c_pdf_sess.as_ptr(), std::ptr::null(), 300) };
    assert!(
        !handle.is_null(),
        "remftopdf_session_create failed: {}",
        last_error_string()
    );

    assert_eq!(
        unsafe { remftopdf_session_add_emf(handle, c_emf1.as_ptr()) },
        REMF_OK,
        "add_emf page 1 failed: {}",
        last_error_string()
    );
    assert_eq!(
        unsafe { remftopdf_session_add_emf(handle, c_emf2.as_ptr()) },
        REMF_OK,
        "add_emf page 2 failed: {}",
        last_error_string()
    );
    assert_eq!(
        unsafe { remftopdf_session_finish(handle) },
        REMF_OK,
        "session_finish failed: {}",
        last_error_string()
    );

    let sess_bytes = std::fs::read(&pdf_sess).expect("output_session.pdf must exist");
    assert!(
        sess_bytes.starts_with(b"%PDF-"),
        "Session output must be a valid PDF"
    );
}
