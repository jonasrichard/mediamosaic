use std::{
    fs::File,
    path::PathBuf,
    sync::Arc,
};

use axum::{
    Router, routing::get,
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
        api::bundle::get_bundle_handler,
        api::file::get_file_handler,
        api::file::delete_file_handler,
        api::file::delete_files_handler,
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
    pub root_directory: PathBuf,
    pub static_directory: PathBuf,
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
    let openapi = ApiDoc::openapi();

    let app = Router::new();
    let app = api::routes(app, &Arc::clone(&state));
    let app = app.merge(SwaggerUi::new("/api/docs").url("/api/openapi.json", openapi));
    let app = app
        .route("/", get({ 
            let shared_state = Arc::clone(&state);
            move || api::file::get_file_handler(axum::extract::Path("index.html".to_string()), api::get_static_directory(&shared_state))
         }))
        .route("/{*path}", get({
            let shared_state = Arc::clone(&state);
            move |path| api::file::get_file_handler(path, api::get_static_directory(&shared_state))
        }));

    let listener = TcpListener::bind(bind_addr).await.unwrap();

    info!("Starting HTTP serve on :{}", state.config.port);

    axum::serve(listener, app).await.unwrap();
}

fn read_args() -> Config {
    let mut config = Config {
        logfile: String::from("stdout"),
        port: 3002,
        root_directory: PathBuf::from("."),
        static_directory: PathBuf::from("./static"),
    };
    let mut args = std::env::args();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--static" => {
                if let Some(arg) = args.next() {
                    config.static_directory = PathBuf::from(arg);
                } else {
                    eprintln!("Expected argument after --static");
                    std::process::exit(1);
                }
            }
            "--path" => {
                if let Some(arg) = args.next() {
                    config.root_directory = PathBuf::from(arg);
                } else {
                    eprintln!("Expected argument after --path");
                    std::process::exit(1);
                }
            }
            _ => {}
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
