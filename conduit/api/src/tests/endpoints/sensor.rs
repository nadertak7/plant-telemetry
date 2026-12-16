use crate::tests::endpoints::common::{self, assert_json_contains_code};
use axum::http::StatusCode;
use axum_test::expect_json;
use rstest::rstest;
use serde::Deserialize;
use serde_json::{Value, json};
use shared::db::MIGRATOR;
use sqlx::PgPool;

const ACTIVE_WITH_PLANT_SENSOR_ID: i32 = 1;
const ACTIVE_WITH_ARCHIVED_PLANT_SENSOR_ID: i32 = 2;
const ACTIVE_WITHOUT_PLANT_SENSOR_ID: i32 = 3;
const ARCHIVED_SENSOR_ID: i32 = 4;

/// Full sensor response to ensure response returns the correct field values.
fn sensor_id_1_expected_json() -> Value {
    json!(
        {
            "topic": "sensor/active_with_plant",
            "dry_adc": 1000,
            "wet_adc": 0,
            "created_at": expect_json::iso_date_time(),
            "updated_at": expect_json::iso_date_time(),
            "archived_at": null,
            "plant": {
                "id": 1,
                "display_name": "Active Plant",
                "archived_at": null
            },
            "telemetry": {
                "last_active_at": "1970-01-02T00:00:00Z"
            }
        }
    )
}

/// An active sensor with an archived plant should have its plant omitted from its reponse.
fn no_plant_expected_json() -> Value {
    json!(
        {
            "plant": null,
        }
    )
}

/// A sensor should have its archived plant appear with its archived date populated.
fn archived_plant_expected_json() -> Value {
    json!(
        {
            "plant": {
                "archived_at": expect_json::iso_date_time()
            }
        }
    )
}

/// An archived sensor should appear in the response with an archived date populated
fn archived_expected_json() -> Value {
    json!(
        {
            "archived_at": expect_json::iso_date_time(),
        }
    )
}

/// Assert sensor view endpoint responses against expected outputs.
#[rstest]
#[case::active_with_plant(ACTIVE_WITH_PLANT_SENSOR_ID, sensor_id_1_expected_json())]
#[case::active_with_archived_plant(
    ACTIVE_WITH_ARCHIVED_PLANT_SENSOR_ID,
    archived_plant_expected_json()
)]
#[case::active_without_plant(ACTIVE_WITHOUT_PLANT_SENSOR_ID, no_plant_expected_json())]
#[case::archived(ARCHIVED_SENSOR_ID, archived_expected_json())]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(
        path = "fixtures/common",
        scripts("plant", "sensor", "plant_telemetry")
    )
)]
async fn test_view_sensor(#[case] id: i32, #[case] expected_json: Value, #[ignore] pool: PgPool) {
    let response = common::server(pool)
        .get(&format!("/v1/sensor/{}", id))
        .await;

    response
        .assert_status_ok()
        .assert_json_contains(&json!({"id": id}))
        .assert_json_contains(&expected_json);
}

/// Test that sensor view endpoint returns not found with a non-existent id in its path.
#[rstest]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant", "sensor",))
)]
async fn test_view_sensor_nonexistent_id(#[ignore] pool: PgPool) {
    let response = common::server(pool).get("/v1/sensor/999").await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_json_contains_code(&response, "sensor_not_found");
}

/// Deserialisable data needed per sensor in [`test_list_sensor`]
#[derive(Deserialize)]
struct TestSensorListItem {
    id: i32,
}

/// Assert sensor list endpoint responses against expected outputs.
#[rstest]
#[case::all(json!({}), vec![1, 2, 3, 4])]
#[case::active(json!({"archived": false}), vec![1, 2, 3])]
#[case::archived(json!({"archived": true}), vec![4])]
#[case::topic_full_match(json!({"topic": "sensor/active_without_plant"}), vec![3])]
#[case::topic_case_insensitive_match(json!({"topic": "SENSOR/active_without_plant"}), vec![3])]
#[case::topic_partial_match(json!({"topic": "sor/act"}), vec![1, 2, 3])]
#[case::topic_gibberish(json!({"topic": "abcdefg"}), vec![])]
#[case::combined_filters(json!({"topic": "archived", "archived": false}), vec![2])]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant", "sensor"))
)]
async fn test_list_sensor(
    #[case] params: Value,
    #[case] mut expected_ids: Vec<i32>,
    #[ignore] pool: PgPool,
) {
    let response = common::server(pool)
        .get("/v1/sensor")
        .add_query_params(&params)
        .await;

    response.assert_status_ok();
    let json: Vec<TestSensorListItem> = response.json();
    let mut ids: Vec<i32> = json.iter().map(|item| item.id).collect();
    ids.sort();
    expected_ids.sort();
    assert_eq!(expected_ids, ids);
}

