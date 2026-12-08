use actix_web::{delete, get, post, put, web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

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

/// Get an example resource.
#[utoipa::path(
    get,
    path = "/api/v1/examples",
    tag = "internal",
    summary = "Get an example",
    description = include_str!("../docs-markdown/example_get.md"),
    responses(
        (status = 200, description = "Success", body = Response),
        (status = 500, description = "Internal Server Error", body = ErrorResponse)
    )
)]
#[get("/examples")]
pub async fn get_example() -> impl Responder {
    HttpResponse::Ok().json(Response {
        message: "GET example".to_string(),
        status: 200,
    })
}

/// Create an example resource.
#[utoipa::path(
    post,
    path = "/api/v1/examples",
    tag = "internal",
    summary = "Create an example",
    request_body = ExampleRequest,
    responses(
        (status = 201, description = "Created", body = Response),
        (status = 400, description = "Bad Request", body = ErrorResponse)
    )
)]
#[post("/examples")]
pub async fn create_example(payload: web::Json<ExampleRequest>) -> impl Responder {
    HttpResponse::Created().json(Response {
        message: format!("Created {}", payload.name),
        status: 201,
    })
}

/// Update an example resource by ID.
#[utoipa::path(
    put,
    path = "/api/v1/examples/{id}",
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
#[put("/examples/{id}")]
pub async fn update_example(
    path: web::Path<String>,
    payload: web::Json<ExampleRequest>,
) -> impl Responder {
    let id = path.into_inner();
    HttpResponse::Ok().json(Response {
        message: format!("Updated {} to {}", id, payload.name),
        status: 200,
    })
}

/// Delete an example resource by ID.
#[utoipa::path(
    delete,
    path = "/api/v1/examples/{id}",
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
#[delete("/examples/{id}")]
pub async fn delete_example(path: web::Path<String>) -> impl Responder {
    let id = path.into_inner();
    HttpResponse::Ok().json(Response {
        message: format!("Deleted {}", id),
        status: 200,
    })
}
