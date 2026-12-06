use crate::common::AppError;

/// Common Result type alias.
pub type Result<T, E = AppError> = std::result::Result<T, E>;
