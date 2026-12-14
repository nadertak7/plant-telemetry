use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::{
    error::plant::PlantMutateError,
    schema::plant::{PlantCreate, PlantListParameters, PlantRecord, PlantUpdate},
};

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
    query_base
        .push(" WHERE plant.id = ")
        .push_bind(id)
        .build_query_as::<PlantRecord>()
        .fetch_optional(db)
        .await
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
    query_base
        .build_query_as::<PlantRecord>()
        .fetch_all(db)
        .await
}

fn handle_mutate_result<T>(result: Result<T, sqlx::Error>) -> Result<T, PlantMutateError> {
    match result {
        Ok(v) => Ok(v),
        Err(e) => {
            if let Some(db_error) = e.as_database_error()
                && db_error.constraint() == Some("ck_plant_lower_warning_upper_threshold_perc")
            {
                return Err(PlantMutateError::InvalidThreshold);
            };
            Err(PlantMutateError::Database(e))
        }
    }
}

pub async fn create_plant(
    payload: &PlantCreate,
    db: &PgPool,
) -> Result<PlantRecord, PlantMutateError> {
    let result = sqlx::query_scalar!(
        r#"
        INSERT INTO
            plant
            (display_name, lower_threshold_perc, warning_threshold_perc, upper_threshold_perc)
        VALUES
            ($1, $2, $3, $4)
        RETURNING
            id
        "#,
        payload.display_name,
        payload.lower_threshold_perc,
        payload.warning_threshold_perc,
        payload.upper_threshold_perc
    )
    .fetch_one(db)
    .await;
    let id = handle_mutate_result(result)?;
    get_plant_by_id(id, db)
        .await?
        .ok_or(sqlx::Error::RowNotFound.into())
}

pub async fn update_plant(
    payload: &PlantUpdate,
    db: &PgPool,
    id: i32,
) -> Result<PlantRecord, PlantMutateError> {
    let result = sqlx::query!(
        r#"
        UPDATE
            plant
        SET
            display_name = $2,
            lower_threshold_perc = $3,
            warning_threshold_perc = $4,
            upper_threshold_perc = $5,
            updated_at = NOW(),
            archived_at = CASE
                WHEN $6
                THEN COALESCE(archived_at, NOW())
                ELSE NULL
            END
            WHERE
                id = $1
                AND (archived_at IS NULL OR NOT $6)
        "#,
        id,
        payload.display_name,
        payload.lower_threshold_perc,
        payload.warning_threshold_perc,
        payload.upper_threshold_perc,
        payload.archived
    )
    .execute(db)
    .await;
    let result = handle_mutate_result(result)?;
    if result.rows_affected() == 0 {
        return Err(PlantMutateError::PlantNotFound { id });
    }
    get_plant_by_id(id, db)
        .await?
        .ok_or(sqlx::Error::RowNotFound.into())
}
