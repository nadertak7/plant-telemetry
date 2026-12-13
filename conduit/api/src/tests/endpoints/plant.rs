use axum_test::expect_json;
use rstest::rstest;
use serde::Deserialize;
use serde_json::{Value, json};
use shared::db::MIGRATOR;
use sqlx::PgPool;

use crate::tests::endpoints::common;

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
#[sqlx::test(migrator = "MIGRATOR", fixtures("plant", "sensor", "plant_telemetry"))]
async fn test_view_plant(#[case] id: i32, #[case] expected_json: Value, #[ignore] pool: PgPool) {
    let response = common::server(pool).get(&format!("/v1/plant/{}", id)).await;

    response
        .assert_status_ok()
        .assert_json_contains(&json!({"id": id}))
        .assert_json_contains(&expected_json);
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
#[sqlx::test(migrator = "MIGRATOR", fixtures("plant", "sensor", "plant_telemetry"))]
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
