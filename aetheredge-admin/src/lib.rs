//! AetherEdge Admin API
//!
//! REST API for managing routes, backends, and modules.

pub mod server;
pub mod handlers;
pub mod errors;

pub use server::AdminServer;
pub use errors::{ApiError, Result};
