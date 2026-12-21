use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    User(String),
    #[error("{0}")]
    Env(String),
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{0}")]
    Internal(String),
    #[error("{command} exited with status {code}")]
    Subprocess { command: String, code: u8 },
}

impl AppError {
    pub fn user(message: impl Into<String>) -> Self {
        Self::User(message.into())
    }

    pub fn env(message: impl Into<String>) -> Self {
        Self::Env(message.into())
    }

    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }

    pub fn subprocess(command: impl Into<String>, code: u8) -> Self {
        Self::Subprocess {
            command: command.into(),
            code,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::User(_) => 1,
            Self::Env(_) => 2,
            Self::Io { .. } | Self::Internal(_) => 3,
            Self::Subprocess { code, .. } => *code,
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;
