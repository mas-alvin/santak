//! Typed error definitions for Santak core modules.

use thiserror::Error;

/// Unified error type across Santak models, services, and state transitions.
#[derive(Debug, Error)]
pub enum SantakError {
    /// Failed while parsing or normalizing a URL or custom URI scheme.
    #[error("invalid URL or URI scheme: {0}")]
    InvalidUrl(String),

    /// Failed while initializing or querying local SQLite persistence.
    #[error("storage error: {0}")]
    Storage(#[from] rusqlite::Error),

    /// Failed while reading or writing configuration files.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Failed while serializing or deserializing JSON payloads.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Failed while issuing an HTTP request or streaming a download.
    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),

    /// Referenced tab, bookmark, or download identifier does not exist.
    #[error("{kind} not found: {id}")]
    NotFound { kind: &'static str, id: String },

    /// Invalid state transition or constraint violation (e.g., closing last tab disallowed).
    #[error("invalid state operation: {0}")]
    InvalidState(String),

    /// Failed to compile or evaluate AdBlock rules.
    #[error("adblock engine error: {0}")]
    AdBlock(String),
}

/// Convenience alias for fallible Santak operations.
pub type Result<T> = std::result::Result<T, SantakError>;
