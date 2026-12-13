use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::schema::plant::{PlantListParameters, PlantRecord};

fn query_base() -> QueryBuilder<Postgres> {
    QueryBuilder::new(
        r#"
        SELECT
            plant.id,
            plant.display_name,
            plant.lower_threshold_perc,
            plant.warning_threshold_perc,
            plant.upper_threshold_perc,
            plant.created_at,
            plant.updated_at,
            plant.archived_at,
            last_reading.recorded_at "last_reading_recorded_at",
            last_reading.adc "last_reading_adc",
            last_reading.moisture_perc "last_reading_moisture_perc"
        FROM
            plant
        LEFT JOIN LATERAL (
            SELECT
                recorded_at,
                adc,
                moisture_perc
            FROM
                plant_telemetry
            WHERE
                plant_telemetry.plant_id = plant.id
            ORDER BY
                recorded_at DESC,
                id DESC
            LIMIT 1
        ) "last_reading" ON TRUE
        "#,
    )
}

pub async fn get_plant_by_id(id: i32, db: &PgPool) -> Result<Option<PlantRecord>, sqlx::Error> {
    let mut query_base = query_base();
    Ok(query_base
        .push(" WHERE plant.id = ")
        .push_bind(id)
        .build_query_as::<PlantRecord>()
        .fetch_optional(db)
        .await?)
}

pub async fn get_plant_list(
    parameters: PlantListParameters,
    db: &PgPool,
) -> Result<Vec<PlantRecord>, sqlx::Error> {
    let mut query_base = query_base();
    query_base.push(" WHERE TRUE");
    if let Some(name) = parameters.name {
        query_base
            .push(" AND plant.display_name ILIKE ")
            .push_bind(format!("%{}%", name));
    }
    if let Some(archived) = parameters.archived {
        if !archived {
            query_base.push(" AND plant.archived_at IS NULL ");
        } else {
            query_base.push(" AND plant.archived_at IS NOT NULL ");
        }
    }
    Ok(query_base
        .build_query_as::<PlantRecord>()
        .fetch_all(db)
        .await?)
}
