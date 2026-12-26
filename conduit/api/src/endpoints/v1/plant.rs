use axum::Json;
use axum::extract;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Router, routing::get};
use std::sync::Arc;

use crate::error::AppError;
use crate::error::plant::PlantError;
use crate::schema::plant::PlantCreate;
use crate::schema::plant::PlantUpdate;
use crate::schema::plant::{PlantListParameters, PlantRead, PlantRecord};
use crate::{AppState, dao};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/plant/{id}", get(read).put(update))
        .route("/plant", get(list).post(create))
}

/// Get plant details from a provided id.
pub async fn read(
    Path(id): Path<i32>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<PlantRead>, AppError> {
    let plant: PlantRecord = dao::plant::get_plant_by_id(id, &state.db)
        .await?
        .ok_or(PlantError::PlantNotFound { id })?;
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

/// Create a plant from a given payload.
pub async fn create(
    State(state): State<Arc<AppState>>,
    extract::Json(payload): Json<PlantCreate>,
) -> Result<(StatusCode, Json<PlantRead>), AppError> {
    let plant = dao::plant::create_plant(&payload, &state.db).await?;
    Ok((StatusCode::CREATED, Json(plant.into())))
}

/// Update an existing plant id with a given payload.
pub async fn update(
    Path(id): Path<i32>,
    State(state): State<Arc<AppState>>,
    extract::Json(payload): Json<PlantUpdate>,
) -> Result<(StatusCode, Json<PlantRead>), AppError> {
    let plant = dao::plant::update_plant(&payload, &state.db, id).await?;
    Ok((StatusCode::OK, Json(plant.into())))
}
