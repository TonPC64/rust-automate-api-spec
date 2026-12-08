use axum::{http::StatusCode, Json};

use super::{ErrorResponse, Response};

/// Get an example resource.
#[utoipa::path(
    get,
    path = "/examples",
    tag = "internal",
    summary = "Get an example",
    description = include_str!("../../docs-markdown/example_get.md"),
    responses(
        (status = 200, description = "Success", body = Response),
        (status = 500, description = "Internal Server Error", body = ErrorResponse)
    )
)]
pub async fn get_example() -> (StatusCode, Json<Response>) {
    (
        StatusCode::OK,
        Json(Response {
            message: "GET example".to_string(),
            status: 200,
        }),
    )
}
