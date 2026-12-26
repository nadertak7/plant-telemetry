use axum::http::StatusCode;
use thiserror::Error;

use crate::error::AppError;

#[derive(Error, Debug)]
pub enum SensorError {
    #[error("the provided plant id does not exist: {}", id)]
    PlantNotFound { id: i32 },
    #[error("the provided sensor id does not exist: {}", id)]
    SensorNotFound { id: i32 },
    #[error("the provided sensor id does not exist or is archived: {}", id)]
    SensorNotFoundOrArchived { id: i32 },
    #[error(
        "the wet adc value {} must be less than dry adc value {}",
        wet_adc,
        dry_adc
    )]
    InvalidAdc { dry_adc: u16, wet_adc: u16 },
    #[error("topic already exists: {}", topic)]
    DuplicateTopic { topic: String },
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<SensorError> for AppError {
    fn from(err: SensorError) -> Self {
        let (status, code) = match err {
            SensorError::PlantNotFound { .. } => {
                (StatusCode::UNPROCESSABLE_ENTITY, "invalid_plant")
            }
            SensorError::SensorNotFound { .. } | SensorError::SensorNotFoundOrArchived { .. } => {
                (StatusCode::NOT_FOUND, "sensor_not_found")
            }
            SensorError::InvalidAdc { .. } => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_adc"),
            SensorError::DuplicateTopic { .. } => (StatusCode::CONFLICT, "duplicate_topic"),
            SensorError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        };
        AppError {
            status,
            code,
            message: err.to_string(),
        }
    }
}
