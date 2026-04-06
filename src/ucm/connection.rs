use std::process::{Child, Command, Stdio};
use crate::ucm::client::UcmClient;

pub struct UcmConnection {
    client: UcmClient,
    child: Option<Child>,
    pub project: String,
    pub branch: String,
}

impl UcmConnection {
    /// Try to connect to an existing UCM, or spawn one.
    pub async fn connect() -> Option<Self> {
        // Try default port first
        let client = UcmClient::new("http://127.0.0.1:5858", "codebase");
        if let Ok(current) = client.current().await {
            return Some(Self {
                client,
                child: None,
                project: current.project,
                branch: current.branch,
            });
        }

        // Try to spawn UCM
        let child = Command::new("ucm")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .ok()?;

        // Wait briefly for UCM to start its HTTP server
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        let client = UcmClient::new("http://127.0.0.1:5858", "codebase");
        if let Ok(current) = client.current().await {
            return Some(Self {
                client,
                child: Some(child),
                project: current.project,
                branch: current.branch,
            });
        }

        None
    }

    pub fn client(&self) -> &UcmClient {
        &self.client
    }

    pub async fn refresh_context(&mut self) {
        if let Ok(current) = self.client.current().await {
            self.project = current.project;
            self.branch = current.branch;
        }
    }
}

impl Drop for UcmConnection {
    fn drop(&mut self) {
        if let Some(ref mut child) = self.child {
            let _ = child.kill();
        }
    }
}
