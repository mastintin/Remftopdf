pub mod emf;
#[cfg(windows)]
mod emf_renderer;
#[cfg(windows)]
pub mod engine;
pub mod error;
pub mod printer;
#[cfg(windows)]
mod status_event;

use std::ffi::{c_char, c_void, CStr};
use std::path::PathBuf;

use crate::error::{
    clear_last_error, get_last_error, record_error, RemfError, REMF_ERR_INVALID_ARG, REMF_OK,
};

#[cfg(windows)]
use crate::engine::{convert_emf_files, PdfSession};

const VERSION_CSTR: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

/// Decodes a null-terminated C string coming from FiveWin/C.
/// First tries UTF-8; if invalid UTF-8, falls back to the active Windows ANSI codepage (CP_ACP),
/// ensuring Spanish/European paths from classic FiveWin ANSI apps work without mojibake.
unsafe fn decode_c_str(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let bytes = CStr::from_ptr(ptr).to_bytes();
    if bytes.is_empty() {
        return Some(String::new());
    }
    if let Ok(utf8) = std::str::from_utf8(bytes) {
        return Some(utf8.to_string());
    }

    #[cfg(windows)]
    {
        use windows::Win32::Globalization::{MultiByteToWideChar, CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS};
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
                return Some(String::from_utf16_lossy(&wide[..written as usize]));
            }
        }
    }

    Some(String::from_utf8_lossy(bytes).into_owned())
}

unsafe fn decode_wide_str(ptr: *const u16) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(ptr, len);
    Some(String::from_utf16_lossy(slice))
}

unsafe fn write_utf8_buffer(text: &str, out_buf: *mut c_char, buf_len: u32) -> i32 {
    let bytes = text.as_bytes();
    if out_buf.is_null() || buf_len == 0 {
        return bytes.len() as i32;
    }
    let max_copy = (buf_len as usize).saturating_sub(1);
    let to_copy = bytes.len().min(max_copy);
    if to_copy > 0 {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_buf as *mut u8, to_copy);
    }
    *out_buf.add(to_copy) = 0;
    to_copy as i32
}

unsafe fn write_wide_buffer(text: &str, out_buf: *mut u16, buf_len: u32) -> i32 {
    let units: Vec<u16> = text.encode_utf16().collect();
    if out_buf.is_null() || buf_len == 0 {
        return units.len() as i32;
    }
    let max_copy = (buf_len as usize).saturating_sub(1);
    let to_copy = units.len().min(max_copy);
    if to_copy > 0 {
        std::ptr::copy_nonoverlapping(units.as_ptr(), out_buf, to_copy);
    }
    *out_buf.add(to_copy) = 0;
    to_copy as i32
}

/// Splits a delimited list of EMF file paths (`;`, `\n`, `\r`, or `|`).
pub fn split_emf_list(list: &str) -> Vec<PathBuf> {
    list.split(|c| c == ';' || c == '\n' || c == '\r' || c == '|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// Returns a null-terminated static ASCII version string (e.g. `"0.1.0"`).
#[no_mangle]
pub extern "system" fn remftopdf_version() -> *const c_char {
    VERSION_CSTR.as_ptr() as *const c_char
}

/// Copies the thread-local last error message (UTF-8) into `out_buf`.
/// Returns the number of bytes written (excluding NUL), or required length if `out_buf` is NULL.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_last_error(out_buf: *mut c_char, buf_len: u32) -> i32 {
    let msg = get_last_error();
    write_utf8_buffer(&msg, out_buf, buf_len)
}

/// Copies the thread-local last error message (UTF-16) into `out_buf`.
/// Returns the number of UTF-16 code units written (excluding NUL), or required length if `out_buf` is NULL.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_last_error_w(out_buf: *mut u16, buf_len: u32) -> i32 {
    let msg = get_last_error();
    write_wide_buffer(&msg, out_buf, buf_len)
}

/// Detects the installed Microsoft Print to PDF printer name (locale-independent)
/// and writes it as UTF-8 into `out_buf`. Returns `>= 0` (length) on success or negative error code.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_find_pdf_printer(
    out_buf: *mut c_char,
    buf_len: u32,
) -> i32 {
    clear_last_error();
    match printer::find_microsoft_pdf_printer() {
        Ok(name) => write_utf8_buffer(&name, out_buf, buf_len),
        Err(e) => record_error(e),
    }
}

