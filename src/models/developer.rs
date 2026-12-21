use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DeveloperResponse {
    pub name: String,
    pub role: String,
    pub learning: String,
    pub project: String,
    pub day: u32,
}