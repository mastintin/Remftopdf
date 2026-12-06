#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::core::{Interface, PCWSTR};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1CommandList, ID2D1Device, ID2D1DeviceContext, ID2D1Factory1,
    ID2D1GdiMetafile, ID2D1PrintControl, D2D1_COLOR_SPACE_SRGB, D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_FACTORY_OPTIONS, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_PRINT_CONTROL_PROPERTIES,
    D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT,
};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, IWICImagingFactory};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::Storage::Xps::Printing::{
    IPrintDocumentPackageTarget, IPrintDocumentPackageTargetFactory,
    PrintDocumentPackageCompletion_Canceled, PrintDocumentPackageCompletion_Completed,
    PrintDocumentPackageCompletion_Failed, PrintDocumentPackageTargetFactory,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IStream, CLSCTX_INPROC_SERVER,
    COINIT_MULTITHREADED, STGC_DEFAULT, STGM_CREATE, STGM_SHARE_EXCLUSIVE, STGM_WRITE,
    STREAM_SEEK_SET,
};
use windows::Win32::UI::Shell::{SHCreateMemStream, SHCreateStreamOnFileEx};

use crate::emf::{parse_emf_header, resolve_page_layout};
use crate::emf_renderer::EmfVectorPlayer;
use crate::error::{
    RemfError, REMF_ERR_COM_INIT, REMF_ERR_D2D_INIT, REMF_ERR_FILE_NOT_FOUND,
    REMF_ERR_FINISH_JOB, REMF_ERR_INTERNAL, REMF_ERR_INVALID_ARG, REMF_ERR_NO_PAGES,
    REMF_ERR_PRINT_TARGET, REMF_ERR_RENDER_PAGE,
};
use crate::printer::find_microsoft_pdf_printer;
use crate::status_event::StatusSubscription;

const DEFAULT_RASTER_DPI: f32 = 300.0;
const JOB_COMPLETION_TIMEOUT: Duration = Duration::from_secs(120);

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct ComGuard;

