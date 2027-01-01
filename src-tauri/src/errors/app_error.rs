use serde::ser::SerializeStruct;

/// Errors returned by commands. The inner text is for the diagnostic log; the
/// frontend receives a stable code and a sentence a user can act on.
#[derive(Debug, Clone, thiserror::Error)]
pub enum AppError {
    #[error("database: {0}")]
    Database(String),
    /// The message is written for the user and is sent as-is.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("the player thread has stopped")]
    Player,
}

impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (code, message) = match self {
            Self::Database(_) => (
                "database",
                "The library database could not be opened or written. Check that the data \
                 directory is writable. Details are in the diagnostic log.",
            ),
            Self::InvalidInput(message) => ("invalid_input", message.as_str()),
            Self::Player => (
                "player",
                "Playback has stopped working. Restart the application.",
            ),
        };
        let mut out = serializer.serialize_struct("AppError", 2)?;
        out.serialize_field("code", code)?;
        out.serialize_field("message", message)?;
        out.end()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "database error");
        Self::Database(error.to_string())
    }
}
