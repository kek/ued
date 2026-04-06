use ued::lsp::client::LspClient;

#[tokio::test]
async fn connect_to_nonexistent_server_returns_none() {
    let client = LspClient::connect("127.0.0.1", 59998).await;
    assert!(client.is_none());
}

#[tokio::test]
#[ignore]
async fn connect_and_initialize() {
    let client = LspClient::connect("127.0.0.1", 5757).await;
    assert!(client.is_some());
}
