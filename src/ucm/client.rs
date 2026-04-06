use crate::ucm::types::*;

pub struct UcmClient {
    http: reqwest::Client,
    base_url: String,
}

impl UcmClient {
    pub fn new(host_url: &str, token: &str) -> Self {
        Self {
            http: reqwest::Client::builder()
                .connect_timeout(std::time::Duration::from_secs(2))
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .unwrap_or_default(),
            base_url: format!("{}/{}/api", host_url, token),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn current(&self) -> Result<UcmCurrent, reqwest::Error> {
        let url = format!("{}/ucm/current", self.base_url);
        self.http.get(&url).send().await?.json().await
    }

    pub async fn list_projects(&self) -> Result<Vec<ProjectListing>, reqwest::Error> {
        let url = format!("{}/projects/", self.base_url);
        self.http.get(&url).send().await?.json().await
    }

    pub async fn list_branches(&self, project: &str) -> Result<Vec<BranchListing>, reqwest::Error> {
        let url = format!("{}/projects/{}/branches/", self.base_url, project);
        self.http.get(&url).send().await?.json().await
    }

    pub async fn list_namespace(
        &self, project: &str, branch: &str, namespace: &str,
    ) -> Result<NamespaceListing, reqwest::Error> {
        let url = format!(
            "{}/projects/{}/branches/{}/list?namespace={}",
            self.base_url, project, branch, namespace
        );
        self.http.get(&url).send().await?.json().await
    }

    pub async fn find(
        &self, project: &str, branch: &str, query: &str, limit: u32,
    ) -> Result<FindResult, reqwest::Error> {
        let url = format!(
            "{}/projects/{}/branches/{}/find?query={}&limit={}&renderWidth=80",
            self.base_url, project, branch, query, limit
        );
        self.http.get(&url).send().await?.json().await
    }

    pub async fn get_definition(
        &self, project: &str, branch: &str, name: &str,
    ) -> Result<DefinitionResponse, reqwest::Error> {
        let url = format!(
            "{}/projects/{}/branches/{}/getDefinition?names={}&renderWidth=80",
            self.base_url, project, branch, name
        );
        self.http.get(&url).send().await?.json().await
    }

    pub async fn is_available(&self) -> bool {
        self.current().await.is_ok()
    }
}
