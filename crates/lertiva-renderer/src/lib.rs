//! Renderer process message handling (mock paint; optional CEF dlopen spike).

mod engine;
mod find_in_page;
mod osr_view;
mod zoom;

pub use engine::{global_engine, navigate_with_global, paint_tick_with_global, NavigateOutcome};
pub use find_in_page::{document_search_text, find_in_page_tab, FindInPageOutcome};
pub use zoom::{apply_tab_zoom, set_tab_zoom_factor, tab_zoom_factor};

use lertiva_core::ipc_codec::{decode_json, encode_json};
use lertiva_core::process_model::SiteKey;
use lertiva_core::{BrowserError, IpcEnvelope, IpcPayload, ProcessRole};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::sync::{LazyLock, Mutex};

static TAB_URLS: LazyLock<Mutex<HashMap<u32, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static TAB_TITLES: LazyLock<Mutex<HashMap<u32, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn remember_tab_url(tab_id: u32, url: &str) -> Result<(), BrowserError> {
    let mut guard = TAB_URLS.lock().map_err(|_| BrowserError::Codec {
        message: "tab url lock".into(),
    })?;
    guard.insert(tab_id, url.to_string());
    Ok(())
}

fn tab_url(tab_id: u32) -> Result<String, BrowserError> {
    let guard = TAB_URLS.lock().map_err(|_| BrowserError::Codec {
        message: "tab url lock".into(),
    })?;
    guard
        .get(&tab_id)
        .cloned()
        .ok_or_else(|| BrowserError::Codec {
            message: format!("unknown tab_id {tab_id} for paint tick"),
        })
}

fn handle_osr_input(
    tab_id: u32,
    kind: &str,
    x_permille: u16,
    y_permille: u16,
    key: Option<&str>,
) -> Result<IpcEnvelope, BrowserError> {
    let backend = global_engine().name();
    let echo = match key {
        Some(k) => format!("{kind}:{k}"),
        None => format!("{kind}@{x_permille},{y_permille}"),
    };
    let tab_url = tab_url(tab_id).ok();
    let (accepted, echo) = dispatch_osr_input(
        backend,
        kind,
        x_permille,
        y_permille,
        key,
        echo,
        tab_url.as_deref(),
    );
    Ok(IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Renderer,
        payload: IpcPayload::InputAck {
            tab_id,
            accepted,
            echo: Some(echo),
        },
    })
}

fn dispatch_osr_input(
    backend: &str,
    kind: &str,
    x_permille: u16,
    y_permille: u16,
    key: Option<&str>,
    mut echo: String,
    tab_url: Option<&str>,
) -> (bool, String) {
    #[cfg(feature = "cef-embed")]
    if backend == "cef-embed-osr" {
        let try_send = |echo: &mut String| -> (bool, String) {
            match lertiva_cef_shim::send_osr_input(
                kind,
                i32::from(x_permille),
                i32::from(y_permille),
                key,
            ) {
                Ok(()) => (true, echo.clone()),
                Err(e) => {
                    let detail = format!("shim_reject:{e}");
                    eprintln!("[lertiva-renderer] osr input {detail}");
                    echo.push('|');
                    echo.push_str(&detail);
                    (false, echo.clone())
                }
            }
        };
        let (accepted, out) = try_send(&mut echo);
        if accepted {
            return (true, out);
        }
        if out.contains("no live browser host") {
            if let Some(url) = tab_url {
                if let Ok(parsed) = lertiva_net::parse_url(url) {
                    let _ = navigate_with_global(&parsed);
                    return try_send(&mut echo);
                }
            }
        }
        return (false, out);
    }
    engine::message_loop_tick(backend);
    (true, echo)
}

