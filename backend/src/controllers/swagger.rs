use std::sync::OnceLock;

use axum::{
    body::{to_bytes, Body},
    extract::State,
    http::{header::CONTENT_LENGTH, Request},
    response::Response,
    Router,
};
use loco_rs::{app::AppContext, controller::Routes};
use tower::ServiceExt;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::openapi::ApiDoc;

fn swagger_router() -> Router {
    static ROUTER: OnceLock<Router> = OnceLock::new();

    ROUTER
        .get_or_init(|| {
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
                .into()
        })
        .clone()
}

async fn proxy_to_swagger(State(_ctx): State<AppContext>, request: Request<Body>) -> Response {
    // Rebuild the request without the outer router's path-parameter extensions.
    let (parts, body) = request.into_parts();

    let mut forwarded = Request::new(body);

    *forwarded.method_mut() = parts.method;

    *forwarded.uri_mut() = if parts.uri.path() == "/swagger-ui" {
        "/swagger-ui/".parse().expect("valid Swagger UI path")
    } else {
        parts.uri
    };

    *forwarded.version_mut() = parts.version;
    *forwarded.headers_mut() = parts.headers;

    // Forward the request to the Swagger UI router.
    let response = match swagger_router().oneshot(forwarded).await {
        Ok(response) => response,
        Err(never) => match never {},
    };

    let (mut parts, body) = response.into_parts();

    // Read the response body.
    let bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return Response::builder()
                .status(500)
                .body(Body::empty())
                .expect("valid response");
        }
    };

    // Identify the Swagger HTML document.
    let is_html = parts
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("text/html"));

    // Set the correct base path for Swagger CSS and JavaScript files.
    if is_html {
        let html = String::from_utf8_lossy(&bytes);

        let html = html.replace("<head>", "<head>\n    <base href=\"/swagger-ui/\">");

        // Remove the old content length because the HTML has changed.
        parts.headers.remove(CONTENT_LENGTH);

        return Response::from_parts(parts, Body::from(html));
    }

    Response::from_parts(parts, Body::from(bytes))
}

pub fn routes() -> Routes {
    Routes::new()
        .get("/swagger-ui", proxy_to_swagger)
        .get("/swagger-ui/{*path}", proxy_to_swagger)
        .get("/api-docs/openapi.json", proxy_to_swagger)
}
