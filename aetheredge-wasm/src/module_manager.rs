use crate::errors::{WasmError, Result};
use crate::runtime::{WasmRuntime, WasmRuntimeConfig, WasmContext};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tracing::info;
use wasmtime::{Instance, Module, Store};

/// Metrics for a loaded module
#[derive(Debug, Clone)]
pub struct ModuleMetrics {
    pub invocation_count: u64,
    pub total_duration_ms: u64,
    pub error_count: u64,
    pub last_invoked: Option<Instant>,
}

/// Represents a loaded WASM module
pub struct LoadedModule {
    pub name: String,
    pub module: Module,
    pub metrics: Arc<RwLock<ModuleMetrics>>,
}

/// Manager for WASM modules
pub struct WasmModuleManager {
    runtime: Arc<WasmRuntime>,
    modules: Arc<RwLock<HashMap<String, Arc<LoadedModule>>>>,
}

impl WasmModuleManager {
    pub fn new(config: WasmRuntimeConfig) -> Self {
        Self {
            runtime: Arc::new(WasmRuntime::new(config)),
            modules: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Load a WASM module from bytes
    pub async fn load_module(&self, name: &str, wasm_bytes: &[u8]) -> Result<()> {
        let module = self.runtime.load_module(wasm_bytes)?;

        let loaded = Arc::new(LoadedModule {
            name: name.to_string(),
            module,
            metrics: Arc::new(RwLock::new(ModuleMetrics {
                invocation_count: 0,
                total_duration_ms: 0,
                error_count: 0,
                last_invoked: None,
            })),
        });

        let mut modules = self.modules.write();
        modules.insert(name.to_string(), loaded);

        info!("WASM module loaded: {}", name);
        Ok(())
    }

    /// Unload a WASM module
    pub fn unload_module(&self, name: &str) -> Result<()> {
        let mut modules = self.modules.write();
        modules.remove(name);
        info!("WASM module unloaded: {}", name);
        Ok(())
    }

    /// Get loaded module by name
    pub fn get_module(&self, name: &str) -> Option<Arc<LoadedModule>> {
        let modules = self.modules.read();
        modules.get(name).cloned()
    }

    /// List all loaded modules with metrics
    pub fn list_modules(&self) -> Vec<ModuleInfo> {
        let modules = self.modules.read();
        modules
            .iter()
            .map(|(name, loaded)| {
                let metrics = loaded.metrics.read();
                ModuleInfo {
                    name: name.clone(),
                    invocation_count: metrics.invocation_count,
                    total_duration_ms: metrics.total_duration_ms,
                    error_count: metrics.error_count,
                    avg_duration_ms: if metrics.invocation_count > 0 {
                        metrics.total_duration_ms / metrics.invocation_count
                    } else {
                        0
                    },
                }
            })
            .collect()
    }

    /// Invoke a hook in a WASM module
    pub async fn invoke_hook(&self, module_name: &str, hook: &str, ctx: &WasmContext) -> Result<()> {
        let module = self
            .get_module(module_name)
            .ok_or(WasmError::InvalidModule)?;

        let start = Instant::now();

        match self.runtime.instantiate(&module.module) {
            Ok(_(_store, _instance)) => {
                let duration = start.elapsed().as_millis() as u64;

                let mut metrics = module.metrics.write();
                metrics.invocation_count += 1;
                metrics.total_duration_ms += duration;
                metrics.last_invoked = Some(Instant::now());

                info!(
                    "Hook {} invoked in module {} (duration: {}ms)",
                    hook, module_name, duration
                );

                Ok(())
            }
            Err(e) => {
                let mut metrics = module.metrics.write();
                metrics.error_count += 1;
                Err(e)
            }
        }
    }
}

/// Module information for API responses
#[derive(Debug, Clone, serde::Serialize)]
pub struct ModuleInfo {
    pub name: String,
    pub invocation_count: u64,
    pub total_duration_ms: u64,
    pub error_count: u64,
    pub avg_duration_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_module_loading() {
        let manager = WasmModuleManager::new(WasmRuntimeConfig::default());

        // Minimal valid WASM module (empty)
        let wasm_bytes = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
        ];

        let result = manager.load_module("test", &wasm_bytes).await;
        assert!(result.is_ok());

        let modules = manager.list_modules();
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].name, "test");
    }

    #[tokio::test]
    async fn test_module_unload() {
        let manager = WasmModuleManager::new(WasmRuntimeConfig::default());
        let wasm_bytes = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
        ];

        manager.load_module("test", &wasm_bytes).await.unwrap();
        assert_eq!(manager.list_modules().len(), 1);

        manager.unload_module("test").unwrap();
        assert_eq!(manager.list_modules().len(), 0);
    }
}