/// Detects the installed Microsoft Print to PDF printer name (locale-independent)
/// and writes it as UTF-16 into `out_buf`. Returns `>= 0` (length) on success or negative error code.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_find_pdf_printer_w(
    out_buf: *mut u16,
    buf_len: u32,
) -> i32 {
    clear_last_error();
    match printer::find_microsoft_pdf_printer() {
        Ok(name) => write_wide_buffer(&name, out_buf, buf_len),
        Err(e) => record_error(e),
    }
}

/// Converts a delimited list of EMF file paths (`;`, `\n`, `|`) into a single native vector PDF
/// via Direct2D `ID2D1PrintControl`.
/// - `emf_paths`: null-terminated UTF-8 or ANSI string with EMF paths.
/// - `pdf_path`: null-terminated destination `.pdf` file path.
/// - `printer_name`: optional printer name (`NULL` or `""` auto-detects Microsoft Print to PDF).
/// - `raster_dpi`: fallback DPI for embedded raster effects (`0` defaults to `300`).
/// Returns `0` (`REMF_OK`) on success or a negative error code (details in `remftopdf_last_error`).
#[no_mangle]
pub unsafe extern "system" fn remftopdf_convert_emf_list(
    emf_paths: *const c_char,
    pdf_path: *const c_char,
    printer_name: *const c_char,
    raster_dpi: u32,
) -> i32 {
    clear_last_error();

    let Some(list_str) = decode_c_str(emf_paths) else {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "emf_paths pointer is NULL",
        ));
    };
    let Some(pdf_str) = decode_c_str(pdf_path) else {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "pdf_path pointer is NULL",
        ));
    };
    let printer = decode_c_str(printer_name).filter(|s| !s.trim().is_empty());
    let paths = split_emf_list(&list_str);

    #[cfg(windows)]
    {
        match convert_emf_files(&paths, PathBuf::from(pdf_str), printer, raster_dpi) {
            Ok(()) => REMF_OK,
            Err(e) => record_error(e),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (paths, pdf_str, printer, raster_dpi);
        record_error(RemfError::new(
            crate::error::REMF_ERR_INTERNAL,
            "ID2D1PrintControl conversion is only supported on Windows",
        ))
    }
}

/// UTF-16 (`PCWSTR`) variant of `remftopdf_convert_emf_list`.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_convert_emf_list_w(
    emf_paths: *const u16,
    pdf_path: *const u16,
    printer_name: *const u16,
    raster_dpi: u32,
) -> i32 {
    clear_last_error();

    let Some(list_str) = decode_wide_str(emf_paths) else {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "emf_paths pointer is NULL",
        ));
    };
    let Some(pdf_str) = decode_wide_str(pdf_path) else {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "pdf_path pointer is NULL",
        ));
    };
    let printer = decode_wide_str(printer_name).filter(|s| !s.trim().is_empty());
    let paths = split_emf_list(&list_str);

    #[cfg(windows)]
    {
        match convert_emf_files(&paths, PathBuf::from(pdf_str), printer, raster_dpi) {
            Ok(()) => REMF_OK,
            Err(e) => record_error(e),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (paths, pdf_str, printer, raster_dpi);
        record_error(RemfError::new(
            crate::error::REMF_ERR_INTERNAL,
            "ID2D1PrintControl conversion is only supported on Windows",
        ))
    }
}

