use ued::ucm::client::UcmClient;

#[test]
fn client_default_construction() {
    let client = UcmClient::new("http://127.0.0.1:5858", "codebase");
    assert_eq!(client.base_url(), "http://127.0.0.1:5858/codebase/api");
}

#[tokio::test]
async fn connection_refused_returns_error() {
    let client = UcmClient::new("http://127.0.0.1:59999", "codebase");
    let result = client.current().await;
    assert!(result.is_err());
}

#[test]
fn deserialize_namespace_listing() {
    use ued::ucm::types::NamespaceListing;
    let json = r###"{"namespaceListingChildren":[{"contents":{"termHash":"#abc","termName":"factorial","termTag":"Plain","termType":[{"annotation":{"contents":"##Nat","tag":"HashQualifier"},"segment":"##Nat"}]},"tag":"TermObject"},{"contents":{"namespaceHash":"#def","namespaceName":"lib","namespaceSize":9242},"tag":"Subnamespace"}],"namespaceListingFQN":"","namespaceListingHash":"#ghi"}"###;
    match serde_json::from_str::<NamespaceListing>(json) {
        Ok(listing) => {
            assert_eq!(listing.namespace_listing_children.len(), 2);
        }
        Err(e) => {
            panic!("deserialization failed: {}", e);
        }
    }
}

// Integration tests — only run with live UCM
#[tokio::test]
#[ignore]
async fn fetch_current_context() {
    let client = UcmClient::new("http://127.0.0.1:5858", "codebase");
    let result = client.current().await;
    assert!(result.is_ok(), "failed: {:?}", result.err());
    let current = result.unwrap();
    assert!(!current.project.is_empty());
}

#[tokio::test]
#[ignore]
async fn list_namespace_root() {
    let client = UcmClient::new("http://127.0.0.1:5858", "codebase");
    let current = client.current().await.expect("no UCM");
    let listing = client.list_namespace(&current.project, &current.branch, "").await;
    assert!(listing.is_ok(), "failed: {:?}", listing.err());
}

#[tokio::test]
#[ignore]
async fn fuzzy_find() {
    let client = UcmClient::new("http://127.0.0.1:5858", "codebase");
    let current = client.current().await.expect("no UCM");
    let results = client.find(&current.project, &current.branch, "map", 5).await;
    assert!(results.is_ok(), "failed: {:?}", results.err());
}
