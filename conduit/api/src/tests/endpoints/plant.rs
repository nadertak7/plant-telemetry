use axum::http::StatusCode;
use axum_test::expect_json;
use rstest::rstest;
use serde::Deserialize;
use serde_json::{Value, json};
use shared::db::MIGRATOR;
use sqlx::PgPool;

use crate::tests::endpoints::common::{self, assert_json_contains_code};

const ACTIVE_PLANT_ID: i32 = 1;
const ARCHIVED_PLANT_ID: i32 = 2;
const PLANT_WITH_TELEMETRY_ID: i32 = 3;

fn plant_id_1_expected_json() -> Value {
    json!(
        {
            "display_name": "Active Plant",
            "lower_threshold_perc": 30.0,
            "warning_threshold_perc": 40.0,
            "upper_threshold_perc": 50.0,
            "created_at": expect_json::iso_date_time(),
            "archived_at": null,
            "last_reading": null
        }
    )
}

fn archived_plant_expected_json() -> Value {
    json!(
        {
            "archived_at": expect_json::iso_date_time()
        }
    )
}

fn plant_with_telemetry_expected_json() -> Value {
    json!(
        {
            "last_reading": {
                "adc": 1000,
                "moisture_perc": 100.0,
                "status": "Over",
                "recorded_at": expect_json::iso_date_time()
            }
        }
    )
}

#[rstest]
#[case::active_plant(ACTIVE_PLANT_ID, plant_id_1_expected_json())]
#[case::archived_plant(ARCHIVED_PLANT_ID, archived_plant_expected_json())]
#[case::plant_with_telemetry(PLANT_WITH_TELEMETRY_ID, plant_with_telemetry_expected_json())]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(
        path = "fixtures/common",
        scripts("plant", "sensor", "plant_telemetry")
    )
)]
async fn test_view_plant(#[case] id: i32, #[case] expected_json: Value, #[ignore] pool: PgPool) {
    let response = common::server(pool).get(&format!("/v1/plant/{}", id)).await;

    response
        .assert_status_ok()
        .assert_json_contains(&json!({"id": id}))
        .assert_json_contains(&expected_json);
}

/// Test that plant view endpoint returns not found with a non-existent id in its path.
#[rstest]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant", "sensor"))
)]
async fn test_view_plant_nonexistent_id(#[ignore] pool: PgPool) {
    let response = common::server(pool).get("/v1/plant/999").await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_json_contains_code(&response, "plant_not_found");
}

/// Deserialisable data needed per plant in [`test_list_plant`]
#[derive(Deserialize)]
struct TestPlantListItem {
    id: i32,
}

/// Assert plant list endpoint responses against expected outputs.
#[rstest]
#[case::all(json!({}), vec![1, 2, 3, 4])]
#[case::active(json!({"archived": false}), vec![1, 3])]
#[case::archived(json!({"archived": true}), vec![2, 4])]
#[case::name_full_match(json!({"name": "Active Plant (with telemetry)"}), vec![3])]
#[case::name_case_insenitive_match(json!({"name": "ACTIVE Plant (with telemetry)"}), vec![3])]
#[case::name_partial_match(json!({"name": "Plant (with"}), vec![3, 4])]
#[case::name_gibberish(json!({"name": "abcdefg"}), vec![])]
#[case::combined_filters(json!({"name": "telemetry", "archived": true}), vec![4])]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(
        path = "fixtures/common",
        scripts("plant", "sensor", "plant_telemetry")
    )
)]
async fn test_list_plant(
    #[case] params: Value,
    #[case] mut expected_ids: Vec<i32>,
    #[ignore] pool: PgPool,
) {
    let response = common::server(pool)
        .get("/v1/plant")
        .add_query_params(&params)
        .await;

    response.assert_status_ok();
    let json: Vec<TestPlantListItem> = response.json();
    let mut ids: Vec<i32> = json.iter().map(|item| item.id).collect();
    ids.sort();
    expected_ids.sort();
    assert_eq!(expected_ids, ids);
}

/// Assert plant create endpoint payloads against expected outputs.
#[rstest]
#[case::happy_path(json!({"display_name": "A plant", "lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::CREATED, None)]
#[case::moisture_threshold_greater_than_bounds(json!({"display_name": "A plant", "lower_threshold_perc": 101.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_threshold"))]
#[case::moisture_threshold_lower_than_bounds(json!({"display_name": "A plant", "lower_threshold_perc": -1.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_threshold"))]
#[case::moisture_threshold_incorrect_order(json!({"display_name": "A plant", "lower_threshold_perc": 50.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 30.0}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_threshold"))]
#[case::missing_key(json!({"lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[case::wrong_datatype(json!({"display_name": 1, "lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[sqlx::test(migrator = "MIGRATOR")]
async fn test_create_plant(
    #[case] body: Value,
    #[case] expected_status_code: StatusCode,
    #[case] expected_code: Option<&str>,
    #[ignore] pool: PgPool,
) {
    let response = common::server(pool).post("/v1/plant").json(&body).await;

    response.assert_status(expected_status_code);
    if expected_status_code == StatusCode::CREATED {
        response.assert_json_contains(&body);
    }
    if let Some(code) = expected_code {
        assert_json_contains_code(&response, code);
    }
}

