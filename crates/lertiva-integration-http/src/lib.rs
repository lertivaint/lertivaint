//! HTTP handlers for Zip / Arc / Page production APIs (`docs/PRODUCTION_SERVICES.md`).

pub mod guard;
pub mod routes;
pub mod server;

pub use server::{serve, ServerConfig};
