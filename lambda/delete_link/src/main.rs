use lambda_http::http::StatusCode;
use lambda_http::{run, service_fn, tracing, Error, IntoResponse, Request, RequestExt};

use shared::core::UrlShortener;
use shared::response::{empty_response, html_response, json_response};
use shared::templates::{ErrorPopup, Template};

use std::env;

async fn function_handler(
    url_shortener: &UrlShortener,
    event: Request,
) -> Result<impl IntoResponse, Error> {
    tracing::info!("Received event: {:?}", event);

    let link_id = event
        .path_parameters_ref()
        .and_then(|params| params.first("linkId"))
        .unwrap_or("");

    if link_id.is_empty() {
        return empty_response(&StatusCode::BAD_REQUEST);
    }

    let result = url_shortener.delete_url(link_id).await;

    let htmx_request = event.headers().get("Hx-Request");

    match result {
        Ok(()) if htmx_request.is_some() => {
            // Return empty body so the row is removed from the DOM
            html_response(&StatusCode::OK, String::new())
        }
        Ok(()) => json_response(&StatusCode::OK, &serde_json::json!({"message": "Link deleted"})),
        Err(ref e) if e == "Link not found" && htmx_request.is_some() => {
            tracing::error!("Failed to delete link: {:?}", e);
            let error_html = ErrorPopup {
                message: e.clone(),
            };
            let body = error_html.render()?;
            html_response(&StatusCode::OK, body)
        }
        Err(ref e) if e == "Link not found" => {
            tracing::error!("Failed to delete link: {:?}", e);
            json_response(&StatusCode::NOT_FOUND, &serde_json::json!({"error": "Link not found"}))
        }
        Err(e) if htmx_request.is_some() => {
            tracing::error!("Failed to delete link: {:?}", e);
            let error_html = ErrorPopup {
                message: e,
            };
            let body = error_html.render()?;
            html_response(&StatusCode::OK, body)
        }
        Err(e) => {
            tracing::error!("Failed to delete link: {:?}", e);
            empty_response(&StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();

    let table_name = env::var("TABLE_NAME").expect("No TABLE_NAME environment variable set");
    let shortener_domain = env::var("SHORTENER_DOMAIN").expect("No SHORTENER_DOMAIN environment variable set");

    let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
    let dynamodb_client = aws_sdk_dynamodb::Client::new(&config);

    let shortener = UrlShortener::new(&table_name, &shortener_domain, dynamodb_client);

    run(service_fn(|event| function_handler(&shortener, event))).await
}
