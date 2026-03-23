use store::Store;
use win_integration::smb;
use std::sync::Arc;
use std::time::Duration;
use tracing::{info, warn, debug};

pub struct Orchestrator {
    store: Arc<Store>,
    on_notification: Option<Box<dyn Fn(String, String) + Send + Sync>>,
}

impl Orchestrator {
    pub fn new(store: Arc<Store>) -> Self {
        Self {
            store,
            on_notification: None,
        }
    }

    pub fn with_notification(mut self, cb: impl Fn(String, String) + Send + Sync + 'static) -> Self {
        self.on_notification = Some(Box::new(cb));
        self
    }

    pub async fn run(&self) {
        info!("Starting Orchestrator background loop");

        self.evaluate_shares();

        loop {
            tokio::time::sleep(Duration::from_secs(15)).await;
            debug!("Polling reachability for all shares");
            self.evaluate_shares();
        }
    }

    pub fn evaluate_shares(&self) {
        let shares = self.store.get_shares().unwrap_or_default();

        for share in shares {
            if !share.enabled {
                continue;
            }

            let reachable = smb::check_reachable(&share.unc_path);

            if reachable {
                if let Some(dl) = share.drive_letter {
                    if !smb::is_drive_mapped(dl) {
                        info!("Share '{}' is reachable, mapping to {}:", share.name, dl);
                        match smb::map_drive(&share.unc_path, Some(dl), None, None) {
                            Ok(_) => {
                                info!("Successfully mapped share '{}'", share.name);
                                if let Some(cb) = &self.on_notification {
                                    cb("Drive Mapped".to_string(), format!("Successfully mapped share '{}' to {}:", share.name, dl));
                                }
                            }
                            Err(e) => warn!("Failed to map share '{}': {:?}", share.name, e),
                        }
                    }
                }
            } else if let Some(dl) = share.drive_letter {
                if smb::is_drive_mapped(dl) {
                    info!("Share '{}' is unreachable, unmapping {}:", share.name, dl);
                    match smb::unmap_drive(dl, true) {
                        Ok(_) => {
                            info!("Unmapped share '{}'", share.name);
                            if let Some(cb) = &self.on_notification {
                                cb("Drive Unmapped".to_string(), format!("Unmapped share '{}' ({}:)", share.name, dl));
                            }
                        }
                        Err(e) => warn!("Failed to unmap share '{}': {:?}", share.name, e),
                    }
                }
            }
        }
    }
}
