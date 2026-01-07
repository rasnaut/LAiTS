use thiserror::Error;

#[derive(Debug, Error)]
pub enum PipelineConfigurationError {
    #[error("configuration file not found: path={path}")]
    FileNotFound {
        path: String,
    },

    #[error("failed to read configuration file: path={path}, message={message}")]
    ReadFailed {
        path: String,
        message: String,
    },

    #[error("configuration is invalid: message={message}")]
    InvalidConfiguration {
        message: String,
    },
    #[error("unknown configuration error occurred: {0}")]
    Unknown(String),
}

pub type PipelineConfigurationResult<T> = Result<T, PipelineConfigurationError>;

impl PipelineConfigurationError {
    pub fn configuration_file_not_found(path: impl Into<String>) -> Self {
        Self::FileNotFound { path: path.into() }
    }

    pub fn read_configuration_failed(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self::ReadFailed {
            path: path.into(),
            message: message.into(),
        }
    }

    pub fn invalid_configuration(message: impl Into<String>) -> Self {
        Self::InvalidConfiguration {
            message: message.into(),
        }
    }
}
