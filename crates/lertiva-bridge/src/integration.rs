//! Integration dispatch through capability registry.

use crate::capability::{BridgeCapability, CapabilityRegistry};
use crate::protocol::{parse_lertiva_url, LertivaUrl};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LertivaRequest {
    pub url: LertivaUrl,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LertivaResponse {
    pub capability: BridgeCapability,
    pub title: String,
    /// JSON preview payload for chrome UI / IPC (stub until product backends).
    pub preview_json: String,
}

pub trait LertivaIntegration: Send + Sync {
    fn capability(&self) -> BridgeCapability;
    fn handle(&self, req: &LertivaRequest) -> Result<LertivaResponse, IntegrationError>;
}

pub struct IntegrationHub {
    registry: CapabilityRegistry,
    handlers: HashMap<BridgeCapability, Box<dyn LertivaIntegration>>,
}

impl Default for IntegrationHub {
    fn default() -> Self {
        Self {
            registry: CapabilityRegistry::new(),
            handlers: HashMap::new(),
        }
    }
}

impl std::fmt::Debug for IntegrationHub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IntegrationHub")
            .field("capabilities", &self.registry.list())
            .field("handler_count", &self.handlers.len())
            .finish()
    }
}

impl IntegrationHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn registry_mut(&mut self) -> &mut CapabilityRegistry {
        &mut self.registry
    }

    pub fn register(&mut self, handler: Box<dyn LertivaIntegration>) {
        let cap = handler.capability();
        self.registry.enable(cap);
        self.handlers.insert(cap, handler);
    }

    pub fn dispatch_str(&self, raw: &str) -> Result<LertivaResponse, IntegrationError> {
        let url = parse_lertiva_url(raw)?;
        self.dispatch(&LertivaRequest { url })
    }

    pub fn registered_handler_count(&self) -> usize {
        self.handlers.len()
    }

    pub fn dispatch(&self, req: &LertivaRequest) -> Result<LertivaResponse, IntegrationError> {
        let cap = req.url.product;
        if !self.registry.is_enabled(cap) {
            return Err(IntegrationError::CapabilityDisabled(cap));
        }
        let handler = self
            .handlers
            .get(&cap)
            .ok_or(IntegrationError::NoHandler(cap))?;
        handler.handle(req)
    }
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum IntegrationError {
    #[error(transparent)]
    Parse(#[from] crate::protocol::LertivaParseError),
    #[error("capability not enabled: {0:?}")]
    CapabilityDisabled(BridgeCapability),
    #[error("no handler for capability: {0:?}")]
    NoHandler(BridgeCapability),
    #[error("integration failed: {message}")]
    Failed { message: String },
}