impl ComGuard {
    fn init_mta() -> Result<Self, RemfError> {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if hr.is_err() {
            return Err(RemfError::new(
                REMF_ERR_COM_INIT,
                format!("CoInitializeEx(COINIT_MULTITHREADED) failed: {hr:?}"),
            ));
        }
        Ok(Self)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

fn create_d3d11_device() -> Result<ID3D11Device, RemfError> {
    let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;

    for driver_type in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
        let mut device: Option<ID3D11Device> = None;
        let res = unsafe {
            D3D11CreateDevice(
                None,
                driver_type,
                HMODULE::default(),
                flags,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
        };
        if res.is_ok() {
            if let Some(dev) = device {
                return Ok(dev);
            }
        }
    }

    Err(RemfError::new(
        REMF_ERR_D2D_INIT,
        "D3D11CreateDevice failed for both HARDWARE and WARP drivers",
    ))
}

struct PrintPipeline {
    d2d_factory: ID2D1Factory1,
    d2d_context: ID2D1DeviceContext,
    dwrite_factory: IDWriteFactory,
    wic_factory: IWICImagingFactory,
    print_control: ID2D1PrintControl,
    doc_target: IPrintDocumentPackageTarget,
    status_sub: Option<StatusSubscription>,
    output_stream: IStream,
    pdf_path: PathBuf,
    pages_added: u32,
}

impl PrintPipeline {
    fn new(
        pdf_path: PathBuf,
        printer_name: String,
        raster_dpi: f32,
    ) -> Result<Self, RemfError> {
        if let Some(parent) = pdf_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    RemfError::new(
                        REMF_ERR_PRINT_TARGET,
                        format!(
                            "Failed to create output directory '{}': {e}",
                            parent.display()
                        ),
                    )
                })?;
            }
        }

        let d3d_device = create_d3d11_device()?;
        let dxgi_device: IDXGIDevice = d3d_device.cast().map_err(|e| {
            RemfError::new(REMF_ERR_D2D_INIT, format!("Failed to cast to IDXGIDevice: {e}"))
        })?;

        let factory_options = D2D1_FACTORY_OPTIONS::default();
        let d2d_factory: ID2D1Factory1 = unsafe {
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, Some(&factory_options))
        }
        .map_err(|e| {
            RemfError::new(
                REMF_ERR_D2D_INIT,
                format!("D2D1CreateFactory(ID2D1Factory1) failed: {e}"),
            )
        })?;

        let d2d_device: ID2D1Device =
            unsafe { d2d_factory.CreateDevice(&dxgi_device) }.map_err(|e| {
                RemfError::new(
                    REMF_ERR_D2D_INIT,
                    format!("ID2D1Factory1::CreateDevice failed: {e}"),
                )
            })?;

        let d2d_context: ID2D1DeviceContext =
            unsafe { d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE) }.map_err(
                |e| {
                    RemfError::new(
                        REMF_ERR_D2D_INIT,
                        format!("ID2D1Device::CreateDeviceContext failed: {e}"),
                    )
                },
            )?;

        let dwrite_factory: IDWriteFactory =
            unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.map_err(|e| {
                RemfError::new(
                    REMF_ERR_D2D_INIT,
                    format!("DWriteCreateFactory failed: {e}"),
                )
            })?;

        let wic_factory: IWICImagingFactory =
            unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
                .map_err(|e| {
                    RemfError::new(
                        REMF_ERR_D2D_INIT,
                        format!("CoCreateInstance(CLSID_WICImagingFactory) failed: {e}"),
                    )
                })?;

        let pdf_path_str = pdf_path.to_string_lossy();
        let pdf_wide = to_wide_null(&pdf_path_str);
        let stgm = (STGM_CREATE | STGM_WRITE | STGM_SHARE_EXCLUSIVE).0;
        let output_stream: IStream = unsafe {
            SHCreateStreamOnFileEx(
                PCWSTR(pdf_wide.as_ptr()),
                stgm,
                FILE_ATTRIBUTE_NORMAL.0,
                true,
                None,
            )
        }
        .map_err(|e| {
            RemfError::new(
                REMF_ERR_PRINT_TARGET,
                format!("SHCreateStreamOnFileEx('{}') failed: {e}", pdf_path.display()),
            )
        })?;

        // Microsoft docs require seek pointer to be positioned at 0 before passing jobOutputStream.
        unsafe {
            output_stream.Seek(0, STREAM_SEEK_SET, None).map_err(|e| {
                RemfError::new(
                    REMF_ERR_PRINT_TARGET,
                    format!("IStream::Seek(0) on output PDF stream failed: {e}"),
                )
            })?;
        }

        let target_factory: IPrintDocumentPackageTargetFactory = unsafe {
            CoCreateInstance(
                &PrintDocumentPackageTargetFactory,
                None,
                CLSCTX_INPROC_SERVER,
            )
        }
        .map_err(|e| {
            RemfError::new(
                REMF_ERR_PRINT_TARGET,
                format!("CoCreateInstance(PrintDocumentPackageTargetFactory) failed: {e}"),
            )
        })?;

        let printer_wide = to_wide_null(&printer_name);
        let job_name_wide = to_wide_null("Remftopdf Vector PDF");

        let doc_target: IPrintDocumentPackageTarget = unsafe {
            target_factory.CreateDocumentPackageTargetForPrintJob(
                PCWSTR(printer_wide.as_ptr()),
                PCWSTR(job_name_wide.as_ptr()),
                &output_stream,
                None,
            )
        }
        .map_err(|e| {
            RemfError::new(
                REMF_ERR_PRINT_TARGET,
                format!(
                    "CreateDocumentPackageTargetForPrintJob(printer='{}') failed: {e}",
                    printer_name
                ),
            )
        })?;

        let status_sub = StatusSubscription::attach(&doc_target).ok();

        let props = D2D1_PRINT_CONTROL_PROPERTIES {
            fontSubset: D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT,
            rasterDPI: if raster_dpi > 0.0 {
                raster_dpi
            } else {
                DEFAULT_RASTER_DPI
            },
            colorSpace: D2D1_COLOR_SPACE_SRGB,
        };

        let print_control: ID2D1PrintControl =
            unsafe { d2d_device.CreatePrintControl(&wic_factory, &doc_target, Some(&props)) }
                .map_err(|e| {
                    RemfError::new(
                        REMF_ERR_D2D_INIT,
                        format!("ID2D1Device::CreatePrintControl failed: {e}"),
                    )
                })?;

        Ok(Self {
            d2d_factory,
            d2d_context,
            dwrite_factory,
            wic_factory,
            print_control,
            doc_target,
            status_sub,
            output_stream,
            pdf_path,
            pages_added: 0,
        })
    }

    fn add_emf_file(&mut self, emf_path: &Path) -> Result<(), RemfError> {
        if !emf_path.exists() {
            return Err(RemfError::new(
                REMF_ERR_FILE_NOT_FOUND,
                format!("EMF file not found: '{}'", emf_path.display()),
            ));
        }

        let bytes = std::fs::read(emf_path).map_err(|e| {
            RemfError::new(
                REMF_ERR_FILE_NOT_FOUND,
                format!("Failed to read EMF file '{}': {e}", emf_path.display()),
            )
        })?;

        let header = parse_emf_header(&bytes)?;

        // Query optional Direct2D metafile bounds purely for page layout sizing (never DrawGdiMetafile,
        // which triggers D1227 bitmap rasterization inside ID2D1PrintControl!).
        let d2d_bounds = unsafe { SHCreateMemStream(Some(&bytes)) }
            .and_then(|s| unsafe { self.d2d_factory.CreateGdiMetafile(&s) }.ok())
            .and_then(|mf: ID2D1GdiMetafile| unsafe { mf.GetBounds() }.ok())
            .map(|r| (r.left, r.top, r.right, r.bottom));

        let ((page_w, page_h), (offset_x, offset_y)) = resolve_page_layout(&header, d2d_bounds);

        let command_list: ID2D1CommandList =
            unsafe { self.d2d_context.CreateCommandList() }.map_err(|e| {
                RemfError::new(
                    REMF_ERR_RENDER_PAGE,
                    format!("ID2D1DeviceContext::CreateCommandList failed: {e}"),
                )
            })?;

        unsafe {
            self.d2d_context.SetTarget(&command_list);
            self.d2d_context.BeginDraw();
            self.d2d_context.SetTransform(&Matrix3x2::identity());
        }

        // Translate EMF records directly into native Direct2D vector geometries & DirectWrite text!
        let play_res = {
            let mut player = EmfVectorPlayer::new(
                &self.d2d_factory,
                &self.d2d_context,
                &self.dwrite_factory,
                &self.wic_factory,
                &header,
                (offset_x, offset_y),
            );
            player.play(&bytes)
        };

        unsafe {
            let end_res = self.d2d_context.EndDraw(None, None);
            self.d2d_context.SetTarget(None);

            play_res?;
            end_res.map_err(|e| {
                RemfError::new(
                    REMF_ERR_RENDER_PAGE,
                    format!(
                        "ID2D1DeviceContext::EndDraw failed for '{}': {e}",
                        emf_path.display()
                    ),
                )
            })?;

            command_list.Close().map_err(|e| {
                RemfError::new(
                    REMF_ERR_RENDER_PAGE,
                    format!("ID2D1CommandList::Close failed: {e}"),
                )
            })?;

            let page_size = D2D_SIZE_F {
                width: page_w,
                height: page_h,
            };

            self.print_control
                .AddPage(&command_list, page_size, None, None, None)
                .map_err(|e| {
                    RemfError::new(
                        REMF_ERR_RENDER_PAGE,
                        format!(
                            "ID2D1PrintControl::AddPage failed for '{}' ({page_w:.1}x{page_h:.1} DIPs): {e}",
                            emf_path.display()
                        ),
                    )
                })?;
        }

        self.pages_added += 1;
        Ok(())
    }

    fn finish(self) -> Result<(), RemfError> {
        if self.pages_added == 0 {
            self.cancel();
            return Err(RemfError::new(
                REMF_ERR_NO_PAGES,
                "Cannot finalize PDF with zero pages added",
            ));
        }

        let Self {
            d2d_factory: _d2d_factory,
            d2d_context: _d2d_context,
            dwrite_factory: _dwrite_factory,
            wic_factory: _wic_factory,
            print_control,
            doc_target,
            status_sub,
            output_stream,
            pdf_path: _pdf_path,
            pages_added: _,
        } = self;

        unsafe {
            print_control.Close().map_err(|e| {
                RemfError::new(
                    REMF_ERR_FINISH_JOB,
                    format!("ID2D1PrintControl::Close failed: {e}"),
                )
            })?;
        }

        drop(print_control);

        if let Some(sub) = status_sub {
            let status = sub.wait_for_completion(JOB_COMPLETION_TIMEOUT)?;
            drop(sub);
            drop(doc_target);

            if status.Completion == PrintDocumentPackageCompletion_Failed {
                return Err(RemfError::new(
                    REMF_ERR_FINISH_JOB,
                    format!(
                        "Print package job failed (PackageStatus HRESULT=0x{:08X})",
                        status.PackageStatus.0 as u32
                    ),
                ));
            }
            if status.Completion == PrintDocumentPackageCompletion_Canceled {
                return Err(RemfError::new(
                    REMF_ERR_FINISH_JOB,
                    "Print package job was canceled before completion",
                ));
            }
            if status.Completion != PrintDocumentPackageCompletion_Completed {
                return Err(RemfError::new(
                    REMF_ERR_FINISH_JOB,
                    format!(
                        "Print package ended with unexpected completion state {:?}",
                        status.Completion
                    ),
                ));
            }
        } else {
            drop(doc_target);
        }

        unsafe {
            let _ = output_stream.Commit(STGC_DEFAULT);
        }
        drop(output_stream);

        Ok(())
    }

    fn cancel(self) {
        let Self {
            doc_target,
            status_sub,
            print_control,
            output_stream,
            pdf_path,
            ..
        } = self;

        unsafe {
            let _ = doc_target.Cancel();
        }
        drop(print_control);
        drop(status_sub);
        drop(doc_target);
        drop(output_stream);
        let _ = std::fs::remove_file(&pdf_path);
    }
}

