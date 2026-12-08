use axum::{http::StatusCode, Json};

use super::{ErrorResponse, ExampleRequest, Response};

/// Create an example resource.
#[utoipa::path(
    post,
    path = "/examples",
    tag = "internal",
    summary = "Create an example",
    request_body = ExampleRequest,
    responses(
        (status = 201, description = "Created", body = Response),
        (status = 400, description = "Bad Request", body = ErrorResponse)
    )
)]
pub async fn create_example(Json(payload): Json<ExampleRequest>) -> (StatusCode, Json<Response>) {
    (
        StatusCode::CREATED,
        Json(Response {
            message: format!("Created {}", payload.name),
            status: 201,
        }),
    )
}
