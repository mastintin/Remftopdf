#![cfg(windows)]

use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use windows::core::{implement, Interface, Result as WinResult, GUID, PCWSTR};
use windows::Win32::Foundation::{DISP_E_MEMBERNOTFOUND, E_NOTIMPL};
use windows::Win32::Storage::Xps::Printing::{
    IPrintDocumentPackageStatusEvent, IPrintDocumentPackageStatusEvent_Impl,
    IPrintDocumentPackageTarget, PrintDocumentPackageCompletion_InProgress,
    PrintDocumentPackageStatus,
};
use windows::Win32::System::Com::{
    IConnectionPoint, IConnectionPointContainer, IDispatch_Impl, ITypeInfo, DISPATCH_FLAGS,
    DISPPARAMS, EXCEPINFO,
};
use windows::Win32::System::Variant::VARIANT;

use crate::error::{RemfError, REMF_ERR_FINISH_JOB, REMF_ERR_TIMEOUT};

struct WaitState {
    terminal_status: Mutex<Option<PrintDocumentPackageStatus>>,
    condvar: Condvar,
}

impl WaitState {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            terminal_status: Mutex::new(None),
            condvar: Condvar::new(),
        })
    }

    fn notify_status(&self, status: PrintDocumentPackageStatus) {
        if status.Completion != PrintDocumentPackageCompletion_InProgress {
            let mut guard = self.terminal_status.lock().unwrap_or_else(|e| e.into_inner());
            *guard = Some(status);
            self.condvar.notify_all();
        }
    }

    fn wait(&self, timeout: Duration) -> Result<PrintDocumentPackageStatus, RemfError> {
        let deadline = Instant::now() + timeout;
        let mut guard = self.terminal_status.lock().unwrap_or_else(|e| e.into_inner());

        while guard.is_none() {
            let now = Instant::now();
            if now >= deadline {
                return Err(RemfError::new(
                    REMF_ERR_TIMEOUT,
                    format!(
                        "Timed out after {}s waiting for Windows print spooler to finish writing PDF",
                        timeout.as_secs()
                    ),
                ));
            }
            let remaining = deadline - now;
            let (new_guard, wait_res) = self
                .condvar
                .wait_timeout(guard, remaining)
                .unwrap_or_else(|e| e.into_inner());
            guard = new_guard;
            if wait_res.timed_out() && guard.is_none() {
                return Err(RemfError::new(
                    REMF_ERR_TIMEOUT,
                    format!(
                        "Timed out after {}s waiting for Windows print spooler to finish writing PDF",
                        timeout.as_secs()
                    ),
                ));
            }
        }

        Ok(guard.unwrap())
    }
}

#[implement(IPrintDocumentPackageStatusEvent)]
struct PackageStatusSink {
    state: Arc<WaitState>,
}

impl IDispatch_Impl for PackageStatusSink_Impl {
    fn GetTypeInfoCount(&self) -> WinResult<u32> {
        Ok(0)
    }

    fn GetTypeInfo(&self, _itinfo: u32, _lcid: u32) -> WinResult<ITypeInfo> {
        Err(E_NOTIMPL.into())
    }

    fn GetIDsOfNames(
        &self,
        _riid: *const GUID,
        _rgsznames: *const PCWSTR,
        _cnames: u32,
        _lcid: u32,
        _rgdispid: *mut i32,
    ) -> WinResult<()> {
        Err(E_NOTIMPL.into())
    }

    fn Invoke(
        &self,
        _dispidmember: i32,
        _riid: *const GUID,
        _lcid: u32,
        _wflags: DISPATCH_FLAGS,
        _pdispparams: *const DISPPARAMS,
        _pvarresult: *mut VARIANT,
        _pexcepinfo: *mut EXCEPINFO,
        _puargerr: *mut u32,
    ) -> WinResult<()> {
        Err(DISP_E_MEMBERNOTFOUND.into())
    }
}

impl IPrintDocumentPackageStatusEvent_Impl for PackageStatusSink_Impl {
    fn PackageStatusUpdated(
        &self,
        packagestatus: *const PrintDocumentPackageStatus,
    ) -> WinResult<()> {
        if !packagestatus.is_null() {
            let status = unsafe { *packagestatus };
            self.state.notify_status(status);
        }
        Ok(())
    }
}

pub struct StatusSubscription {
    connection_point: IConnectionPoint,
    cookie: u32,
    state: Arc<WaitState>,
}

impl StatusSubscription {
    pub fn attach(target: &IPrintDocumentPackageTarget) -> Result<Self, RemfError> {
        let state = WaitState::new();
        let sink: IPrintDocumentPackageStatusEvent = PackageStatusSink {
            state: Arc::clone(&state),
        }
        .into();

        unsafe {
            let cpc: IConnectionPointContainer = target.cast().map_err(|e| {
                RemfError::new(
                    REMF_ERR_FINISH_JOB,
                    format!("QueryInterface(IConnectionPointContainer) failed: {e}"),
                )
            })?;

            let connection_point = cpc
                .FindConnectionPoint(&IPrintDocumentPackageStatusEvent::IID)
                .map_err(|e| {
                    RemfError::new(
                        REMF_ERR_FINISH_JOB,
                        format!("FindConnectionPoint(IPrintDocumentPackageStatusEvent) failed: {e}"),
                    )
                })?;

            let cookie = connection_point.Advise(&sink).map_err(|e| {
                RemfError::new(
                    REMF_ERR_FINISH_JOB,
                    format!("IConnectionPoint::Advise failed: {e}"),
                )
            })?;

            Ok(Self {
                connection_point,
                cookie,
                state,
            })
        }
    }

    pub fn wait_for_completion(&self, timeout: Duration) -> Result<PrintDocumentPackageStatus, RemfError> {
        self.state.wait(timeout)
    }
}

impl Drop for StatusSubscription {
    fn drop(&mut self) {
        unsafe {
            let _ = self.connection_point.Unadvise(self.cookie);
        }
    }
}