fn commit_tab_paint(
    tab_id: u32,
    url: &str,
    tick_only: bool,
) -> Result<Vec<IpcEnvelope>, BrowserError> {
    let parsed = lertiva_net::parse_url(url).map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })?;
    let site = SiteKey::from_host(&parsed.host);
    let renderer_id = site.0.len() as u32 % 10_000 + 1;
    let mut paint = if tick_only {
        paint_tick_with_global(&parsed)
    } else {
        navigate_with_global(&parsed)
    };
    apply_tab_zoom(&mut paint, tab_id);
    let committed_zoom = tab_zoom_factor(tab_id);
    let mut osr_full_fd_sent = false;
    let osr_accelerated_fd = paint.osr_shim_accelerated_fd;
    if let Some(accel_fd) = osr_accelerated_fd {
        if lertiva_core::osr_dmabuf::cef_accelerated_paint_live_enabled() {
            let _ = lertiva_core::osr_dmabuf::validate_drm_prime_fd(accel_fd);
            lertiva_core::osr_dmabuf::record_cef_accelerated_paint_live_tick(tab_id);
        }
        if lertiva_core::osr_fd::enabled()
            && lertiva_core::osr_fd_memfd::cef_fd_prime_scm_enabled()
            && lertiva_core::osr_dmabuf::cef_real_dmabuf_fd_enabled()
        {
            osr_full_fd_sent = lertiva_core::osr_fd_memfd::send_cef_prime_fd(
                tab_id,
                paint.frame_width,
                paint.frame_height,
                accel_fd,
            )
            .is_ok();
            if osr_full_fd_sent && lertiva_core::osr_dmabuf::cef_scm_wgpu_e2e_active() {
                lertiva_core::osr_dmabuf::record_cef_scm_wgpu_e2e_hop("renderer_shim_fd_scm_sent");
            }
        } else if lertiva_core::osr_fd::enabled() && lertiva_core::osr_fd_memfd::prime_scm_enabled()
        {
            osr_full_fd_sent = lertiva_core::osr_fd_memfd::send_raw_bgra_fd(
                tab_id,
                paint.frame_width,
                paint.frame_height,
                accel_fd,
            )
            .is_ok();
        }
        lertiva_core::osr_dmabuf::close_fd(accel_fd);
    }
    let mut frame_width = paint.frame_width;
    let mut frame_height = paint.frame_height;
    let osr_full_shm_path = if let Some(ref bgra) = paint.osr_full_bgra {
        if lertiva_core::osr_fd::enabled() && !osr_full_fd_sent {
            osr_full_fd_sent = lertiva_core::osr_fd::send_frame(
                tab_id,
                paint.frame_width,
                paint.frame_height,
                bgra,
            )
            .is_ok();
        }
        if !lertiva_core::osr_shm::enabled() {
            None
        } else {
            match lertiva_core::osr_shm::write_bgra(
                tab_id,
                paint.frame_width,
                paint.frame_height,
                bgra,
            ) {
                Ok((p, w, h)) => {
                    frame_width = w;
                    frame_height = h;
                    Some(p)
                }
                Err(e) => {
                    eprintln!("[explorer-renderer] osr shm write failed tab={tab_id}: {e}");
                    None
                }
            }
        }
    } else {
        None
    };
    let osr_full_shm_path = if let Some(path) = osr_full_shm_path {
        Some(path)
    } else {
        lertiva_core::osr_shm::try_read_lvos_tab(tab_id).map(|(path, w, h)| {
            frame_width = w;
            frame_height = h;
            path
        })
    };
    // Always ship downscaled preview over IPC — full frame uses shm/fd; UI must not wait on multi‑MB read.
    let osr_preview_bgra_base64 = paint.osr.preview_bgra_base64.clone();
    let osr_byte_len = if osr_full_shm_path.is_some() {
        u64::from(frame_width)
            .saturating_mul(u64::from(frame_height))
            .saturating_mul(4)
    } else {
        paint.osr.byte_len
    };
    let osr_dma_buf_hint = if lertiva_core::osr_dmabuf::enabled()
        && (osr_full_fd_sent || osr_full_shm_path.is_some())
    {
        Some(lertiva_core::osr_dmabuf::handle_hint(
            frame_width,
            frame_height,
        ))
    } else {
        None
    };
    let shim_accel =
        osr_accelerated_fd.is_some() || lertiva_core::osr_dmabuf::cef_accelerated_shim_enabled();
    let osr_cef_accelerated_stub = osr_dma_buf_hint.is_some()
        && (lertiva_core::osr_dmabuf::cef_accelerated_fd_stand_in_enabled() || shim_accel);
    let osr_pixel_format =
        if lertiva_core::osr_dmabuf::cef_real_dmabuf_fd_enabled() && osr_dma_buf_hint.is_some() {
            lertiva_core::osr_dmabuf::CEF_REAL_DMABUF_PIXEL_FORMAT.into()
        } else if lertiva_core::osr_dmabuf::cef_accelerated_dumb_fd_enabled()
            && osr_dma_buf_hint.is_some()
        {
            lertiva_core::osr_dmabuf::CEF_ACCELERATED_DUMB_PIXEL_FORMAT.into()
        } else if shim_accel && osr_accelerated_fd.is_some() {
            lertiva_core::osr_dmabuf::CEF_ACCELERATED_SHIM_PIXEL_FORMAT.into()
        } else if osr_cef_accelerated_stub {
            lertiva_core::osr_dmabuf::CEF_ACCELERATED_PIXEL_FORMAT.into()
        } else {
            paint.osr.pixel_format.clone()
        };
    {
        let mut titles = TAB_TITLES.lock().map_err(|_| BrowserError::Codec {
            message: "tab title lock".into(),
        })?;
        titles.insert(tab_id, paint.title.clone());
    }
    let (osr_view_width_dip, osr_view_height_dip, osr_device_scale) =
        crate::osr_view::last_osr_view().unwrap_or_else(|| {
            let (w, h, s) = lertiva_core::osr_shm::view_dims_from_env();
            (w, h, s)
        });
    Ok(vec![IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Renderer,
        payload: IpcPayload::NavigationCommitted {
            tab_id,
            url: url.to_string(),
            title: paint.title,
            renderer_id,
            paint_backend: paint.paint_backend,
            cef_api_hash: paint.cef_api_hash,
            frame_width,
            frame_height,
            osr_pixel_format,
            osr_byte_len,
            osr_checksum_hex: paint.osr.checksum_hex.clone(),
            osr_preview_width: paint.osr.preview_width,
            osr_preview_height: paint.osr.preview_height,
            osr_preview_bgra_base64,
            osr_full_shm_path,
            osr_full_fd_sent,
            osr_dma_buf_hint,
            osr_cef_accelerated_stub,
            osr_accelerated_fd,
            zoom_factor: committed_zoom,
            osr_view_width_dip,
            osr_view_height_dip,
            osr_device_scale,
        },
    }])
}

