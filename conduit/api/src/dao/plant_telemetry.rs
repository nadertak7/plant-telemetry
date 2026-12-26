use sqlx::PgPool;

use crate::schema::plant_telemetry::{PlantTelemetryReadParamsValidated, PlantTelemetryRecord};

pub async fn get_plant_telemetry_by_plant_id(
    plant_id: i32,
    params: PlantTelemetryReadParamsValidated,
    db: &PgPool,
) -> Result<Vec<PlantTelemetryRecord>, sqlx::Error> {
    sqlx::query_as!(
        PlantTelemetryRecord,
        r#"
        SELECT
            plant_telemetry.id,
            plant_telemetry.adc,
            plant_telemetry.moisture_perc,
            plant_telemetry.recorded_at,
            plant_telemetry.created_at,
            plant_telemetry.sensor_id,
            sensor.topic "sensor_topic"
        FROM
            plant_telemetry
        INNER JOIN
            sensor
            ON sensor.id = plant_telemetry.sensor_id
        WHERE
            plant_telemetry.plant_id = $1
            AND plant_telemetry.recorded_at BETWEEN $2 AND $3
        ORDER BY
            CASE WHEN $4 = 'ASC' THEN recorded_at END ASC,
            CASE WHEN $4 = 'DESC' THEN recorded_at END DESC
        "#,
        plant_id,
        params.from,
        params.to,
        params.order_by.repr()
    )
    .fetch_all(db)
    .await
}
