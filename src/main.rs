use std::{env, fs};
use axum::{Router, routing::post};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::limit::RequestBodyLimitLayer;

mod upload;

#[tokio::main]
async fn main() {
    fs::create_dir_all("./files/").unwrap();

    dotenvy::dotenv().ok();

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("127.0.0.1:{}", port);

    let app = Router::new()
        .route("/upload", post(upload::upload_file))
        .nest_service("/f", ServeDir::new("files"))
        .fallback_service(ServeFile::new("static/index.html"))
        .layer(RequestBodyLimitLayer::new(1*1024*1024*1024)); //10gb 

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap();

    println!("Serving on {}", &addr);

    axum::serve(listener, app).await.unwrap();
}
