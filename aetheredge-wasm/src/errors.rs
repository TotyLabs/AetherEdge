use thiserror::Error;

#[derive(Error, Debug)]
pub enum WasmError {
    #[error("Module loading failed: {0}")]
    LoadFailed(String),

    #[error("Module instantiation failed: {0}")]
    InstantiationFailed(String),

    #[error("Hook invocation failed: {0}")]
    InvocationFailed(String),

    #[error("Module execution timeout")]
    Timeout,

    #[error("Memory limit exceeded")]
    MemoryLimitExceeded,

    #[error("Invalid module")]
    InvalidModule,
}

pub type Result<T> = std::result::Result<T, WasmError>;
