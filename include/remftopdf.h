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

/* -------------------------------------------------------------------------
 * Direct PDF Generation API (powered by krilla — no virtual printer needed)
 * Dimensions, coordinates, font sizes, and radii are in milli-points
 * (1000 = 1.0 pt = 1/72 inch) for ABI-safe 32/64-bit integer FFI.
 * ------------------------------------------------------------------------- */
typedef void* RemfKrillaSession;

RemfKrillaSession REMF_CALL remftopdf_kr_create(const char* output_path, int32_t width_mpt, int32_t height_mpt);
int32_t REMF_CALL remftopdf_kr_add_page(RemfKrillaSession session, int32_t width_mpt, int32_t height_mpt);
int32_t REMF_CALL remftopdf_kr_goto_page(RemfKrillaSession session, int32_t page_1based);
int32_t REMF_CALL remftopdf_kr_set_default_size(RemfKrillaSession session, int32_t width_mpt, int32_t height_mpt);
int32_t REMF_CALL remftopdf_kr_page_count(RemfKrillaSession session);
int32_t REMF_CALL remftopdf_kr_current_page(RemfKrillaSession session);

int32_t REMF_CALL remftopdf_kr_define_font(RemfKrillaSession session, const char* font_name);
int32_t REMF_CALL remftopdf_kr_measure_text(RemfKrillaSession session, int32_t font_id, int32_t font_size_mpt, const char* text);
int32_t REMF_CALL remftopdf_kr_draw_text(
    RemfKrillaSession session,
    int32_t x_mpt,
    int32_t y_mpt,
    const char* text,
    int32_t font_id,
    int32_t font_size_mpt,
    int32_t align,
    uint32_t rgb_color
);
int32_t REMF_CALL remftopdf_kr_draw_text_ex(
    RemfKrillaSession session,
    int32_t x_mpt,
    int32_t y_mpt,
    const char* text,
    int32_t font_id,
    int32_t font_size_mpt,
    int32_t align,
    uint32_t rgb_color,
    int32_t alpha,
    int32_t angle_mdeg
);

int32_t REMF_CALL remftopdf_kr_draw_image(
    RemfKrillaSession session,
    int32_t x_mpt,
    int32_t y_mpt,
    int32_t w_mpt,
    int32_t h_mpt,
    const char* image_path
);
int32_t REMF_CALL remftopdf_kr_draw_line(
    RemfKrillaSession session,
    int32_t x1_mpt,
    int32_t y1_mpt,
    int32_t x2_mpt,
    int32_t y2_mpt,
    int32_t line_width_mpt,
    uint32_t rgb_color
);
int32_t REMF_CALL remftopdf_kr_draw_rect(
    RemfKrillaSession session,
    int32_t x_mpt,
    int32_t y_mpt,
    int32_t w_mpt,
    int32_t h_mpt,
    int32_t line_width_mpt,
    uint32_t stroke_rgb,
    int32_t fill_rgb
);
int32_t REMF_CALL remftopdf_kr_draw_rect_ex(
    RemfKrillaSession session,
    int32_t x_mpt,
    int32_t y_mpt,
    int32_t w_mpt,
    int32_t h_mpt,
    int32_t line_width_mpt,
    uint32_t stroke_rgb,
    int32_t fill_rgb,
    int32_t radius_mpt,
    int32_t alpha
);
int32_t REMF_CALL remftopdf_kr_draw_circle(
    RemfKrillaSession session,
    int32_t cx_mpt,
    int32_t cy_mpt,
    int32_t r_mpt,
    int32_t line_width_mpt,
    uint32_t stroke_rgb,
    int32_t fill_rgb,
    int32_t alpha
);

int32_t REMF_CALL remftopdf_kr_add_page_link(
    RemfKrillaSession session,
    int32_t x_mpt,
    int32_t y_mpt,
    int32_t w_mpt,
    int32_t h_mpt,
    int32_t target_page_1based
);
int32_t REMF_CALL remftopdf_kr_add_url_link(
    RemfKrillaSession session,
    int32_t x_mpt,
    int32_t y_mpt,
    int32_t w_mpt,
    int32_t h_mpt,
    const char* url
);
int32_t REMF_CALL remftopdf_kr_set_metadata(
    RemfKrillaSession session,
    const char* title,
    const char* author,
    const char* subject,
    const char* creator
);
int32_t REMF_CALL remftopdf_kr_set_pdfa(RemfKrillaSession session, int32_t level);
int32_t REMF_CALL remftopdf_kr_attach_file(
    RemfKrillaSession session,
    const char* file_path,
    const char* mime_type,
    const char* description
);

int32_t REMF_CALL remftopdf_kr_finish(RemfKrillaSession session);
void REMF_CALL remftopdf_kr_cancel(RemfKrillaSession session);

#ifdef __cplusplus
}
#endif

#endif /* REMFTOPDF_H */
