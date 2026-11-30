use thiserror::Error;

#[derive(Debug, Error)]
pub enum UngravityError {
    #[error("invalid profile or template name '{0}': use only letters, numbers, '.', '-', '_'")]
    InvalidName(String),

    #[error("profile '{0}' already exists")]
    ProfileAlreadyExists(String),

    #[error("profile '{0}' does not exist")]
    ProfileNotFound(String),

    #[error("template '{0}' already exists")]
    TemplateAlreadyExists(String),

    #[error("template '{0}' does not exist")]
    TemplateNotFound(String),

    #[error("Antigravity IDE application not found on this system")]
    AppNotFound,

    #[error("'agy' CLI was not found in PATH")]
    AgyCliNotFound,

    #[error("keychain operation failed: {0}")]
    KeychainError(String),

    #[error("command execution failed: {0}")]
    CommandFailed(String),

    #[error("unsupported operation on this platform: {0}")]
    UnsupportedPlatform(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, UngravityError>;
