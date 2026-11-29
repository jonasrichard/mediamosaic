use axum::{
    Json, Router, extract,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use log::{debug, info};
use mosaic_media::{
    scanner::{self, directory::Directory},
    thumbnail::{
        bundle::{ImageBundle, Thumbnail},
        summary::DirectorySummary,
    },
};
use serde::Serialize;
use std::{
    fs::File,
    io::BufWriter,
    path::{Path, PathBuf},
    sync::Arc,
};
use utoipa::ToSchema;

use crate::{AppState, api::file};

pub fn routes(router: Router<()>, state: &Arc<AppState>) -> Router<()> {
    router
        .route(
            "/api/directory/{*path}",
            get({
                let shared_state = Arc::clone(state);
                async move |path| get_directory_handler(path, shared_state).await
            }),
        )
        .route(
            "/api/directory/info{*path}",
            get({
                let shared_state = Arc::clone(state);
                async move |path| info_handler(path, shared_state).await
            }),
        )
        .route(
            "/api/directory/repair{*path}",
            get({
                let shared_state = Arc::clone(state);
                async move |path| repair_handler(path, shared_state).await
            }),
        )
        .route(
            "/api/directory/thumbnail{*path}",
            post({
                let shared_state = Arc::clone(state);
                async move |path| create_thumbnails_handler(path, shared_state).await
            }),
        )
        .route(
            "/api/directory/summary{*path}",
            get({
                let shared_state = Arc::clone(state);
                async move |path| summarize_directory_handler(path, shared_state).await
            }),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectoryEntry {
    name: String,
    entry_type: String,
}

impl DirectoryEntry {
    pub fn read_dir(full_path: &Path) -> Vec<DirectoryEntry> {
        if let Ok(entries) = full_path.read_dir() {
            entries
                .map(|entry| entry.unwrap())
                .map(|entry| DirectoryEntry {
                    name: entry.file_name().to_string_lossy().to_string(),
                    entry_type: if entry.path().is_dir() {
                        "directory".to_string()
                    } else {
                        "file".to_string()
                    },
                })
                .collect()
        } else {
            vec![]
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/directory/{path}",
    params(
        ("path" = String, Path, description = "Relative directory path")
    ),
    responses(
        (status = 200, description = "Directory entries", body = [DirectoryEntry])
    ),
    tag = "media"
)]
pub async fn get_directory_handler(
    extract::Path(dir): extract::Path<String>,
    state: Arc<AppState>,
) -> Json<Vec<DirectoryEntry>> {
    debug!("Request to list dir {dir}");

    let full_path = scanner::to_absolute_path(&state.config.root_directory, &dir);
    info!("Listing directory: {full_path:?}");

    let result = DirectoryEntry::read_dir(&full_path);
    Json(result)
}

#[utoipa::path(
    get,
    path = "/api/directory/info/{path}",
    params(
        ("path" = String, Path, description = "Relative directory or bundle path")
    ),
    responses(
        (status = 200, description = "Directory information or bundles file content")
    ),
    tag = "media"
)]
pub async fn info_handler(
    extract::Path(dir): extract::Path<String>,
    state: Arc<AppState>,
) -> Response {
    debug!("Request to get info for {dir}");

    let full_path = scanner::to_absolute_path(&state.config.root_directory, &dir);
    info!("Getting info for: {full_path:?}");

    let bundle = full_path.join("bundles.json");
    if bundle.exists() {
        file::serve_file(&bundle)
    } else {
        let result = DirectoryEntry::read_dir(&full_path);
        Json(result).into_response()
    }
}

#[utoipa::path(
    post,
    path = "/api/directory/thumbnail{*path}",
    params(
        ("path" = String, Path, description = "Relative directory path")
    ),
    responses(
        (status = 200, description = "Thumbnail creation status", body = String, content_type = "text/plain")
    ),
    tag = "media"
)]
pub async fn create_thumbnails_handler(
    extract::Path(dir): extract::Path<String>,
    state: Arc<AppState>,
) -> String {
    debug!("Request to create thumbnails for dir {dir}");

    let full_path = super::relative_to_absolute_path(&super::get_root_directory(&state), &dir);
    info!("Creating thumbnails for directory: {full_path:?}");

    if full_path.is_dir() {
        let mut scan_direcotry = Directory::new(&state.config.root_directory, &full_path);
        let image_enties = scan_direcotry.list_images();
        scan_direcotry.read_par_images(image_enties);

        let bundles = ImageBundle::from_directory(&scan_direcotry);

        scan_direcotry.save(&bundles);

        "Thumbnails created.".to_string()
    } else {
        "Not a directory.".to_string()
    }
}

pub async fn repair_handler(
    extract::Path(dir): extract::Path<String>,
    state: Arc<AppState>,
) -> String {
    debug!("Request to repair thumbnails for dir {dir}");

    let full_path = super::relative_to_absolute_path(&super::get_root_directory(&state), &dir);
    info!("Repairing thumbnails for directory: {full_path:?}");

    if full_path.is_dir() {
        update_bundles_file(&full_path.join("bundles.json"));

        "Thumbnails repaired.".to_string()
    } else {
        "Not a directory.".to_string()
    }
}

#[utoipa::path(
    get,
    path = "/api/directory/summary/{path}",
    params(
        ("path" = String, Path, description = "Relative directory path")
    ),
    responses(
        (status = 200, description = "Directory summary", body = String, content_type = "application/json")
    ),
    tag = "media"
)]
pub async fn summarize_directory_handler(
    extract::Path(dir): extract::Path<String>,
    state: Arc<AppState>,
) -> Json<Vec<DirectorySummary>> {
    let full_path = super::relative_to_absolute_path(&state.config.root_directory, &dir);
    let summaries = DirectorySummary::from_directory(&full_path);
    Json(summaries)
}

pub fn update_bundles_file(bundles_path: &PathBuf) {
    info!("Updating bundles file: {bundles_path:?}");

    let content = if let Ok(c) = std::fs::read_to_string(bundles_path) {
        c
    } else {
        info!("  No bundles file found, skipping update");
        return;
    };

    let thumbnail_base_path = bundles_path.parent().unwrap();

    let thumbnails: Vec<Thumbnail> = serde_json::from_str(&content).unwrap();
    let mut new_thumbnails = vec![];

    for t in thumbnails {
        let mut path = PathBuf::from(&thumbnail_base_path);
        path.push(&t.original_name);

        if path.is_file() {
            info!(
                "Keep file {file_name}",
                file_name = path.file_name().unwrap().to_string_lossy()
            );
            new_thumbnails.push(t);
        } else {
            info!(
                "Delete file {file_name}",
                file_name = path.file_name().unwrap().to_string_lossy()
            );
        }
    }

    let jf = File::create(bundles_path).unwrap();
    let writer = BufWriter::new(jf);

    serde_json::to_writer_pretty(writer, &new_thumbnails).unwrap();
}