/// Opens an incremental EMF-to-PDF conversion session (UTF-8 / ANSI paths).
/// Returns an opaque non-NULL session handle on success, or `NULL` on failure (check `remftopdf_last_error`).
#[no_mangle]
pub unsafe extern "system" fn remftopdf_session_create(
    pdf_path: *const c_char,
    printer_name: *const c_char,
    raster_dpi: u32,
) -> *mut c_void {
    clear_last_error();

    let Some(pdf_str) = decode_c_str(pdf_path) else {
        record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "pdf_path pointer is NULL",
        ));
        return std::ptr::null_mut();
    };
    let printer = decode_c_str(printer_name).filter(|s| !s.trim().is_empty());

    #[cfg(windows)]
    {
        match PdfSession::create(PathBuf::from(pdf_str), printer, raster_dpi) {
            Ok(session) => Box::into_raw(Box::new(session)) as *mut c_void,
            Err(e) => {
                record_error(e);
                std::ptr::null_mut()
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (pdf_str, printer, raster_dpi);
        record_error(RemfError::new(
            crate::error::REMF_ERR_INTERNAL,
            "ID2D1PrintControl session is only supported on Windows",
        ));
        std::ptr::null_mut()
    }
}

/// UTF-16 (`PCWSTR`) variant of `remftopdf_session_create`.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_session_create_w(
    pdf_path: *const u16,
    printer_name: *const u16,
    raster_dpi: u32,
) -> *mut c_void {
    clear_last_error();

    let Some(pdf_str) = decode_wide_str(pdf_path) else {
        record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "pdf_path pointer is NULL",
        ));
        return std::ptr::null_mut();
    };
    let printer = decode_wide_str(printer_name).filter(|s| !s.trim().is_empty());

    #[cfg(windows)]
    {
        match PdfSession::create(PathBuf::from(pdf_str), printer, raster_dpi) {
            Ok(session) => Box::into_raw(Box::new(session)) as *mut c_void,
            Err(e) => {
                record_error(e);
                std::ptr::null_mut()
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (pdf_str, printer, raster_dpi);
        record_error(RemfError::new(
            crate::error::REMF_ERR_INTERNAL,
            "ID2D1PrintControl session is only supported on Windows",
        ));
        std::ptr::null_mut()
    }
}

/// Adds a single `.emf` page to an active session (UTF-8 / ANSI path).
#[no_mangle]
pub unsafe extern "system" fn remftopdf_session_add_emf(
    session: *mut c_void,
    emf_path: *const c_char,
) -> i32 {
    clear_last_error();

    if session.is_null() {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "session handle is NULL",
        ));
    }
    let Some(emf_str) = decode_c_str(emf_path) else {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "emf_path pointer is NULL",
        ));
    };

    #[cfg(windows)]
    {
        let sess = &*(session as *const PdfSession);
        match sess.add_emf(PathBuf::from(emf_str)) {
            Ok(()) => REMF_OK,
            Err(e) => record_error(e),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = emf_str;
        record_error(RemfError::new(
            crate::error::REMF_ERR_INTERNAL,
            "Not supported on non-Windows platforms",
        ))
    }
}

/// UTF-16 (`PCWSTR`) variant of `remftopdf_session_add_emf`.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_session_add_emf_w(
    session: *mut c_void,
    emf_path: *const u16,
) -> i32 {
    clear_last_error();

    if session.is_null() {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "session handle is NULL",
        ));
    }
    let Some(emf_str) = decode_wide_str(emf_path) else {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "emf_path pointer is NULL",
        ));
    };

    #[cfg(windows)]
    {
        let sess = &*(session as *const PdfSession);
        match sess.add_emf(PathBuf::from(emf_str)) {
            Ok(()) => REMF_OK,
            Err(e) => record_error(e),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = emf_str;
        record_error(RemfError::new(
            crate::error::REMF_ERR_INTERNAL,
            "Not supported on non-Windows platforms",
        ))
    }
}

/// Finalizes the session, waits for the print spooler to finish writing the PDF,
/// and frees the session handle. Do not use `session` after calling this function.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_session_finish(session: *mut c_void) -> i32 {
    clear_last_error();

    if session.is_null() {
        return record_error(RemfError::new(
            REMF_ERR_INVALID_ARG,
            "session handle is NULL",
        ));
    }

    #[cfg(windows)]
    {
        let sess = Box::from_raw(session as *mut PdfSession);
        match sess.finish() {
            Ok(()) => REMF_OK,
            Err(e) => record_error(e),
        }
    }
    #[cfg(not(windows))]
    {
        record_error(RemfError::new(
            crate::error::REMF_ERR_INTERNAL,
            "Not supported on non-Windows platforms",
        ))
    }
}

/// Cancels an active session, removes any incomplete output file, and frees the session handle.
#[no_mangle]
pub unsafe extern "system" fn remftopdf_session_cancel(session: *mut c_void) {
    if session.is_null() {
        return;
    }

    #[cfg(windows)]
    {
        let sess = Box::from_raw(session as *mut PdfSession);
        sess.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_various_delimiters() {
        let paths = split_emf_list(" C:\\a\\p1.emf ; C:\\a\\p2.emf\r\nC:\\a\\p3.emf|C:\\a\\p4.emf ");
        assert_eq!(paths.len(), 4);
        assert_eq!(paths[0], PathBuf::from("C:\\a\\p1.emf"));
        assert_eq!(paths[3], PathBuf::from("C:\\a\\p4.emf"));
    }
}
