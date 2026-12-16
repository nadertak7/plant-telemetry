use axum::http::StatusCode;
use axum_test::expect_json;
use chrono::{TimeDelta, Utc};
use rstest::rstest;
use serde::Deserialize;
use serde_json::{Value, json};
use shared::db::MIGRATOR;
use sqlx::PgPool;

use crate::tests::endpoints::common::{self, assert_json_contains_code};

const PLANT_ID: i32 = 1;

/// Assert a telemetry record maps every field from the database.
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/contained", scripts("plant_telemetry"))
)]
async fn test_get_plant_telemetry_response_shape(pool: PgPool) {
    let response = common::server(pool)
        .get(&format!("/v1/plant-telemetry/{}", PLANT_ID))
        .add_query_params(&json!({"from": "1970-01-03T00:00:00Z", "to": "1970-01-03T00:00:00Z"}))
        .await;

    response.assert_json(&json!([{
        "id": 4,
        "adc": 500,
        "moisture_perc": 50.0,
        "recorded_at": "1970-01-03T00:00:00Z",
        "created_at": expect_json::iso_date_time(),
        "plant": {"id": 1, "display_name": "Plant"},
        "sensor": {"id": 1, "topic": "sensor/1"},
    }]));
}

#[rstest]
#[case::default_params(json!({}), vec![11, 10, 9])]
#[case::explicit_sort_ascending(json!({"order_by": "Ascending"}), vec![9, 10, 11])]
#[case::explicit_sort_descending(json!({"order_by": "Descending"}), vec![11, 10, 9])]
#[case::date_range(json!({"from": "1970-01-01T00:00:00Z", "to": "1970-01-06T00:00:00Z"}), vec![7, 6, 5, 4])]
#[case::only_from(json!({"from": Utc::now() - TimeDelta::hours(108)}), vec![11, 10, 9, 12])]
#[case::only_to(json!({"to": Utc::now() - TimeDelta::days(1)}), vec![10, 9])]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/contained", scripts("plant_telemetry"))
)]
async fn test_get_plant_telemetry_parameters(
    #[case] params: Value,
    #[case] expected_ids: Vec<i32>,
    #[ignore] pool: PgPool,
) {
    #[derive(Deserialize)]
    struct TelemetryRecordId {
        id: i32,
    }

    let response = common::server(pool)
        .get(&format!("/v1/plant-telemetry/{}", PLANT_ID))
        .add_query_params(params)
        .await;

    response.assert_status_ok();
    let json: Vec<TelemetryRecordId> = response.json();
    let actual_ids: Vec<i32> = json.iter().map(|item| item.id).collect();
    assert_eq!(expected_ids, actual_ids);
}

#[rstest]
#[case::invalid_sort_by_enum_value(json!({"order_by": "NotAValue"}), StatusCode::BAD_REQUEST, None)]
#[case::invalid_sort_by_type(json!({"order_by": 1}), StatusCode::BAD_REQUEST, None)]
#[case::invalid_from_type(json!({"from": 1}), StatusCode::BAD_REQUEST, None)]
#[case::invalid_to_type(json!({"to": 1}), StatusCode::BAD_REQUEST, None)]
#[case::date_range_too_large(json!({"from": "1970-01-01T00:00:00Z", "to": "1970-01-07T00:00:00Z"}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_date_range"))]
#[case::date_range_invalid_order(json!({"from": "1970-01-02T00:00:00Z", "to": "1970-01-01T00:00:00Z"}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_date_order"))]
#[case::date_range_invalid_order_only_to(json!({"to": Utc::now() - TimeDelta::days(6)}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_date_order"))]
#[case::date_range_too_large_only_from(json!({"from": Utc::now() - TimeDelta::days(6)}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_date_range"))]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/contained", scripts("plant_telemetry"))
)]
async fn test_get_plant_telemetry_invalid_parameters(
    #[case] params: Value,
    #[case] expected_status_code: StatusCode,
    #[case] expected_code: Option<&str>,
    #[ignore] pool: PgPool,
) {
    let response = common::server(pool)
        .get(&format!("/v1/plant-telemetry/{}", PLANT_ID))
        .add_query_params(params)
        .await;

    response.assert_status(expected_status_code);
    if let Some(code) = expected_code {
        assert_json_contains_code(&response, code);
    }
}

#[rstest]
#[sqlx::test(migrator = "MIGRATOR")]
async fn test_get_plant_telemetry_nonexistent_plant_id(#[ignore] pool: PgPool) {
    let response = common::server(pool).get("/v1/plant-telemetry/999").await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_json_contains_code(&response, "plant_not_found");
}
