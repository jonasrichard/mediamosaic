use std::sync::Arc;

use axum::Router;

use crate::AppState;

pub fn routes(router: Router<()>, state: &Arc<AppState>) -> Router<()> {
    router
}
