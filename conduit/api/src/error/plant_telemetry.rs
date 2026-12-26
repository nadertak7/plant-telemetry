use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use thiserror::Error;

use crate::error::AppError;

#[derive(Error, Debug)]
pub enum PlantTelemetryError {
    #[error(
        "from date {} and to date {} must be no more than 5 days apart",
        from,
        to
    )]
    InvalidDateRange {
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    },
    #[error("from date {} must be earlier than to date {}", from, to)]
    InvalidDateOrder {
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    },
}

impl From<PlantTelemetryError> for AppError {
    fn from(err: PlantTelemetryError) -> Self {
        let code = match err {
            PlantTelemetryError::InvalidDateOrder { .. } => "invalid_date_order",
            PlantTelemetryError::InvalidDateRange { .. } => "invalid_date_range",
        };
        AppError {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            code,
            message: err.to_string(),
        }
    }
}
