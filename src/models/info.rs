use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AppInfoResponse {

    pub name: String,

    pub version: String,

    pub description: String,

    pub backend: String,

    pub framework: String,

    pub planned_features: Vec<String>,

}