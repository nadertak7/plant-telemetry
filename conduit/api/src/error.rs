use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::error::{
    plant::PlantMutateError, plant_telemetry::PlantTelemetryReadError, sensor::SensorMutateError,
};

pub mod plant;
pub mod plant_telemetry;
pub mod sensor;

pub enum AppError {
    NotFound(String),
    Internal(String),
    Conflict(String),
    Unprocessable(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::Unprocessable(msg) => (StatusCode::UNPROCESSABLE_ENTITY, msg),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            AppError::Internal(msg) => {
                tracing::error!("internal error: {msg}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "something went wrong".to_string(),
                )
            }
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => AppError::NotFound("resource not found".into()),
            _ => AppError::Internal(err.to_string()),
        }
    }
}

impl From<SensorMutateError> for AppError {
    fn from(err: SensorMutateError) -> Self {
        match err {
            SensorMutateError::DuplicateTopic { .. } => AppError::Conflict(err.to_string()),
            SensorMutateError::InvalidAdc { .. } | SensorMutateError::PlantNotFound { .. } => {
                AppError::Unprocessable(err.to_string())
            }
            SensorMutateError::SensorNotFound { .. } => AppError::NotFound(err.to_string()),
            SensorMutateError::Database(_) => AppError::Internal(err.to_string()),
        }
    }
}

impl From<PlantMutateError> for AppError {
    fn from(err: PlantMutateError) -> Self {
        match err {
            PlantMutateError::PlantNotFound { .. } => AppError::NotFound(err.to_string()),
            PlantMutateError::InvalidThreshold => AppError::Unprocessable(err.to_string()),
            PlantMutateError::Database(_) => AppError::Internal(err.to_string()),
        }
    }
}

impl From<PlantTelemetryReadError> for AppError {
    fn from(err: PlantTelemetryReadError) -> Self {
        AppError::Unprocessable(err.to_string())
    }
}
