//! Serializes tests that mutate process environment variables.

#![cfg(test)]

use std::sync::Mutex;

pub static ENV_LOCK: Mutex<()> = Mutex::new(());
