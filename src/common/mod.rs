pub mod api_response;
pub mod catchers;
pub mod errors;
pub mod health;
pub mod result;
pub mod utils;

// Re-export common types for convenience
pub use errors::AppError;
pub use result::Result;
