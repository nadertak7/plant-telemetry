use axum::http::StatusCode;
use thiserror::Error;

use crate::error::AppError;

#[derive(Error, Debug)]
pub enum PlantError {
    #[error("the provided plant id does not exist: {}", id)]
    PlantNotFound { id: i32 },
    #[error("the provided plant id does not exist or is archived: {}", id)]
    PlantNotFoundOrArchived { id: i32 },
    #[error("thresholds must be a valid percentage (0-100) and in the correct order")]
    InvalidThreshold,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<PlantError> for AppError {
    fn from(err: PlantError) -> Self {
        let (status, code) = match err {
            PlantError::PlantNotFound { .. } | PlantError::PlantNotFoundOrArchived { .. } => {
                (StatusCode::NOT_FOUND, "plant_not_found")
            }
            PlantError::InvalidThreshold => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_threshold"),
            PlantError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        };
        AppError {
            status,
            code,
            message: err.to_string(),
        }
    }
}
