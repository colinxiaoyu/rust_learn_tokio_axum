use std::net::SocketAddr;

use axum::{Json, Router, ServiceExt, routing::get};
use serde::Serialize;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}

#[derive(Serialize)]
struct Response {
    message: String,
}

async fn hello() -> Json<Response> {
    Json(Response {
        message: String::from("Hello , I am coming"),
    })
}
