//! AetherEdge WASM Module Runtime
//!
//! Safe execution of custom logic in WebAssembly sandboxes.

pub mod module_manager;
pub mod runtime;
pub mod errors;

pub use module_manager::WasmModuleManager;
pub use runtime::WasmRuntime;
pub use errors::{WasmError, Result};
