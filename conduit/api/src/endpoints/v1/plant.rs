use axum::Json;
use axum::extract::{Path, Query, State};
use axum::{Router, routing::get};
use std::sync::Arc;

use crate::error::AppError;
use crate::schema::plant::{PlantListParameters, PlantRead, PlantRecord};
use crate::{AppState, dao};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/plant/{id}", get(read))
        .route("/plant", get(list))
}

/// Get plant details from a provided id.
pub async fn read(
    Path(id): Path<i32>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<PlantRead>, AppError> {
    let plant: PlantRecord = dao::plant::get_plant_by_id(id, &state.db)
        .await?
        .ok_or(AppError::NotFound("resource not found".to_string()))?;
    Ok(Json(plant.into()))
}

/// List plants matching the given parameters.
pub async fn list(
    Query(params): Query<PlantListParameters>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PlantRead>>, AppError> {
    let plants: Vec<PlantRead> = dao::plant::get_plant_list(params, &state.db)
        .await?
        .into_iter()
        .map(PlantRead::from)
        .collect();
    Ok(Json(plants))
}
