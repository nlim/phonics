use axum::{routing::get, Json, Router};
use serde_json::{json, Value};
use vercel_runtime::{run_router, Error};

async fn handler() -> Json<Value> {
    Json(json!({ "status": "success", "message": "Hello from Dioxus Backend!" }))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let router = Router::new().route("/api/backend", get(handler));
    run_router(router).await
}
