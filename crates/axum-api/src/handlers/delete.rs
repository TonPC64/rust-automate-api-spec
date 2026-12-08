use axum::{extract::Path, http::StatusCode, Json};

use super::{ErrorResponse, Response};

/// Delete an example resource by ID.
#[utoipa::path(
    delete,
    path = "/examples/{id}",
    tag = "internal",
    summary = "Delete an example",
    params(
        ("id" = String, Path, description = "Example ID")
    ),
    responses(
        (status = 200, description = "Deleted", body = Response),
        (status = 404, description = "Not Found", body = ErrorResponse)
    )
)]
pub async fn delete_example(Path(id): Path<String>) -> (StatusCode, Json<Response>) {
    (
        StatusCode::OK,
        Json(Response {
            message: format!("Deleted {}", id),
            status: 200,
        }),
    )
}