/// Assert sensor create endpoint payloads against expected outputs.
#[rstest]
#[case::happy_path_with_plant(json!({ "topic": "test", "dry_adc": 500, "wet_adc": 100, "plant": { "id": 1 } }), StatusCode::CREATED, None)]
#[case::happy_path_without_plant(json!({ "topic": "test", "dry_adc": 500, "wet_adc": 100 }), StatusCode::CREATED, None)]
#[case::happy_path_with_archived_plant(json!({ "topic": "test", "dry_adc": 500, "wet_adc": 100, "plant": { "id": 2 } }), StatusCode::CREATED, None)]
#[case::invalid_adcs(json!({ "topic": "test", "dry_adc": 100, "wet_adc": 500 }), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_adc"))]
#[case::missing_key(json!({ "topic": "test", "dry_adc": 500 }), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[case::wrong_datatype(json!({ "topic": 1, "dry_adc": 500, "wet_adc": 100 }), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[case::non_existent_plant(json!({ "topic": "test", "dry_adc": 500, "wet_adc": 100, "plant": { "id": 9999 } }), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_plant"))]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant"))
)]
async fn test_create_sensor(
    #[case] body: Value,
    #[case] expected_status_code: StatusCode,
    #[case] expected_code: Option<&str>,
    #[ignore] pool: PgPool,
) {
    let response = common::server(pool).post("/v1/sensor").json(&body).await;

    response.assert_status(expected_status_code);
    if expected_status_code == StatusCode::CREATED {
        response.assert_json_contains(&body);
    }
    if let Some(code) = expected_code {
        assert_json_contains_code(&response, code);
    }
}

/// Ensure that a sensor with an already existing topic returns a conflict error.
#[sqlx::test(migrator = "MIGRATOR")]
async fn test_create_sensor_duplicate_topic(pool: PgPool) {
    let payload = json!({ "topic": "test", "dry_adc": 500, "wet_adc": 100 });
    let response = common::server(pool.clone())
        .post("/v1/sensor")
        .json(&payload)
        .await;
    response.assert_status(StatusCode::CREATED);

    let response = common::server(pool.clone())
        .post("/v1/sensor")
        .json(&payload)
        .await;
    response.assert_status(StatusCode::CONFLICT);
    assert_json_contains_code(&response, "duplicate_topic");
}

