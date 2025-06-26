use thiserror::Error;

/// Result type used throughout LightningMD
pub type LMDResult<T> = Result<T, LMDError>;

/// Error types for LightningMD operations
#[derive(Error, Debug)]
pub enum LMDError {
    #[error("Parse error at line {line}, column {column}: {message}")]
    ParseError {
        line: usize,
        column: usize,
        message: String,
    },

    #[error("Render error: {message}")]
    RenderError { message: String },

    #[error("Plugin error in '{plugin}': {message}")]
    PluginError { plugin: String, message: String },

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Configuration error: {message}")]
    ConfigError { message: String },

    #[error("Processing error: {message}")]
    ProcessingError { message: String },

    #[error("Format error: {0}")]
    FormatError(#[from] std::fmt::Error),
}

impl LMDError {
    pub fn parse_error(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self::ParseError {
            line,
            column,
            message: message.into(),
        }
    }

    pub fn render_error(message: impl Into<String>) -> Self {
        Self::RenderError {
            message: message.into(),
        }
    }

    pub fn plugin_error(plugin: impl Into<String>, message: impl Into<String>) -> Self {
        Self::PluginError {
            plugin: plugin.into(),
            message: message.into(),
        }
    }

    pub fn config_error(message: impl Into<String>) -> Self {
        Self::ConfigError {
            message: message.into(),
        }
    }

    pub fn processing_error(message: impl Into<String>) -> Self {
        Self::ProcessingError {
            message: message.into(),
        }
    }

    /// Helper to convert std::fmt::Error to LMDError with context
    pub fn format_error(context: impl Into<String>) -> Self {
        Self::RenderError {
            message: format!("Format error: {}", context.into()),
        }
    }

    /// Helper for rendering errors with context
    pub fn render_context(context: impl Into<String>, source: impl std::fmt::Display) -> Self {
        Self::RenderError {
            message: format!("{}: {}", context.into(), source),
        }
    }
}