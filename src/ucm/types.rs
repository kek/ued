use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct UcmCurrent {
    pub project: String,
    pub branch: String,
    pub path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectListing {
    pub project_name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchListing {
    pub branch_name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "tag", content = "contents")]
pub enum NamespaceChild {
    Subnamespace(SubnamespaceEntry),
    TermObject(TermEntry),
    TypeObject(TypeEntry),
    PatchObject(PatchEntry),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubnamespaceEntry {
    pub namespace_name: String,
    pub namespace_hash: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TermEntry {
    pub term_name: String,
    pub term_hash: String,
    pub term_tag: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeEntry {
    pub type_name: String,
    pub type_hash: String,
    pub type_tag: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatchEntry {
    pub patch_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NamespaceListing {
    #[serde(rename = "namespaceListingFQN")]
    pub namespace_listing_fqn: String,
    #[serde(rename = "namespaceListingHash")]
    pub namespace_listing_hash: String,
    #[serde(rename = "namespaceListingChildren")]
    pub namespace_listing_children: Vec<NamespaceChild>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindResult {
    pub results: Vec<FindEntry>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindEntry {
    pub result: FoundItem,
    pub score: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "tag", content = "contents")]
pub enum FoundItem {
    FoundTermResult(FoundTerm),
    FoundTypeResult(FoundType),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundTerm {
    pub best_found_term_name: String,
    pub named_term: NamedTerm,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedTerm {
    pub term_name: String,
    pub term_hash: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundType {
    pub best_found_type_name: String,
    pub named_type: NamedType,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedType {
    pub type_name: String,
    pub type_hash: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefinitionResponse {
    pub term_definitions: serde_json::Value,
    pub type_definitions: serde_json::Value,
    pub missing_definitions: Vec<String>,
}
