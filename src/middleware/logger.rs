// Logger middleware implementation (placeholder)
use tracing::info;

pub struct Logger;

impl Logger {
    pub fn request_start(request: &rocket::Request<'_>) -> String {
        let method = request.method().to_string();
        let path = request.uri().path();
        info!("Incoming request: {} {}", method, path);
        path.to_string()
    }

    pub fn request_end(path: &str, status_code: u16) {
        info!("Request completed: {} -> {:?}", path, status_code);
    }
}
