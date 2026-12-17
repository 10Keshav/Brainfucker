use axum::{
    Form, Router,
    http::StatusCode,
    response::Html,
    routing::{get, post},
};
use serde::Deserialize;
use tower_http::services::ServeDir;

mod interpreter;

#[derive(Deserialize)]
struct BFform {
    input: String,
    code: String,
}

async fn handle_main_page() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn handle_interpreter(
    Form(payload): Form<BFform>,
) -> Result<Html<String>, (StatusCode, String)> {
    let res = interpreter::interpret(&payload.code, &payload.input);
    match res {
        Ok(op) => Ok(Html(op)),
        Err(e) => Err((StatusCode::BAD_REQUEST, e)),
    }
}

fn create_router() -> Router {
    Router::new()
        .route("/", get(handle_main_page))
        .route("/interpret", post(handle_interpreter))
        .fallback_service(ServeDir::new("static"))
}

#[tokio::main]
async fn main() {
    let app = create_router();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
