#ifndef REMFTOPDF_H
#define REMFTOPDF_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32)
#define REMF_CALL __stdcall
#else
#define REMF_CALL
#endif

/* Return codes */
#define REMF_OK                  0
#define REMF_ERR_INVALID_ARG    -1
#define REMF_ERR_FILE_NOT_FOUND -2
#define REMF_ERR_INVALID_EMF    -3
#define REMF_ERR_NO_PDF_PRINTER -4
#define REMF_ERR_COM_INIT       -5
#define REMF_ERR_D2D_INIT       -6
#define REMF_ERR_PRINT_TARGET   -7
#define REMF_ERR_RENDER_PAGE    -8
#define REMF_ERR_FINISH_JOB     -9
#define REMF_ERR_NO_PAGES      -10
#define REMF_ERR_TIMEOUT       -11
#define REMF_ERR_INTERNAL      -99

typedef void* RemfToPdfSession;

/** Returns a static null-terminated ASCII library version string (e.g. "0.1.0"). */
const char* REMF_CALL remftopdf_version(void);

/**
 * Copies the last error message on the current thread (UTF-8) into out_buf.
 * Returns bytes written (excluding NUL), or required length if out_buf is NULL.
 */
int32_t REMF_CALL remftopdf_last_error(char* out_buf, uint32_t buf_len);

/** UTF-16 (wchar_t) variant of remftopdf_last_error. */
int32_t REMF_CALL remftopdf_last_error_w(uint16_t* out_buf, uint32_t buf_len);

/**
 * Detects the installed Microsoft Print to PDF printer name in any Windows language.
 * Returns length written (>= 0) on success or negative error code on failure.
 */
int32_t REMF_CALL remftopdf_find_pdf_printer(char* out_buf, uint32_t buf_len);

/** UTF-16 variant of remftopdf_find_pdf_printer. */
int32_t REMF_CALL remftopdf_find_pdf_printer_w(uint16_t* out_buf, uint32_t buf_len);

/**
 * Converts a delimited list of EMF files (';', '\n', or '|') to a native vector PDF
 * using Direct2D ID2D1PrintControl.
 * - emf_paths: null-terminated UTF-8 or Windows ANSI (CP_ACP) string.
 * - pdf_path: destination .pdf path (UTF-8 or CP_ACP).
 * - printer_name: optional printer name (NULL or "" auto-detects Microsoft Print to PDF).
 * - raster_dpi: fallback DPI for rasterized effects (0 defaults to 300).
 */
int32_t REMF_CALL remftopdf_convert_emf_list(
    const char* emf_paths,
    const char* pdf_path,
    const char* printer_name,
    uint32_t raster_dpi
);

/** UTF-16 variant of remftopdf_convert_emf_list. */
int32_t REMF_CALL remftopdf_convert_emf_list_w(
    const uint16_t* emf_paths,
    const uint16_t* pdf_path,
    const uint16_t* printer_name,
    uint32_t raster_dpi
);

/** Opens an incremental EMF-to-PDF session. Returns NULL on error (see remftopdf_last_error). */
RemfToPdfSession REMF_CALL remftopdf_session_create(
    const char* pdf_path,
    const char* printer_name,
    uint32_t raster_dpi
);

/** UTF-16 variant of remftopdf_session_create. */
RemfToPdfSession REMF_CALL remftopdf_session_create_w(
    const uint16_t* pdf_path,
    const uint16_t* printer_name,
    uint32_t raster_dpi
);

/** Adds one EMF file as a vector page to an open session. */
int32_t REMF_CALL remftopdf_session_add_emf(
    RemfToPdfSession session,
    const char* emf_path
);

/** UTF-16 variant of remftopdf_session_add_emf. */
int32_t REMF_CALL remftopdf_session_add_emf_w(
    RemfToPdfSession session,
    const uint16_t* emf_path
);

/** Finalizes the PDF, waits for flush completion, and frees the session handle. */
int32_t REMF_CALL remftopdf_session_finish(RemfToPdfSession session);

/** Cancels an active session, removes incomplete output, and frees the session handle. */
void REMF_CALL remftopdf_session_cancel(RemfToPdfSession session);

#ifdef __cplusplus
}
#endif

#endif /* REMFTOPDF_H */