/// Assert sensor update endpoint payloads against expected outputs.
#[rstest]
#[case::happy_path_no_fields_changed(json!({ "topic": "sensor/update", "dry_adc": 500, "wet_adc": 100, "plant": { "id": 1 } }), StatusCode::OK, None)]
#[case::happy_path_all_fields_changed(json!({ "topic": "sensor/update2", "dry_adc": 501, "wet_adc": 101, "plant": { "id": 2 } }), StatusCode::OK, None)]
#[case::happy_path_some_fields_changed(json!({ "topic": "sensor/update1", "dry_adc": 501, "wet_adc": 101, "plant": { "id": 1 } }), StatusCode::OK, None)]
#[case::happy_path_nullify_plant(json!({ "topic": "sensor/update", "dry_adc": 500, "wet_adc": 100, "plant": null }), StatusCode::OK, None)]
#[case::invalid_adcs(json!({ "topic": "sensor/update", "dry_adc": 100, "wet_adc": 500 }), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_adc"))]
#[case::missing_key(json!({ "topic": "sensor/update", "dry_adc": 500 }), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[case::wrong_datatype(json!({ "topic": 1, "dry_adc": 500, "wet_adc": 100 }), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[case::non_existent_plant(json!({ "topic": "sensor/update", "dry_adc": 500, "wet_adc": 100, "plant": { "id": 9999 } }), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_plant"))]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant"))
)]
async fn test_update_sensor(
    #[case] body: Value,
    #[case] expected_status_code: StatusCode,
    #[case] expected_code: Option<&str>,
    #[ignore] pool: PgPool,
) -> Result<(), sqlx::Error> {
    let existing_topic = "sensor/update";
    let existing_dry_adc = 500;
    let existing_wet_adc = 100;
    let existing_plant_id = Some(1);
    let existing_sensor_id = sqlx::query_scalar!(
        r#"
        INSERT INTO
            sensor
            (topic, dry_adc, wet_adc, plant_id)
        VALUES
            ($1, $2, $3, $4)
        RETURNING
            id
        "#,
        existing_topic,
        existing_dry_adc,
        existing_wet_adc,
        existing_plant_id
    )
    .fetch_one(&pool)
    .await?;

    let response = common::server(pool.clone())
        .put(&format!("/v1/sensor/{}", existing_sensor_id))
        .json(&body)
        .await;

    response.assert_status(expected_status_code);
    if let Some(code) = expected_code {
        assert_json_contains_code(&response, code);
    }
    if response.status_code() == StatusCode::OK {
        response.assert_json_contains(&body);
    } else {
        let record = sqlx::query!(
            r#"
            SELECT
                topic,
                dry_adc,
                wet_adc,
                plant_id "plant_id?"
            FROM
                sensor
            WHERE
                sensor.id = $1
            "#,
            existing_sensor_id
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(record.topic, existing_topic);
        assert_eq!(record.dry_adc, existing_dry_adc);
        assert_eq!(record.wet_adc, existing_wet_adc);
        assert_eq!(record.plant_id, existing_plant_id);
    }
    Ok(())
}

/// Ensure that a provided sensor id that does not reference an existing sensor returns a not found error.
#[sqlx::test(migrator = "MIGRATOR")]
async fn test_update_sensor_nonexistent_sensor_id(pool: PgPool) {
    let response = common::server(pool)
        .put("/v1/sensor/999")
        .json(&json!({ "topic": "sensor/update", "dry_adc": 500, "wet_adc": 100 }))
        .await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_json_contains_code(&response, "sensor_not_found");
}

/// Ensure that updating a sensor with another sensor's topic returns a conflict error.
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant", "sensor"))
)]
async fn test_update_sensor_with_existing_topic(pool: PgPool) {
    let response = common::server(pool)
        .put("/v1/sensor/2")
        .json(&json!({ "topic": "sensor/active_with_plant", "dry_adc": 500, "wet_adc": 100 }))
        .await;

    response.assert_status(StatusCode::CONFLICT);
    assert_json_contains_code(&response, "duplicate_topic");
}

/// Ensure that the archive status of a sensor is changed when updated.
#[rstest]
#[case::archive_active(ACTIVE_WITH_PLANT_SENSOR_ID, true, StatusCode::OK)]
#[case::keep_active(ACTIVE_WITH_PLANT_SENSOR_ID, false, StatusCode::OK)]
#[case::edit_archived(ARCHIVED_SENSOR_ID, true, StatusCode::NOT_FOUND)]
#[case::restore_archived(ARCHIVED_SENSOR_ID, false, StatusCode::OK)]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant", "sensor"))
)]
async fn test_update_sensor_archive_status(
    #[case] id: i32,
    #[case] request_archive_state: bool,
    #[case] expected_status_code: StatusCode,
    #[ignore] pool: PgPool,
) {
    let response = common::server(pool)
        .put(&format!("/v1/sensor/{}", id))
        .json(&json!( { "topic": "sensor/update", "dry_adc": 500, "wet_adc": 100, "archived": request_archive_state }))
        .await;

    response.assert_status(expected_status_code);
    if expected_status_code == StatusCode::OK {
        if request_archive_state {
            response.assert_json_contains(&json!({ "archived_at": expect_json::iso_date_time() }));
        } else {
            response.assert_json_contains(&json!({ "archived_at": null }));
        }
    }
    if expected_status_code == StatusCode::NOT_FOUND {
        assert_json_contains_code(&response, "sensor_not_found");
    }
}
