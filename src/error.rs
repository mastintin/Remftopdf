use std::cell::RefCell;

pub const REMF_OK: i32 = 0;
pub const REMF_ERR_INVALID_ARG: i32 = -1;
pub const REMF_ERR_FILE_NOT_FOUND: i32 = -2;
pub const REMF_ERR_INVALID_EMF: i32 = -3;
pub const REMF_ERR_NO_PDF_PRINTER: i32 = -4;
pub const REMF_ERR_COM_INIT: i32 = -5;
pub const REMF_ERR_D2D_INIT: i32 = -6;
pub const REMF_ERR_PRINT_TARGET: i32 = -7;
pub const REMF_ERR_RENDER_PAGE: i32 = -8;
pub const REMF_ERR_FINISH_JOB: i32 = -9;
pub const REMF_ERR_NO_PAGES: i32 = -10;
pub const REMF_ERR_TIMEOUT: i32 = -11;
pub const REMF_ERR_INTERNAL: i32 = -99;

#[derive(Debug, Clone)]
pub struct RemfError {
    pub code: i32,
    pub message: String,
}

impl RemfError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for RemfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[code {}] {}", self.code, self.message)
    }
}

impl std::error::Error for RemfError {}

thread_local! {
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn clear_last_error() {
    LAST_ERROR.with(|cell| cell.borrow_mut().clear());
}

pub fn set_last_error(message: impl Into<String>) {
    let msg = message.into();
    LAST_ERROR.with(|cell| {
        *cell.borrow_mut() = msg;
    });
}

pub fn get_last_error() -> String {
    LAST_ERROR.with(|cell| cell.borrow().clone())
}

pub fn record_error(err: RemfError) -> i32 {
    set_last_error(err.message);
    err.code
}