const PAINT_TICK_SKIP_BACKEND: &str = "paint-tick:skipped-unknown-tab";

fn paint_tick_skipped_envelope(tab_id: u32) -> IpcEnvelope {
    IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Renderer,
        payload: IpcPayload::NavigationCommitted {
            tab_id,
            url: String::new(),
            title: String::new(),
            renderer_id: 0,
            paint_backend: PAINT_TICK_SKIP_BACKEND.into(),
            cef_api_hash: None,
            frame_width: 0,
            frame_height: 0,
            osr_pixel_format: "bgra8".into(),
            osr_byte_len: 0,
            osr_checksum_hex: "skipped".into(),
            osr_preview_width: 0,
            osr_preview_height: 0,
            osr_preview_bgra_base64: String::new(),
            osr_full_shm_path: None,
            osr_full_fd_sent: false,
            osr_dma_buf_hint: None,
            osr_cef_accelerated_stub: false,
            osr_accelerated_fd: None,
            zoom_factor: 1.0,
            osr_view_width_dip: 0,
            osr_view_height_dip: 0,
            osr_device_scale: 0.0,
        },
    }
}

/// Handle one inbound envelope; returns outbound replies (0..n).
pub fn handle_envelope(envelope: &IpcEnvelope) -> Result<Vec<IpcEnvelope>, BrowserError> {
    envelope.validate_version()?;
    let mut out = Vec::new();
    match &envelope.payload {
        IpcPayload::Ping { nonce } => out.push(IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Renderer,
            payload: IpcPayload::Pong { nonce: *nonce },
        }),
        IpcPayload::Navigate {
            tab_id,
            url,
            view_width_dip,
            view_height_dip,
            device_scale,
        } => {
            osr_view::remember_osr_view(*view_width_dip, *view_height_dip, *device_scale);
            osr_view::apply_to_cef_shim_if_embedded();
            remember_tab_url(*tab_id, url)?;
            out.extend(commit_tab_paint(*tab_id, url, false)?);
        }
        IpcPayload::PaintTick {
            tab_id,
            view_width_dip,
            view_height_dip,
            device_scale,
        } => {
            osr_view::remember_osr_view(*view_width_dip, *view_height_dip, *device_scale);
            osr_view::apply_to_cef_shim_if_embedded();
            let url = match tab_url(*tab_id) {
                Ok(u) => u,
                Err(_) => {
                    out.push(paint_tick_skipped_envelope(*tab_id));
                    return Ok(out);
                }
            };
            out.extend(commit_tab_paint(*tab_id, &url, true)?);
        }
        IpcPayload::OsrInput {
            tab_id,
            kind,
            x_permille,
            y_permille,
            key,
        } => {
            out.push(handle_osr_input(
                *tab_id,
                kind,
                *x_permille,
                *y_permille,
                key.as_deref(),
            )?);
        }
        IpcPayload::SetZoomLevel {
            tab_id,
            zoom_factor,
        } => {
            let applied = set_tab_zoom_factor(*tab_id, *zoom_factor);
            out.push(IpcEnvelope {
                version: IpcEnvelope::PROTOCOL_VERSION,
                from: ProcessRole::Renderer,
                payload: IpcPayload::ZoomLevelAck {
                    tab_id: *tab_id,
                    zoom_factor: applied,
                    applied: true,
                },
            });
        }
        IpcPayload::FindInPage {
            tab_id,
            query,
            forward,
            match_case,
        } => {
            let url = tab_url(*tab_id)?;
            let title = TAB_TITLES
                .lock()
                .map_err(|_| BrowserError::Codec {
                    message: "tab title lock".into(),
                })?
                .get(tab_id)
                .cloned()
                .unwrap_or_else(|| url.clone());
            let outcome = find_in_page_tab(*tab_id, &url, &title, query, *forward, *match_case);
            out.push(IpcEnvelope {
                version: IpcEnvelope::PROTOCOL_VERSION,
                from: ProcessRole::Renderer,
                payload: IpcPayload::FindInPageResult {
                    tab_id: *tab_id,
                    query: outcome.query,
                    match_count: outcome.match_count,
                    active_match: outcome.active_match,
                    final_update: true,
                },
            });
        }
        IpcPayload::Shutdown => {}
        _ => {}
    }
    Ok(out)
}

