//! Browser-side listener for renderer memfd OSR frames.

use std::collections::HashMap;
use std::io;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

struct Inner {
    paths: HashMap<u32, String>,
}

/// Background thread accepts memfd frames and materializes to shm paths for Tauri.
pub struct OsrFdGateway {
    inner: Arc<Mutex<Inner>>,
    #[allow(dead_code)]
    thread: JoinHandle<()>,
    pub socket_path: PathBuf,
}

impl OsrFdGateway {
    pub fn try_start() -> io::Result<Option<Self>> {
        if !lertiva_core::osr_fd::enabled() {
            return Ok(None);
        }
        let socket_path = lertiva_core::osr_fd::socket_path();
        let listener = lertiva_core::osr_fd::bind_listener(&socket_path)?;
        let inner = Arc::new(Mutex::new(Inner {
            paths: HashMap::new(),
        }));
        let worker = {
            let inner = Arc::clone(&inner);
            thread::spawn(move || accept_loop(listener, inner))
        };
        Ok(Some(Self {
            inner,
            thread: worker,
            socket_path,
        }))
    }

    pub fn take_path_for_tab(&self, tab_id: u32) -> Option<String> {
        for _ in 0..20 {
            if let Ok(mut g) = self.inner.lock() {
                if let Some(p) = g.paths.remove(&tab_id) {
                    return Some(p);
                }
            }
            thread::sleep(Duration::from_millis(25));
        }
        None
    }
}

fn accept_loop(listener: UnixListener, inner: Arc<Mutex<Inner>>) {
    loop {
        match lertiva_core::osr_fd::accept_materialize(&listener) {
            Ok((tab_id, path)) => {
                if let Ok(mut g) = inner.lock() {
                    g.paths.insert(tab_id, path);
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => thread::sleep(Duration::from_millis(50)),
        }
    }
}
