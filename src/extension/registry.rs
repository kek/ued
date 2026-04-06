use crate::extension::protocol::ExtensionInfo;
use crate::ucm::client::UcmClient;

pub struct ExtensionRegistry {
    extensions: Vec<ExtensionInfo>,
}

impl ExtensionRegistry {
    pub fn new() -> Self {
        Self { extensions: Vec::new() }
    }

    pub async fn discover(&mut self, ucm: &UcmClient, project: &str, branch: &str) {
        self.extensions.clear();
        let listing = match ucm.list_namespace(project, branch, "ued.extensions").await {
            Ok(l) => l,
            Err(_) => return,
        };
        use crate::ucm::types::NamespaceChild;
        for child in &listing.namespace_listing_children {
            if let NamespaceChild::TermObject(term) = child {
                self.extensions.push(ExtensionInfo {
                    name: term.term_name.clone(),
                    description: format!("Extension: {}", term.term_name),
                });
            }
        }
    }

    pub fn register(&mut self, info: ExtensionInfo) {
        self.extensions.push(info);
    }

    pub fn all(&self) -> &[ExtensionInfo] {
        &self.extensions
    }

    pub fn find(&self, name: &str) -> Option<&ExtensionInfo> {
        self.extensions.iter().find(|e| e.name == name)
    }

    pub fn is_empty(&self) -> bool {
        self.extensions.is_empty()
    }
}
