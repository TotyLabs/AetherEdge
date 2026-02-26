use tracing_subscriber::{fmt, prelude::*, EnvFilter};

pub fn setup_logging() {
    tracing_subscriber::registry()
        .with(fmt::layer().with_writer(std::io::stdout))
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("aetheredge=info")),
        )
        .init();
}
