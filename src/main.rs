use axum::{
    Form, Router,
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

async fn handle_interpreter(Form(payload): Form<BFform>) -> Result<Html<String>, String> {
    let res = interpreter::interpret(&payload.code, &payload.input);
    Ok(Html(res?))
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
