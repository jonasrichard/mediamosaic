use std::{fs::File, sync::Arc};

use axum::{
    Router,
    response::Redirect,
    routing::{get, post},
};
use log::info;
use serde::Deserialize;
use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod api;

#[derive(OpenApi)]
#[openapi(
    paths(
        api::file::delete_image,
        api::file::delete_images,
        api::directory::list_directory_handler,
        api::directory::create_thumbnails_handler,
        api::directory::info_handler,
        api::file::serve_file
    ),
    components(
        schemas(
            api::ApiError,
            api::ApiMessage,
            api::DeleteImagesRequest,
            api::directory::DirectoryEntry
        )
    ),
    tags(
        (name = "media", description = "Media mosaic API")
    )
)]
struct ApiDoc;

#[derive(Deserialize)]
pub struct Config {
    logfile: String,
    port: u16,
    pub root_directory: String,
}

pub struct AppState {
    pub config: Config,
}

// TODO
// create index_dir.html and index_thumbs.html
// if in the directory there is a thumbs.json we use the index_thumbs file,
// if there is not, let us make a directory listing with the other file.
// We can always use fetch('./thumbs.json') to get the file from the current
// directory

#[tokio::main]
async fn main() {
    let config = read_args();

    init_logger(&config.logfile);

    let bind_addr = format!("0.0.0.0:{}", config.port);

    let state = Arc::new(AppState { config });

    let app = Router::new()
        .route("/", get(|| async { Redirect::permanent("/serve/") }))
        .route(
            "/delete/{*path}",
            get({
                let shared_state = Arc::clone(&state);
                move |path| api::file::delete_image(path, shared_state)
            }),
        )
        .route(
            "/delete",
            post({
                let shared_state = Arc::clone(&state);
                move |body| api::file::delete_images(shared_state, body)
            }),
        );
    let app = api::routes(app, Arc::clone(&state));
    let openapi = ApiDoc::openapi();
    let app = app.merge(SwaggerUi::new("/api/docs").url("/api/openapi.json", openapi));

    let listener = TcpListener::bind(bind_addr).await.unwrap();

    info!("Starting HTTP serve on :{}", state.config.port);

    axum::serve(listener, app).await.unwrap();
}

fn read_args() -> Config {
    let mut config = Config {
        logfile: String::from("stdout"),
        port: 3002,
        root_directory: String::from(""),
    };
    let mut args = std::env::args();

    while let Some(arg) = args.next() {
        if arg.as_str() == "--path" {
            if let Some(arg) = args.next() {
                config.root_directory = arg;
            } else {
                eprintln!("Expected argument after --path");
                std::process::exit(1);
            }
        }
    }

    config
}

fn init_logger(logfile: &str) {
    use env_logger::Target;

    let mut builder = env_logger::builder();

    builder.filter_level(log::LevelFilter::Debug);

    if logfile != "stdout" {
        let logfile = File::create("./mosaic.log").expect("Failed to open logfile");

        builder.target(Target::Pipe(Box::new(logfile)));
    }

    builder.init();
}
