use rocket::{routes, Build, Rocket};
use utoipa::{
    openapi::security::{Http, HttpAuthScheme, SecurityScheme},
    Modify, OpenApi,
};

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
        title = "OpenAPI Example API - Rocket",
        version = "1.0.0",
        description = "This is a sample Rocket server with automated OpenAPI spec generation.",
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
        (url = "http://localhost:8083", description = "Local Rocket Server")
    ),
    paths(
        handlers::get_example,
        handlers::create_example,
        handlers::update_example,
        handlers::delete_example,
    ),
    components(
        schemas(
            handlers::Response,
            handlers::ErrorResponse,
            handlers::ExampleRequest,
        )
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

pub fn rocket() -> Rocket<Build> {
    rocket::build().mount(
        "/api/v1",
        routes![
            handlers::get_example,
            handlers::create_example,
            handlers::update_example,
            handlers::delete_example,
        ],
    )
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    ApiDoc::openapi()
}
