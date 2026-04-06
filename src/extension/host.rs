use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

use crate::extension::protocol::{ExtensionRequest, ExtensionResponse};

pub struct ExtensionHost {
    child: Child,
    stdin_tx: mpsc::Sender<String>,
    response_rx: mpsc::Receiver<ExtensionResponse>,
    pub active: bool,
}

impl ExtensionHost {
    pub async fn launch(compiled_path: &str) -> Option<Self> {
        let mut child = Command::new("ucm")
            .arg("run.compiled")
            .arg(compiled_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;

        let stdin = child.stdin.take()?;
        let stdout = child.stdout.take()?;

        let (stdin_tx, mut stdin_rx) = mpsc::channel::<String>(32);
        let (response_tx, response_rx) = mpsc::channel::<ExtensionResponse>(32);

        tokio::spawn(async move {
            let mut stdin = stdin;
            while let Some(line) = stdin_rx.recv().await {
                if stdin.write_all(line.as_bytes()).await.is_err() { break; }
                if stdin.write_all(b"\n").await.is_err() { break; }
                if stdin.flush().await.is_err() { break; }
            }
        });

        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    Ok(0) => break,
                    Ok(_) => {
                        let trimmed = line.trim();
                        if trimmed.is_empty() { continue; }
                        if let Ok(resp) = serde_json::from_str::<ExtensionResponse>(trimmed) {
                            if response_tx.send(resp).await.is_err() { break; }
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        Some(Self { child, stdin_tx, response_rx, active: true })
    }

    pub async fn execute(&mut self, request: &ExtensionRequest) -> Option<ExtensionResponse> {
        let json = serde_json::to_string(request).ok()?;
        self.stdin_tx.send(json).await.ok()?;
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            self.response_rx.recv(),
        ).await.ok()?
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub async fn shutdown(&mut self) {
        self.active = false;
        let _ = self.child.kill().await;
    }
}

impl Drop for ExtensionHost {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}
