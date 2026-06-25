use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Profile {
    pub name: String,
    pub handle: String,
    pub followers_count: u32,
    pub bio: String,
    pub url_field: Option<String>,
    pub can_dm: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExtractedData {
    pub name: String,
    pub email: Option<String>,
    pub dm_status: String,
    pub website: Option<String>,
    pub telegram: Option<String>,
    pub discord: Option<String>,
}