enum WorkerCommand {
    AddEmf {
        emf_path: PathBuf,
        reply: mpsc::Sender<Result<(), RemfError>>,
    },
    Finish {
        reply: mpsc::Sender<Result<(), RemfError>>,
    },
    Cancel,
}

pub struct PdfSession {
    tx: mpsc::Sender<WorkerCommand>,
    worker: Option<JoinHandle<()>>,
}

impl PdfSession {
    pub fn create(
        pdf_path: PathBuf,
        printer_name: Option<String>,
        raster_dpi: u32,
    ) -> Result<Self, RemfError> {
        if pdf_path.as_os_str().is_empty() {
            return Err(RemfError::new(
                REMF_ERR_INVALID_ARG,
                "Output PDF path cannot be empty",
            ));
        }

        let resolved_printer = match printer_name {
            Some(name) if !name.trim().is_empty() => name.trim().to_string(),
            _ => find_microsoft_pdf_printer()?,
        };

        let dpi = if raster_dpi == 0 {
            DEFAULT_RASTER_DPI
        } else {
            raster_dpi as f32
        };

        let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCommand>();
        let (init_tx, init_rx) = mpsc::channel::<Result<(), RemfError>>();

        let worker = thread::Builder::new()
            .name("remftopdf-d2d-worker".to_string())
            .spawn(move || {
                let _com = match ComGuard::init_mta() {
                    Ok(g) => g,
                    Err(e) => {
                        let _ = init_tx.send(Err(e));
                        return;
                    }
                };

                let mut pipeline = match PrintPipeline::new(pdf_path, resolved_printer, dpi) {
                    Ok(p) => {
                        let _ = init_tx.send(Ok(()));
                        p
                    }
                    Err(e) => {
                        let _ = init_tx.send(Err(e));
                        return;
                    }
                };

                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        WorkerCommand::AddEmf { emf_path, reply } => {
                            let res = pipeline.add_emf_file(&emf_path);
                            let _ = reply.send(res);
                        }
                        WorkerCommand::Finish { reply } => {
                            let res = pipeline.finish();
                            let _ = reply.send(res);
                            return;
                        }
                        WorkerCommand::Cancel => {
                            pipeline.cancel();
                            return;
                        }
                    }
                }

                pipeline.cancel();
            })
            .map_err(|e| {
                RemfError::new(
                    REMF_ERR_INTERNAL,
                    format!("Failed to spawn Direct2D worker thread: {e}"),
                )
            })?;

        match init_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                tx: cmd_tx,
                worker: Some(worker),
            }),
            Ok(Err(e)) => {
                let _ = worker.join();
                Err(e)
            }
            Err(_) => {
                let _ = worker.join();
                Err(RemfError::new(
                    REMF_ERR_INTERNAL,
                    "Direct2D worker thread exited unexpectedly during initialization",
                ))
            }
        }
    }

    pub fn add_emf(&self, emf_path: PathBuf) -> Result<(), RemfError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(WorkerCommand::AddEmf {
                emf_path,
                reply: reply_tx,
            })
            .map_err(|_| {
                RemfError::new(
                    REMF_ERR_INTERNAL,
                    "Direct2D worker thread is no longer running",
                )
            })?;

        reply_rx.recv().map_err(|_| {
            RemfError::new(
                REMF_ERR_INTERNAL,
                "Direct2D worker thread dropped reply while adding EMF page",
            )
        })?
    }

    pub fn finish(mut self) -> Result<(), RemfError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        let send_res = self.tx.send(WorkerCommand::Finish { reply: reply_tx });
        let result = if send_res.is_ok() {
            reply_rx.recv().unwrap_or_else(|_| {
                Err(RemfError::new(
                    REMF_ERR_INTERNAL,
                    "Direct2D worker thread terminated while finalizing PDF",
                ))
            })
        } else {
            Err(RemfError::new(
                REMF_ERR_INTERNAL,
                "Direct2D worker thread is no longer running",
            ))
        };

        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        result
    }

    pub fn cancel(mut self) {
        let _ = self.tx.send(WorkerCommand::Cancel);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for PdfSession {
    fn drop(&mut self) {
        let _ = self.tx.send(WorkerCommand::Cancel);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

pub fn convert_emf_files(
    emf_paths: &[PathBuf],
    pdf_path: PathBuf,
    printer_name: Option<String>,
    raster_dpi: u32,
) -> Result<(), RemfError> {
    if emf_paths.is_empty() {
        return Err(RemfError::new(
            REMF_ERR_NO_PAGES,
            "No EMF file paths were provided",
        ));
    }

    let session = PdfSession::create(pdf_path, printer_name, raster_dpi)?;
    for emf in emf_paths {
        if let Err(e) = session.add_emf(emf.clone()) {
            session.cancel();
            return Err(e);
        }
    }
    session.finish()
}
