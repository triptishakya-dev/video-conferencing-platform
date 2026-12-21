use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HealthResponse {

    pub success: bool,

    pub message: String,

    pub version: String,

}