/// Assert plant update endpoint payloads against expected outputs.
#[rstest]
#[case::happy_path_no_fields_changed(json!({"display_name": "A plant", "lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::OK, None)]
#[case::happy_path_all_fields_changed(json!({"display_name": "A plant 2", "lower_threshold_perc": 31.0, "warning_threshold_perc": 41.0, "upper_threshold_perc": 51.0}), StatusCode::OK, None)]
#[case::happy_path_some_fields_changed(json!({"display_name": "A plant 2", "lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::OK, None)]
#[case::moisture_threshold_greater_than_bounds(json!({"display_name": "A plant", "lower_threshold_perc": 100.1, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_threshold"))]
#[case::moisture_threshold_lower_than_bounds(json!({"display_name": "A plant", "lower_threshold_perc": -0.1, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_threshold"))]
#[case::moisture_threshold_incorrect_order(json!({"display_name": "A plant", "lower_threshold_perc": 50.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 30.0}), StatusCode::UNPROCESSABLE_ENTITY, Some("invalid_threshold"))]
#[case::missing_key(json!({"lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[case::wrong_datatype(json!({"display_name": 1, "lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}), StatusCode::UNPROCESSABLE_ENTITY, None)]
#[sqlx::test(migrator = "MIGRATOR")]
async fn test_update_plant(
    #[case] body: Value,
    #[case] expected_status_code: StatusCode,
    #[case] expected_code: Option<&str>,
    #[ignore] pool: PgPool,
) -> Result<(), sqlx::Error> {
    let existing_display_name = "A plant";
    let existing_lower_threshold_perc = 30.0;
    let existing_warning_threshold_perc = 40.0;
    let existing_upper_threshold_perc = 50.0;
    let existing_plant_id = sqlx::query_scalar!(
        r#"
        INSERT INTO
            plant
            (display_name, lower_threshold_perc, warning_threshold_perc, upper_threshold_perc)
        VALUES
            ($1, $2, $3, $4)
        RETURNING
            id
        "#,
        existing_display_name,
        existing_lower_threshold_perc,
        existing_warning_threshold_perc,
        existing_upper_threshold_perc
    )
    .fetch_one(&pool)
    .await?;

    let response = common::server(pool.clone())
        .put(&format!("/v1/plant/{}", existing_plant_id))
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
                display_name,
                lower_threshold_perc,
                warning_threshold_perc,
                upper_threshold_perc
            FROM
                plant
            WHERE
                plant.id = $1
            "#,
            existing_plant_id
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(record.display_name, existing_display_name);
        assert_eq!(record.lower_threshold_perc, existing_lower_threshold_perc);
        assert_eq!(
            record.warning_threshold_perc,
            existing_warning_threshold_perc
        );
        assert_eq!(record.upper_threshold_perc, existing_upper_threshold_perc);
    }
    Ok(())
}

/// Ensure that a provided plant id that does not reference an existing plant returns a not found error.
#[sqlx::test(migrator = "MIGRATOR")]
async fn test_update_plant_nonexistent_id(pool: PgPool) {
    let response = common::server(pool)
        .put("/v1/plant/999")
        .json(&json!({"display_name": "A plant", "lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0}))
        .await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_json_contains_code(&response, "plant_not_found");
}

/// Ensure that the archive status of a plant is changed when updated.
#[rstest]
#[case::archive_active(ACTIVE_PLANT_ID, true, StatusCode::OK)]
#[case::keep_active(ACTIVE_PLANT_ID, false, StatusCode::OK)]
#[case::edit_archived(ARCHIVED_PLANT_ID, true, StatusCode::NOT_FOUND)]
#[case::restore_archived(ARCHIVED_PLANT_ID, false, StatusCode::OK)]
#[sqlx::test(
    migrator = "MIGRATOR",
    fixtures(path = "fixtures/common", scripts("plant"))
)]
async fn test_update_plant_archive_status(
    #[case] id: i32,
    #[case] request_archive_state: bool,
    #[case] expected_status_code: StatusCode,
    #[ignore] pool: PgPool,
) {
    let response = common::server(pool)
        .put(&format!("/v1/plant/{}", id))
        .json(&json!( { "display_name": "A plant", "lower_threshold_perc": 30.0, "warning_threshold_perc": 40.0, "upper_threshold_perc": 50.0, "archived": request_archive_state }))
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
        assert_json_contains_code(&response, "plant_not_found");
    }
}
