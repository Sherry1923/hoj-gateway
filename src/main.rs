use axum::{
    extract::Json,
    http::StatusCode,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct ApiResp<T> {
    code: i32,
    msg: String,
    data: Option<T>,
}

#[derive(Deserialize)]
struct LoginReq {
    student_no: String,
    password: String,
}

#[derive(Serialize)]
struct LoginData {
    token: String,
    expires_in: u64,
}

async fn health() -> &'static str {
    "ok"
}

async fn login(
    Json(req): Json<LoginReq>,
) -> Result<(StatusCode, Json<ApiResp<LoginData>>), (StatusCode, Json<ApiResp<()>>)> {
    if req.student_no.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResp {
                code: 400,
                msg: "student_no 不能为空".into(),
                data: None,
            }),
        ));
    }

    Ok((
        StatusCode::OK,
        Json(ApiResp {
            code: 200,
            msg: "ok".into(),
            data: Some(LoginData {
                token: "fake.jwt.token".into(),
                expires_in: 7200,
            }),
        }),
    ))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/login", post(login));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
