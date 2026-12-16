use axum_test::{TestResponse, TestServer};
use serde_json::json;
use sqlx::PgPool;

pub(super) fn server(pool: PgPool) -> TestServer {
    TestServer::new(crate::app(pool))
}

pub(super) fn assert_json_contains_code(response: &TestResponse, code: &str) {
    response.assert_json_contains(&json!({"code": code}));
}
