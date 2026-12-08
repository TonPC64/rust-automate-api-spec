use axum::{extract::Path, http::StatusCode, Json};

use super::{ErrorResponse, ExampleRequest, Response};

/// Update an example resource by ID.
#[utoipa::path(
    put,
    path = "/examples/{id}",
    tag = "internal",
    summary = "Update an example",
    params(
        ("id" = String, Path, description = "Example ID")
    ),
    request_body = ExampleRequest,
    responses(
        (status = 200, description = "Updated", body = Response),
        (status = 404, description = "Not Found", body = ErrorResponse)
    )
)]
pub async fn update_example(
    Path(id): Path<String>,
    Json(payload): Json<ExampleRequest>,
) -> (StatusCode, Json<Response>) {
    (
        StatusCode::OK,
        Json(Response {
            message: format!("Updated {} to {}", id, payload.name),
            status: 200,
        }),
    )
}
