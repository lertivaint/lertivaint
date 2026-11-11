//! Browser-side bridge to renderer subprocess and future Lertiva products.

mod capability;
mod cef;
mod host;
mod transport;

pub use capability::{BridgeCapability, CapabilityRegistry};
pub use cef::{detect_cef_installation, CefInstallStatus};
pub use host::{RendererHost, RendererHostConfig};
pub use transport::{read_frame, write_frame};
