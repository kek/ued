use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct ExtensionRequest {
    pub command: String,
    pub source: String,
    pub selection_start: usize,
    pub selection_end: usize,
    pub node_kind: String,
    pub node_text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum ExtensionResponse {
    #[serde(rename = "replace")]
    Replace { source: String },
    #[serde(rename = "message")]
    Message { text: String },
    #[serde(rename = "error")]
    Error { message: String },
    #[serde(rename = "noop")]
    Noop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionInfo {
    pub name: String,
    pub description: String,
}
