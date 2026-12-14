use thiserror::Error;

#[derive(Error, Debug)]
pub enum PlantMutateError {
    #[error("the provided plant id does not exist or is archived: {}", id)]
    PlantNotFound { id: i32 },
    #[error("thresholds must be a valid percentage (0-100) and in the correct order")]
    InvalidThreshold,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}
