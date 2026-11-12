use std::{path::PathBuf, sync::Arc};

use axum::Router;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::AppState;

pub mod bundle;
pub mod directory;
pub mod file;
pub mod summary;
pub mod thumbnail;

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

pub fn routes(router: Router<()>, state: &Arc<AppState>) -> Router<()> {
    let sub_routers = vec![
        bundle::routes,
        directory::routes,
        file::routes,
        summary::routes,
        thumbnail::routes,
    ];

    sub_routers.iter().fold(router, |r, route| route(r, state))
}

pub fn get_root_directory(state: &Arc<AppState>) -> PathBuf {
    PathBuf::from(&state.config.root_directory)
}

pub fn get_static_directory(state: &Arc<AppState>) -> PathBuf {
    PathBuf::from(&state.config.static_directory)
}

/// Convert a relative path to an absolute path based on the root directory.
pub fn relative_to_absolute_path(root: &PathBuf, relative: &str) -> PathBuf {
    let mut path = PathBuf::from(root);

    let relative_path = if relative.starts_with("/") {
        relative.strip_prefix("/").unwrap()
    } else {
        relative
    };

    path.push(relative_path);
    path
}
