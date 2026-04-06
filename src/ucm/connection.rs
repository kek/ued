use std::process::{Child, Command, Stdio};
use crate::ucm::client::UcmClient;

/// Get candidate host addresses to try for connecting to services on the host machine.
/// Covers: localhost, UCM_HOST env var, and default gateway (for VMs like Lima).
pub fn candidate_hosts() -> Vec<String> {
    let mut hosts = vec!["127.0.0.1".to_string()];

    if let Ok(host) = std::env::var("UCM_HOST") {
        if !hosts.contains(&host) {
            hosts.insert(0, host);
        }
    }

    // Try common paths for `ip` command
    for ip_cmd in &["/usr/sbin/ip", "/sbin/ip", "ip"] {
        if let Ok(output) = std::process::Command::new(ip_cmd)
            .args(["route", "show", "default"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(gw) = stdout.split_whitespace().nth(2) {
                let gw = gw.to_string();
                if !hosts.contains(&gw) {
                    hosts.push(gw);
                }
                break;
            }
        }
    }

    hosts
}

pub struct UcmConnection {
    client: UcmClient,
    child: Option<Child>,
    pub project: String,
    pub branch: String,
}

impl UcmConnection {
    /// Try to connect to an existing UCM, or spawn one.
    /// Tries localhost first, then the default gateway (for VM environments like Lima).
    pub async fn connect() -> Option<Self> {
        // Hosts to try, in order
        let hosts = candidate_hosts();

        for host in &hosts {
            let url = format!("http://{}:5858", host);
            let client = UcmClient::new(&url, "codebase");
            eprintln!("[ued] trying UCM at {}...", url);
            match client.current().await {
                Ok(current) => {
                    eprintln!("[ued] connected to UCM: project={}, branch={}", current.project, current.branch);
                    return Some(Self {
                        client,
                        child: None,
                        project: current.project,
                        branch: current.branch,
                    });
                }
                Err(e) => {
                    eprintln!("[ued] failed: {}", e);
                }
            }
        }

        // Try to spawn UCM locally
        let child = Command::new("ucm")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .ok()?;

        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        for host in &hosts {
            let url = format!("http://{}:5858", host);
            let client = UcmClient::new(&url, "codebase");
            if let Ok(current) = client.current().await {
                return Some(Self {
                    client,
                    child: Some(child),
                    project: current.project,
                    branch: current.branch,
                });
            }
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
