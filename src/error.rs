use thiserror::Error;

#[derive(Error, Debug)]
pub enum CuaError {
    #[error("Screebshot capture failed: {0}")]
    ScreenshotFailed(String),

    #[error("API request failed: {0}")]
    ApiError(String),

    #[error("Failed to parse action: {0}")]
    ParseError(String),

    #[error("Missing API key: set GEMINI_API_KEY enviorment variable")]
    MissingApiKey,

    #[error("Execution failed: {0}")]
    ExecutionError(String),
}
