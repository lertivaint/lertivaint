//! Serialize bridge unit tests that mutate process environment.

#[cfg(test)]
use std::sync::Mutex;

#[cfg(test)]
pub static BRIDGE_ENV_LOCK: Mutex<()> = Mutex::new(());
