use std::{path::PathBuf, sync::Arc};

use axum::{Router, body::Body, response::Response, routing::get};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::AppState;

pub mod directory;
pub mod file;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(transparent)]
pub struct DeleteImagesRequest(pub Vec<String>);

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiMessage {
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiError {
    pub error: String,
}

pub fn routes(router: Router<()>, state: Arc<AppState>) -> Router<()> {
    router
        .route(
            "/directory{*path}",
            get({
                let shared_state = Arc::clone(&state);
                move |path| directory::list_directory_handler(path, shared_state)
            }),
        )
        .route(
            "/directory/summary{*path}",
            get({
                let shared_state = Arc::clone(&state);
                move |path| directory::summarize_directory_handler(path, shared_state)
            }),
        )
        .route(
            "/directory/thumbnail{*path}",
            get({
                let shared_state = Arc::clone(&state);
                move |path| directory::create_thumbnails_handler(path, shared_state)
            }),
        )
        .route(
            "/info{*path}",
            get({
                let shared_state = Arc::clone(&state);
                move |path| directory::info_handler(path, shared_state)
            }),
        )
        .route(
            "/file/serve{*path}",
            get({
                let shared_state = Arc::clone(&state);
                move |path| file::serve_file(path, shared_state)
            }),
        )
}

pub fn serve_file(path: &std::path::Path) -> Response<Body> {
    let mut response = Response::builder();

    response = match path
        .extension()
        .unwrap()
        .to_ascii_lowercase()
        .to_str()
        .unwrap()
    {
        "jpg" => response.header("Content-Type", "image/jpeg"),
        "jpeg" => response.header("Content-Type", "image/jpeg"),
        "json" => response.header("Content-Type", "application/json"),
        _ => todo!(),
    };

    let content = std::fs::read(path).expect("Error service file {path?}");

    response.body(content.into()).unwrap()
}

/// Convert a relative path to an absolute path based on the root directory.
pub fn relative_to_absolute_path(root: &str, relative: &str) -> PathBuf {
    let mut path = PathBuf::from(root);

    let relative_path = if relative.starts_with("/") {
        relative.strip_prefix("/").unwrap()
    } else {
        relative
    };

    path.push(relative_path);
    path
}
