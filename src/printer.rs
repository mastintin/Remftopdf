#[cfg(windows)]
use crate::error::{RemfError, REMF_ERR_NO_PDF_PRINTER};

#[cfg(windows)]
use windows::core::{PCWSTR, PWSTR};
#[cfg(windows)]
use windows::Win32::Graphics::Printing::{
    EnumPrintersW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_INFO_2W,
};

#[cfg(windows)]
unsafe fn pwstr_to_string(ptr: PWSTR) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        ptr.to_string().unwrap_or_default()
    }
}

/// Enumerates installed Windows printers and finds the built-in
/// Microsoft Print to PDF printer regardless of OS display language
/// (e.g. "Microsoft Print to PDF", "Imprimir en PDF de Microsoft", etc.).
#[cfg(windows)]
pub fn find_microsoft_pdf_printer() -> Result<String, RemfError> {
    let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
    let mut cb_needed: u32 = 0;
    let mut c_returned: u32 = 0;

    unsafe {
        let _ = EnumPrintersW(
            flags,
            PCWSTR::null(),
            2,
            None,
            &mut cb_needed,
            &mut c_returned,
        );
    }

    if cb_needed == 0 {
        return Err(RemfError::new(
            REMF_ERR_NO_PDF_PRINTER,
            "No Windows printers found (is the Print Spooler service running?)",
        ));
    }

    let mut buffer = vec![0u8; cb_needed as usize];
    let enum_res = unsafe {
        EnumPrintersW(
            flags,
            PCWSTR::null(),
            2,
            Some(buffer.as_mut_slice()),
            &mut cb_needed,
            &mut c_returned,
        )
    };

    if let Err(e) = enum_res {
        return Err(RemfError::new(
            REMF_ERR_NO_PDF_PRINTER,
            format!("EnumPrintersW failed: {e}"),
        ));
    }

    let printers = unsafe {
        std::slice::from_raw_parts(buffer.as_ptr() as *const PRINTER_INFO_2W, c_returned as usize)
    };

    let mut fallback_by_name: Option<String> = None;
    let mut fallback_by_fuzzy: Option<String> = None;

    for info in printers {
        let printer_name = unsafe { pwstr_to_string(info.pPrinterName) };
        let driver_name = unsafe { pwstr_to_string(info.pDriverName) };

        if printer_name.is_empty() {
            continue;
        }

        let driver_lower = driver_name.to_ascii_lowercase();
        let name_lower = printer_name.to_ascii_lowercase();

        // Priority 1: invariant Microsoft PDF driver name.
        if driver_lower == "microsoft print to pdf" {
            return Ok(printer_name);
        }

        // Priority 2: exact English printer name.
        if fallback_by_name.is_none() && name_lower == "microsoft print to pdf" {
            fallback_by_name = Some(printer_name.clone());
        }

        // Priority 3: localized Microsoft PDF printer/driver match.
        if fallback_by_fuzzy.is_none()
            && ((driver_lower.contains("microsoft") && driver_lower.contains("pdf"))
                || (name_lower.contains("microsoft") && name_lower.contains("pdf")))
        {
            fallback_by_fuzzy = Some(printer_name);
        }
    }

    if let Some(name) = fallback_by_name.or(fallback_by_fuzzy) {
        return Ok(name);
    }

    Err(RemfError::new(
        REMF_ERR_NO_PDF_PRINTER,
        "Microsoft Print to PDF printer was not found. Enable 'Microsoft Print to PDF' in Windows Features or specify a custom XPS/PDF printer name.",
    ))
}

#[cfg(not(windows))]
pub fn find_microsoft_pdf_printer() -> Result<String, crate::error::RemfError> {
    Err(crate::error::RemfError::new(
        crate::error::REMF_ERR_NO_PDF_PRINTER,
        "Windows printer enumeration is only available on Windows",
    ))
}
