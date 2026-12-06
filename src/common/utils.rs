use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Generates a UUID v4 string.
pub fn generate_uuid() -> String {
    Uuid::new_v4().to_string()
}

/// Formats the current UTC timestamp.
pub fn current_timestamp() -> DateTime<Utc> {
    Utc::now()
}

/// Truncate a path to the last segment (e.g., "/users/123" -> "users").
pub fn get_entity_name(path: &str) -> Option<&str> {
    if let Some(p) = path.strip_prefix('/') {
        p.split('/').next()
    } else {
        None
    }
}
