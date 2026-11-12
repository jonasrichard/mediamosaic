use std::sync::Arc;

use axum::Router;

use crate::AppState;

pub fn routes(router: Router<()>, state: &Arc<AppState>) -> Router<()> {
    router.route(
        "/api/bundle",
        axum::routing::get({
            let shared_state = Arc::clone(&state);
            move || get_bundle_handler(shared_state)
        }),
    )
}

#[utoipa::path(
    get,
    path = "/api/bundle",
    responses(
        (status = 200, description = "Bundle JSON", content_type = "application/json"),
        (status = 404, description = "Bundle not found"),
        (status = 500, description = "Failed to read bundle")
    )
)]
pub async fn get_bundle_handler(
    state: Arc<AppState>,
) -> Result<axum::response::Response, (axum::http::StatusCode, String)> {
    let base_path = super::get_root_directory(&state);
    let bundle_path = base_path.join("bundle.json");

    if !bundle_path.exists() {
        return Err((
            axum::http::StatusCode::NOT_FOUND,
            "Bundle not found".to_string(),
        ));
    }

    let contents = tokio::fs::read(&bundle_path).await.map_err(|e| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to read bundle: {}", e),
        )
    })?;
    let body = axum::body::Body::from(contents);

    Ok(axum::response::Response::builder()
        .header("Content-Type", "application/json")
        .body(body)
        .unwrap())
}
