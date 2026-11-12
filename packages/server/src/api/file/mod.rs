use std::{path::Path, sync::Arc};

use axum::{Json, Router, body::Body, extract, response::Response};
use http::StatusCode;
use log::{debug, info};

use crate::{
    AppState,
    api::{DeleteImagesRequest, directory},
};

pub fn routes(router: Router<()>, state: &Arc<AppState>) -> Router<()> {
    router
        .route(
            "/api/file{*path}",
            axum::routing::get({
                let shared_state = Arc::clone(&state);
                move |path| get_file_handler(path, super::get_root_directory(&shared_state))
            }),
        )
        .route(
            "/api/file{*path}",
            axum::routing::delete({
                let shared_state = Arc::clone(&state);
                move |path| delete_file_handler(path, shared_state)
            }),
        )
        .route(
            "/api/file",
            axum::routing::delete({
                let shared_state = Arc::clone(&state);
                move |payload| delete_files_handler(shared_state, payload)
            }),
        )
}

#[utoipa::path(
    get,
    path = "/api/file{*path}",
    params(
        ("path" = String, Path, description = "Relative file path to serve")
    ),
    responses(
        (status = 200, description = "File content returned"),
        (status = 400, description = "Path points to a directory", body = String)
    ),
    tag = "media"
)]
pub async fn get_file_handler(
    extract::Path(file): extract::Path<String>,
    base_path: std::path::PathBuf,
) -> Result<Response<Body>, (StatusCode, String)> {
    let mut rel_path = Path::new(&file);

    if rel_path.is_absolute() {
        rel_path = rel_path.strip_prefix("/").expect("Cannot join file paths");
    }

    let full_path = base_path.join(&rel_path);

    if full_path.is_dir() {
        return Err((StatusCode::BAD_REQUEST, "Path is a directory".to_string()));
    }

    info!("Serving file: {full_path:?}");

    Ok(serve_file(&full_path))
}

#[utoipa::path(
    delete,
    path = "/api/file{*path}",
    params(
        ("path" = String, Path, description = "Relative file path to delete")
    ),
    responses(
        (status = 200, description = "File deleted", body = String, content_type = "text/plain"),
        (status = 404, description = "File not found", body = String, content_type = "text/plain"),
        (status = 500, description = "Failed to delete file", body = String, content_type = "text/plain")
    ),
    tag = "media"
)]
pub async fn delete_file_handler(
    extract::Path(dir): extract::Path<String>,
    state: Arc<AppState>,
) -> Response<Body> {
    let base_path = super::get_root_directory(&state);
    let full_path = base_path.join(dir);

    debug!("Deleting file: {full_path:?}");

    if full_path.exists() && full_path.is_file() {
        match std::fs::remove_file(&full_path) {
            Ok(_) => {
                let body = Body::from(format!("Deleted file: {}", full_path.to_string_lossy()));
                Response::builder().status(200).body(body).unwrap()
            }
            Err(e) => {
                let body = Body::from(format!(
                    "Failed to delete file: {}. Error: {}",
                    full_path.to_string_lossy(),
                    e
                ));
                Response::builder().status(500).body(body).unwrap()
            }
        }
    } else {
        let body = Body::from(format!("File not found: {}", full_path.to_string_lossy()));
        Response::builder().status(404).body(body).unwrap()
    }
}

#[utoipa::path(
    delete,
    path = "/api/file",
    request_body = DeleteImagesRequest,
    responses(
        (status = 200, description = "Delete operation completed", body = String, content_type = "text/plain")
    ),
    tag = "media"
)]
pub async fn delete_files_handler(
    state: Arc<AppState>,
    Json(payload): Json<DeleteImagesRequest>,
) -> Response<Body> {
    let files_to_delete = payload.0;
    let base_path = super::get_root_directory(&state);
    let mut bundle_parent_dir = None;

    info!("Files to delete: {files_to_delete:?}");

        for file in &files_to_delete {
            let full_path = super::relative_to_absolute_path(&base_path, file);

            if bundle_parent_dir.is_none() {
                bundle_parent_dir = full_path.parent().map(|p| p.to_path_buf());
            }

            if full_path.exists() && full_path.is_file() {
                match std::fs::remove_file(&full_path) {
                    Ok(_) => info!("Deleted file: {}", full_path.to_string_lossy()),
                    Err(e) => info!(
                        "Failed to delete file: {}. Error: {}",
                        full_path.to_string_lossy(),
                        e
                    ),
                }
            } else {
                info!("File not found: {}", full_path.to_string_lossy());
            }
        }

        if let Some(mut bundle_parent_dir) = bundle_parent_dir {
            info!("Current dir: {bundle_parent_dir:?}");
            bundle_parent_dir.push("bundles.json");

        directory::update_bundles_file(&bundle_parent_dir);
    } else {
        info!("No valid parent directory found for the files to delete.");
    }

    Response::builder().body("".into()).unwrap()
}

pub fn serve_file(path: &std::path::Path) -> Response<Body> {
    let mut response = Response::builder();
    let extension = path.extension();

    if extension.is_some() {
        response = match extension.unwrap().to_ascii_lowercase().to_str().unwrap() {
        "css" => response.header("Content-Type", "text/css"),
        "html" => response.header("Content-Type", "text/html"),
        "jpg" => response.header("Content-Type", "image/jpeg"),
        "jpeg" => response.header("Content-Type", "image/jpeg"),
        "js" => response.header("Content-Type", "application/javascript"),
        "json" => response.header("Content-Type", "application/json"),
        "png" => response.header("Content-Type", "image/png"),
        _ => todo!("Unsupported file extension on {path:?}"),
        }
    }

    let content = match std::fs::read(path) {
        Ok(data) => data,
        Err(e) => {
            return Response::builder()
                .status(404)
                .body(format!("Error serving file {path:?}: {e}").into())
                .unwrap();
        }
    };

    response.body(content.into()).unwrap()
}
