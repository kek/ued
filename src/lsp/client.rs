use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use tokio::io::BufReader;
use tokio::net::TcpStream;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::{mpsc, Mutex};
use lsp_types::*;
use crate::lsp::transport;

#[derive(Debug)]
pub enum LspEvent {
    Diagnostics { uri: String, diagnostics: Vec<Diagnostic> },
    Hover(Option<HoverContents>),
    Completions(Vec<CompletionItem>),
}

pub struct LspClient {
    writer: Arc<Mutex<OwnedWriteHalf>>,
    next_id: AtomicI64,
    pub events: mpsc::Receiver<LspEvent>,
    _reader_task: tokio::task::JoinHandle<()>,
}

impl LspClient {
    pub async fn connect(host: &str, port: u16) -> Option<Self> {
        let stream = TcpStream::connect(format!("{}:{}", host, port)).await.ok()?;
        let (read_half, write_half) = stream.into_split();
        let writer = Arc::new(Mutex::new(write_half));
        let (tx, rx) = mpsc::channel(64);
        let next_id = AtomicI64::new(1);

        // Send initialize
        let init_params = InitializeParams {
            capabilities: ClientCapabilities {
                text_document: Some(TextDocumentClientCapabilities {
                    hover: Some(HoverClientCapabilities {
                        dynamic_registration: Some(false),
                        content_format: Some(vec![MarkupKind::PlainText]),
                    }),
                    completion: Some(CompletionClientCapabilities {
                        dynamic_registration: Some(false),
                        ..Default::default()
                    }),
                    publish_diagnostics: Some(PublishDiagnosticsClientCapabilities::default()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            ..Default::default()
        };

        let id = next_id.fetch_add(1, Ordering::Relaxed);
        let request = serde_json::json!({
            "jsonrpc": "2.0", "id": id,
            "method": "initialize", "params": init_params,
        });

        {
            let mut w = writer.lock().await;
            let body = serde_json::to_string(&request).ok()?;
            transport::write_message(&mut w, &body).await.ok()?;
        }

        // Spawn reader
        let writer_clone = writer.clone();
        let reader_task = tokio::spawn(async move {
            let mut reader = BufReader::new(read_half);
            loop {
                match transport::read_message(&mut reader).await {
                    Ok(msg) => {
                        let Ok(value) = serde_json::from_str::<serde_json::Value>(&msg) else { continue };

                        // Initialize response → send initialized notification
                        if value.get("id").and_then(|v| v.as_i64()) == Some(1) {
                            let notif = serde_json::json!({
                                "jsonrpc": "2.0", "method": "initialized", "params": {}
                            });
                            if let Ok(body) = serde_json::to_string(&notif) {
                                let mut w = writer_clone.lock().await;
                                let _ = transport::write_message(&mut w, &body).await;
                            }
                            continue;
                        }

                        // Notifications
                        if let Some(method) = value.get("method").and_then(|m| m.as_str()) {
                            if method == "textDocument/publishDiagnostics" {
                                if let Some(params) = value.get("params") {
                                    if let Ok(p) = serde_json::from_value::<PublishDiagnosticsParams>(params.clone()) {
                                        let _ = tx.send(LspEvent::Diagnostics {
                                            uri: p.uri.to_string(),
                                            diagnostics: p.diagnostics,
                                        }).await;
                                    }
                                }
                            }
                        }

                        // Responses (id > 1)
                        if let Some(id) = value.get("id").and_then(|v| v.as_i64()) {
                            if id > 1 {
                                if let Some(result) = value.get("result") {
                                    if let Ok(hover) = serde_json::from_value::<Hover>(result.clone()) {
                                        let _ = tx.send(LspEvent::Hover(Some(hover.contents))).await;
                                    } else if let Ok(list) = serde_json::from_value::<CompletionList>(result.clone()) {
                                        let _ = tx.send(LspEvent::Completions(list.items)).await;
                                    } else if let Ok(items) = serde_json::from_value::<Vec<CompletionItem>>(result.clone()) {
                                        let _ = tx.send(LspEvent::Completions(items)).await;
                                    }
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        Some(Self { writer, next_id, events: rx, _reader_task: reader_task })
    }

    pub async fn did_open(&self, uri: &str, text: &str) {
        let params = DidOpenTextDocumentParams {
            text_document: TextDocumentItem {
                uri: uri.parse().unwrap(),
                language_id: "unison".to_string(),
                version: 0,
                text: text.to_string(),
            },
        };
        self.send_notification("textDocument/didOpen", &params).await;
    }

    pub async fn did_change(&self, uri: &str, version: i32, text: &str) {
        let params = DidChangeTextDocumentParams {
            text_document: VersionedTextDocumentIdentifier {
                uri: uri.parse().unwrap(),
                version,
            },
            content_changes: vec![TextDocumentContentChangeEvent {
                range: None,
                range_length: None,
                text: text.to_string(),
            }],
        };
        self.send_notification("textDocument/didChange", &params).await;
    }

    pub async fn hover(&self, uri: &str, line: u32, character: u32) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let params = HoverParams {
            text_document_position_params: TextDocumentPositionParams {
                text_document: TextDocumentIdentifier { uri: uri.parse().unwrap() },
                position: Position { line, character },
            },
            work_done_progress_params: Default::default(),
        };
        self.send_request(id, "textDocument/hover", &params).await;
    }

    pub async fn completion(&self, uri: &str, line: u32, character: u32) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let params = CompletionParams {
            text_document_position: TextDocumentPositionParams {
                text_document: TextDocumentIdentifier { uri: uri.parse().unwrap() },
                position: Position { line, character },
            },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
            context: None,
        };
        self.send_request(id, "textDocument/completion", &params).await;
    }

    async fn send_notification(&self, method: &str, params: &impl serde::Serialize) {
        let msg = serde_json::json!({ "jsonrpc": "2.0", "method": method, "params": params });
        self.send_raw(&msg).await;
    }

    async fn send_request(&self, id: i64, method: &str, params: &impl serde::Serialize) {
        let msg = serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        self.send_raw(&msg).await;
    }

    async fn send_raw(&self, value: &serde_json::Value) {
        if let Ok(body) = serde_json::to_string(value) {
            let mut w = self.writer.lock().await;
            let _ = transport::write_message(&mut w, &body).await;
        }
    }
}
