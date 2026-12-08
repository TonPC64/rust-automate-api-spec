use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub mod delete;
pub mod get;
pub mod post;
pub mod put;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Response {
    pub message: String,
    pub status: u16,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    pub code: u16,
    pub error: String,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct ExampleRequest {
    pub name: String,
}