/// Newline-delimited JSON IPC loop on stdin/stdout (blocking).
pub fn run_stdio_loop<R, W>(reader: R, mut writer: W) -> Result<(), BrowserError>
where
    R: BufRead,
    W: Write,
{
    for line in reader.lines() {
        let line = line.map_err(|e| BrowserError::Codec {
            message: e.to_string(),
        })?;
        if line.trim().is_empty() {
            continue;
        }
        let inbound = decode_json(line.as_bytes())?;
        if matches!(inbound.payload, IpcPayload::Shutdown) {
            break;
        }
        for reply in handle_envelope(&inbound)? {
            let bytes = encode_json(&reply)?;
            writer.write_all(&bytes).map_err(|e| BrowserError::Codec {
                message: e.to_string(),
            })?;
            writer.write_all(b"\n").map_err(|e| BrowserError::Codec {
                message: e.to_string(),
            })?;
            writer.flush().ok();
        }
    }
    Ok(())
}

/// Entry used by the `explorer-renderer` binary.
pub fn run_main() -> Result<(), BrowserError> {
    lertiva_core::osr_shm::apply_product_osr_shm_env_if_unset();
    if let Err(e) = lertiva_core::macos_seatbelt::try_apply_macos_renderer_seatbelt() {
        eprintln!("explorer-renderer: macos seatbelt skipped: {e}");
    }
    if let Err(e) = lertiva_core::linux_seccomp::try_apply_linux_renderer_seccomp() {
        eprintln!("explorer-renderer: linux seccomp skipped: {e}");
    }
    if let Err(e) = lertiva_core::windows_sandbox::try_apply_windows_renderer_job_object() {
        eprintln!("explorer-renderer: windows job object skipped: {e}");
    }
    #[cfg(feature = "cef-embed")]
    {
        if let Err(e) = lertiva_cef_shim::cef_subprocess_early_exit_if_needed() {
            eprintln!("explorer-renderer: cef subprocess probe: {e}");
        }
    }
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    run_stdio_loop(BufReader::new(stdin.lock()), stdout.lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lertiva_core::IpcEnvelope;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn b3_production_smoke_fixture_urls() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let raw = include_str!("../../../testdata/cef/production-smoke-urls.json");
        let fixtures: serde_json::Value =
            serde_json::from_str(raw).expect("production-smoke-urls.json");
        let urls = fixtures["urls"].as_array().expect("urls array");
        for entry in urls {
            let url = entry.as_str().expect("url string");
            let navigable = if url == "about:blank" {
                "https://example.com/".to_string()
            } else {
                url.to_string()
            };
            let msg = IpcEnvelope {
                version: IpcEnvelope::PROTOCOL_VERSION,
                from: ProcessRole::Browser,
                payload: IpcPayload::Navigate {
                    tab_id: 42,
                    url: navigable,
                    view_width_dip: 0,
                    view_height_dip: 0,
                    device_scale: 0.0,
                },
            };
            let replies = handle_envelope(&msg).unwrap();
            assert_eq!(replies.len(), 1);
            let IpcPayload::NavigationCommitted { tab_id, .. } = &replies[0].payload else {
                panic!("expected navigation_committed for {url}");
            };
            assert_eq!(*tab_id, 42);
        }
    }

    #[test]
    fn product_newtab_skips_cef_paint() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PAINT_BACKEND", "cef-embed");
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 3,
                url: "https://newtab.lertivaint/".into(),
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&msg).unwrap();
        let IpcPayload::NavigationCommitted {
            paint_backend,
            frame_width,
            osr_preview_width,
            ..
        } = &replies[0].payload
        else {
            panic!("expected navigation_committed");
        };
        assert_eq!(paint_backend, "shell-ntp:cef-skipped");
        assert_eq!(*frame_width, 0);
        assert_eq!(*osr_preview_width, 0);
    }

    #[test]
    fn navigate_returns_committed() {
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 1,
                url: "https://example.com/".into(),
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&msg).unwrap();
        assert_eq!(replies.len(), 1);
        let IpcPayload::NavigationCommitted {
            tab_id,
            paint_backend,
            cef_api_hash,
            ..
        } = &replies[0].payload
        else {
            panic!("expected navigation_committed");
        };
        assert_eq!(*tab_id, 1);
        assert!(
            paint_backend.contains("mock")
                || paint_backend.starts_with("cef-embed-error:")
                || paint_backend.eq("cef-embed"),
            "paint_backend={paint_backend}"
        );
        assert!(cef_api_hash.is_none());
    }

    #[test]
    fn dmabuf_hint_when_enabled_and_full_frame() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PAINT_BACKEND", "mock");
        std::env::remove_var("LERTIVAINT_CEF_ACCELERATED_FD");
        std::env::set_var("LERTIVAINT_OSR_DMABUF", "1");
        std::env::set_var("LERTIVAINT_OSR_SHM", "1");
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 9,
                url: "https://example.com/".into(),
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&msg).unwrap();
        let IpcPayload::NavigationCommitted {
            osr_dma_buf_hint,
            osr_full_shm_path,
            ..
        } = &replies[0].payload
        else {
            panic!("expected navigation_committed");
        };
        assert!(osr_full_shm_path.is_some());
        let IpcPayload::NavigationCommitted {
            osr_preview_bgra_base64,
            ..
        } = &replies[0].payload
        else {
            panic!("expected navigation_committed");
        };
        assert!(
            !osr_preview_bgra_base64.is_empty(),
            "preview base64 must accompany shm full frame"
        );
        assert!(osr_dma_buf_hint
            .as_deref()
            .is_some_and(|h| h.contains("dmabuf:abgr8888")));
        std::env::remove_var("LERTIVAINT_OSR_DMABUF");
        std::env::remove_var("LERTIVAINT_OSR_SHM");
    }

    #[test]
    fn cef_accelerated_stub_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PAINT_BACKEND", "mock");
        std::env::set_var("LERTIVAINT_OSR_DMABUF", "1");
        std::env::set_var("LERTIVAINT_OSR_SHM", "1");
        std::env::set_var("LERTIVAINT_CEF_ACCELERATED_FD", "1");
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 3,
                url: "https://example.com/".into(),
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&msg).unwrap();
        let IpcPayload::NavigationCommitted {
            osr_cef_accelerated_stub,
            osr_pixel_format,
            osr_dma_buf_hint,
            ..
        } = &replies[0].payload
        else {
            panic!("expected navigation_committed");
        };
        assert!(*osr_cef_accelerated_stub);
        assert_eq!(
            osr_pixel_format.as_str(),
            lertiva_core::osr_dmabuf::CEF_ACCELERATED_PIXEL_FORMAT
        );
        assert!(osr_dma_buf_hint
            .as_deref()
            .is_some_and(|h| h.contains("cef_accel=stub")));
        std::env::remove_var("LERTIVAINT_OSR_DMABUF");
        std::env::remove_var("LERTIVAINT_OSR_SHM");
        std::env::remove_var("LERTIVAINT_CEF_ACCELERATED_FD");
    }

    #[test]
    fn ud15_osr_input_accepts_when_cef_embed_shim_missing() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::remove_var("LERTIVAINT_PAINT_BACKEND");
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::OsrInput {
                tab_id: 9,
                kind: "key_down".into(),
                x_permille: 0,
                y_permille: 0,
                key: Some("Enter".into()),
            },
        };
        let replies = handle_envelope(&msg).unwrap();
        let IpcPayload::InputAck { accepted, echo, .. } = &replies[0].payload else {
            panic!("expected input_ack");
        };
        assert!(*accepted, "echo={echo:?}");
        assert!(echo.as_deref().is_some_and(|s| s.contains("Enter")));
    }

    #[test]
    fn ud15_osr_input_returns_ack() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PAINT_BACKEND", "mock");
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::OsrInput {
                tab_id: 5,
                kind: "pointer_down".into(),
                x_permille: 500,
                y_permille: 250,
                key: None,
            },
        };
        let replies = handle_envelope(&msg).unwrap();
        assert_eq!(replies.len(), 1);
        let IpcPayload::InputAck {
            tab_id,
            accepted,
            echo,
        } = &replies[0].payload
        else {
            panic!("expected input_ack");
        };
        assert_eq!(*tab_id, 5);
        assert!(accepted);
        assert!(echo.as_deref().is_some_and(|s| s.contains("pointer_down")));
        std::env::remove_var("LERTIVAINT_PAINT_BACKEND");
    }

    #[test]
    fn cef_embed_message_loop_tick_no_panic() {
        engine::message_loop_tick("cef-embed:unit-test");
    }

    #[test]
    fn cpf1_motor_r4_multi_tab_nav_committed() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PAINT_BACKEND", "mock");
        std::env::set_var("LERTIVAINT_OSR_SHM", "1");
        let tmp =
            std::env::temp_dir().join(format!("lertivaint-cpf1-motor-r4-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        std::env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.display().to_string());
        for (tab_id, url) in [
            (1u32, "https://example.com/"),
            (2, "https://httpbin.org/html"),
        ] {
            let msg = IpcEnvelope {
                version: IpcEnvelope::PROTOCOL_VERSION,
                from: ProcessRole::Browser,
                payload: IpcPayload::Navigate {
                    tab_id,
                    url: url.into(),
                    view_width_dip: 1280,
                    view_height_dip: 720,
                    device_scale: 2.0,
                },
            };
            let replies = handle_envelope(&msg).expect("navigate");
            assert_eq!(replies.len(), 1);
            let IpcPayload::NavigationCommitted {
                tab_id: got,
                url: got_url,
                ..
            } = &replies[0].payload
            else {
                panic!("expected navigation_committed");
            };
            assert_eq!(*got, tab_id);
            assert_eq!(got_url.as_str(), url);
            let lvos = lertiva_core::osr_shm::try_read_lvos_tab(tab_id)
                .unwrap_or_else(|| panic!("lvos tab {tab_id}"));
            assert!(
                lvos.0.contains(&format!("lertivaint-osr-{tab_id}.bgra")),
                "lvos path for tab {tab_id}"
            );
        }
        std::env::remove_var("LERTIVAINT_PAINT_BACKEND");
        std::env::remove_var("LERTIVAINT_OSR_SHM");
        std::env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        let _ = std::fs::remove_dir_all(tmp);
    }

    #[test]
    fn b3_paint_tick_uses_paint_tick_backend() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PAINT_BACKEND", "mock");
        let nav = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 99,
                url: "https://example.com/".into(),
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        handle_envelope(&nav).unwrap();
        let tick = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::PaintTick {
                tab_id: 99,
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&tick).unwrap();
        let IpcPayload::NavigationCommitted { paint_backend, .. } = &replies[0].payload else {
            panic!("expected commit");
        };
        assert!(
            paint_backend.contains("paint-tick"),
            "backend={paint_backend}"
        );
        std::env::remove_var("LERTIVAINT_PAINT_BACKEND");
    }

    #[test]
    fn paint_tick_unknown_tab_returns_skip_not_error() {
        let tick = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::PaintTick {
                tab_id: 77,
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&tick).unwrap();
        assert_eq!(replies.len(), 1);
        let IpcPayload::NavigationCommitted { paint_backend, .. } = &replies[0].payload else {
            panic!("expected navigation_committed");
        };
        assert!(paint_backend.contains("skipped"));
    }

    #[test]
    fn ud14_paint_tick_recommits_after_navigate() {
        let nav = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 11,
                url: "https://example.com/".into(),
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        handle_envelope(&nav).unwrap();
        let tick = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::PaintTick {
                tab_id: 11,
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&tick).unwrap();
        assert_eq!(replies.len(), 1);
        let IpcPayload::NavigationCommitted { tab_id, .. } = &replies[0].payload else {
            panic!("expected navigation_committed");
        };
        assert_eq!(*tab_id, 11);
    }

    #[test]
    fn paint_tick_backfills_osr_full_shm_path_from_lvos() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_OSR_SHM", "1");
        std::env::set_var("LERTIVAINT_PAINT_BACKEND", "mock");
        let tmp =
            std::env::temp_dir().join(format!("lertivaint-renderer-lvos-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        std::env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.display().to_string());
        let nav = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 12,
                url: "https://example.com/".into(),
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let nav_replies = handle_envelope(&nav).unwrap();
        let IpcPayload::NavigationCommitted {
            osr_full_shm_path: nav_path,
            ..
        } = &nav_replies[0].payload
        else {
            panic!("expected navigation_committed");
        };
        assert!(nav_path.is_some(), "nav must write LVOS");
        let tick = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::PaintTick {
                tab_id: 12,
                view_width_dip: 0,
                view_height_dip: 0,
                device_scale: 0.0,
            },
        };
        let replies = handle_envelope(&tick).unwrap();
        let IpcPayload::NavigationCommitted {
            osr_full_shm_path, ..
        } = &replies[0].payload
        else {
            panic!("expected navigation_committed");
        };
        assert!(
            osr_full_shm_path.is_some(),
            "paint_tick must backfill osr_full_shm_path from disk LVOS"
        );
        std::env::remove_var("LERTIVAINT_OSR_SHM");
        std::env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        std::env::remove_var("LERTIVAINT_PAINT_BACKEND");
        let _ = std::fs::remove_dir_all(tmp);
    }
}
