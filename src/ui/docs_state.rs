pub struct DocsState {
    pub definition_name: Option<String>,
    pub definition_type: Option<String>,
    pub docs: Option<String>,
    pub ucm_status: UcmStatus,
}

#[derive(Debug, Clone)]
pub enum UcmStatus {
    NotConnected,
    Connected,
    TypecheckOk,
    TypecheckError(String),
}

impl DocsState {
    pub fn new() -> Self {
        Self {
            definition_name: None,
            definition_type: None,
            docs: None,
            ucm_status: UcmStatus::NotConnected,
        }
    }
}
