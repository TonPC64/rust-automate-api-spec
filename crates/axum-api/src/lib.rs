use axum::Router;
use utoipa::{
    openapi::security::{Http, HttpAuthScheme, SecurityScheme},
    Modify, OpenApi,
};
use utoipa_axum::{router::OpenApiRouter, routes};

pub mod handlers;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "BasicAuth",
                SecurityScheme::Http(Http::new(HttpAuthScheme::Basic)),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "OpenAPI Example API - Axum",
        version = "1.0.0",
        description = "This is a sample Axum server with automated OpenAPI spec generation.",
        contact(
            name = "API Support",
            url = "http://www.swagger.io/support",
            email = "support@swagger.io"
        ),
        license(
            name = "Apache 2.0",
            url = "http://www.apache.org/licenses/LICENSE-2.0.html"
        )
    ),
    servers(
        (url = "http://localhost:8081/api/v1", description = "Local Axum Server")
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

pub fn router_with_openapi() -> (Router, utoipa::openapi::OpenApi) {
    let api_router = OpenApiRouter::new()
        .routes(routes!(
            handlers::get::get_example,
            handlers::post::create_example
        ))
        .routes(routes!(
            handlers::put::update_example,
            handlers::delete::delete_example
        ));

    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/api/v1", api_router)
        .split_for_parts();

    (router, api)
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    router_with_openapi().1
}
