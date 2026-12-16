use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};

use crate::{
    AppState, dao,
    error::{AppError, plant::PlantError},
    schema::plant_telemetry::{
        PlantTelemetryPlant, PlantTelemetryRead, PlantTelemetryReadParams,
        PlantTelemetryReadParamsValidated,
    },
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/plant-telemetry/{plant_id}", get(read))
}

/// Get plant telemetry records for a plant id.
async fn read(
    Path(plant_id): Path<i32>,
    Query(params): Query<PlantTelemetryReadParams>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PlantTelemetryRead>>, AppError> {
    let validated_params: PlantTelemetryReadParamsValidated = params.try_into()?;
    let plant = dao::plant::get_plant_by_id(plant_id, &state.db)
        .await?
        .ok_or(PlantError::PlantNotFound { id: plant_id })?;
    let plant_detail = PlantTelemetryPlant {
        id: plant_id,
        display_name: plant.display_name,
    };
    let plant_telemetry = dao::plant_telemetry::get_plant_telemetry_by_plant_id(
        plant_id,
        validated_params,
        &state.db,
    )
    .await?
    .into_iter()
    .map(|pt| (pt, plant_detail.clone()).into())
    .collect();
    Ok(Json(plant_telemetry))
}
