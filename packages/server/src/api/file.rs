use std::{path::Path, sync::Arc};

use axum::{Json, body::Body, extract, response::Response};
use http::StatusCode;
use log::{debug, info};

use crate::{
    AppState,
    api::{DeleteImagesRequest, directory},
};

#[utoipa::path(
    get,
    path = "/file/serve/{path}",
    params(
        ("path" = String, Path, description = "Relative file path to serve")
    ),
    responses(
        (status = 200, description = "File content returned"),
        (status = 400, description = "Path points to a directory", body = String)
    ),
    tag = "media"
)]
pub async fn serve_file(
    extract::Path(file): extract::Path<String>,
    state: Arc<AppState>,
) -> Result<Response<Body>, (StatusCode, String)> {
    let base_path = Path::new(&state.config.root_directory);
    let mut rel_path = Path::new(&file);

    if rel_path.is_absolute() {
        rel_path = rel_path.strip_prefix("/").expect("Cannot join file paths");
    }

    let full_dir = base_path.join(rel_path);

    if full_dir.is_dir() {
        return Err((StatusCode::BAD_REQUEST, "Path is a directory".to_string()));
    }

    info!("Serving file: {full_dir:?}");

    Ok(super::serve_file(&full_dir))
}

#[utoipa::path(
    get,
    path = "/delete/{path}",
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
pub async fn delete_image(
    extract::Path(dir): extract::Path<String>,
    state: Arc<AppState>,
) -> Response<Body> {
    let base_path = Path::new(&state.config.root_directory);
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
    post,
    path = "/delete",
    request_body = DeleteImagesRequest,
    responses(
        (status = 200, description = "Delete operation completed", body = String, content_type = "text/plain")
    ),
    tag = "media"
)]
pub async fn delete_images(
    state: Arc<AppState>,
    Json(payload): Json<DeleteImagesRequest>,
) -> Response<Body> {
    // TODO delete the files from bundles.json at least, so that the UI should
    // not pick up those thumbnails
    {
        let files_to_delete = payload.0;
        let base_path = Path::new(&state.config.root_directory);
        let mut bundle_parent_dir = None;

        info!("Files to delete: {files_to_delete:?}");

        for file in &files_to_delete {
            let full_path = base_path.join(file);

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
    }

    Response::builder().body("".into()).unwrap()
}
