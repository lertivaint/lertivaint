//! Serialize STS-related tests that mutate process environment.

#[cfg(test)]
use std::sync::Mutex;

#[cfg(test)]
pub static STS_ENV_LOCK: Mutex<()> = Mutex::new(());
