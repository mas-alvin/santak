//! Clean-room core architecture for **Santak** (mobile-first & multi-platform browser).
//!
//! Organized strictly into four layers:
//! - [`models`]: Immutable domain schemas, color/layout tokens, and typed errors.
//! - [`services`]: SQLite persistence, AdBlock filtering, deep-link routing, UA builder, and downloader.
//! - [`state`]: Pure unidirectional state engine (`AppState`, `BrowserAction`) with Incognito isolation.
//! - [`ui`]: Mobile-first UI blueprint metrics, theme tokens, and projection view-models.

pub mod models;
pub mod services;
pub mod state;
pub mod ui;

pub use models::error::{Result, SantakError};
pub use state::actions::BrowserAction;
pub use state::browser::AppState;
