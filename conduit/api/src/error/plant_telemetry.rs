use chrono::{DateTime, Utc};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PlantTelemetryReadError {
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
