use thiserror::Error;

#[derive(Error, Debug)]
pub enum PipelineRunnerError {
     #[error("pipeline step failed: step_name={step_name}, message={message}")]
    StepFailed {
        step_name: String,
        message: String,
    },

    #[error("pipeline data is missing required value: {required_value}")]
    MissingRequiredValue {
        required_value: String,
    },

    #[error("input/output error: {message}")]
    InputOutput {
        message: String,
    },
    #[error("unknown pipeline runner error occurred: {0}")]
    Unknown(String),
}

pub type PipelineRunnerResult<T> = Result<T, PipelineRunnerError>;

impl PipelineRunnerError {
    pub fn step_failed(step_name: impl Into<String>, message: impl Into<String>) -> Self {
        Self::StepFailed {
            step_name: step_name.into(),
            message: message.into(),
        }
    }

    pub fn missing_required_value(required_value: impl Into<String>) -> Self {
        Self::MissingRequiredValue {
            required_value: required_value.into(),
        }
    }

    pub fn input_output(message: impl Into<String>) -> Self {
        Self::InputOutput {
            message: message.into(),
        }
    }
}