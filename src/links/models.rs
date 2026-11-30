use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Link {
    pub code: String,
    pub url: String,
    pub clicks: u64,
}

#[derive(Deserialize)]
pub struct CreateLink {
    pub url: String,
    pub alias: Option<String>,
}
