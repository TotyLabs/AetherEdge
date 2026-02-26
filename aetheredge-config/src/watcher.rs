use crate::errors::Result;
use crate::ConfigParser;
use crate::AetherEdgeConfig;
use notify::{Watcher, RecursiveMode, Result as NotifyResult};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::info;

/// Configuration file watcher for hot reloading
pub struct ConfigWatcher {
    path: PathBuf,
    tx: broadcast::Sender<Arc<AetherEdgeConfig>>,
}

impl ConfigWatcher {
    pub fn new<P: AsRef<Path>>(
        path: P,
        buffer_size: usize,
    ) -> (Self, broadcast::Receiver<Arc<AetherEdgeConfig>>) {
        let (tx, rx) = broadcast::channel(buffer_size);
        let watcher = Self {
            path: path.as_ref().to_path_buf(),
            tx,
        };
        (watcher, rx)
    }

    /// Start watching the configuration file
    pub async fn start(&self) -> Result<()> {
        let path = self.path.clone();
        let tx = self.tx.clone();

        tokio::spawn(async move {
            if let Err(e) = Self::watch_file(&path, tx).await {
                eprintln!("Config watcher error: {}", e);
            }
        });

        Ok(())
    }

    async fn watch_file(
        path: &PathBuf,
        tx: broadcast::Sender<Arc<AetherEdgeConfig>>,
    ) -> Result<()> {
        use notify::watcher;
        use std::sync::mpsc::channel;
        use std::time::Duration;

        let (notifier_tx, notifier_rx) = channel();

        let mut watcher = watcher(
            move |res: NotifyResult<notify::Event>| match res {
                Ok(event) => {
                    let _ = notifier_tx.send(event);
                }
                Err(e) => eprintln!("Watch error: {}", e),
            },
            notify::Config::default().with_poll_interval(Duration::from_secs(2)),
        )?;

        watcher.watch(path, RecursiveMode::NonRecursive)?;

        info!("Config watcher started for: {}", path.display());

        while let Ok(_event) = notifier_rx.recv() {
            tokio::time::sleep(Duration::from_millis(100)).await;

            match ConfigParser::from_yaml_file(path).await {
                Ok(config) => {
                    let _ = tx.send(Arc::new(config));
                    info!("Configuration reloaded successfully");
                }
                Err(e) => {
                    eprintln!("Failed to reload configuration: {}", e);
                }
            }
        }

        Ok(())
    }
}
