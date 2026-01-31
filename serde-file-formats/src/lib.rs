//! A unified interface for serialising and deserialising Rust structs to multiple file formats.
//!
//! This crate provides a simple way to read and write serialisable types to JSON, YAML, and TOML
//! files, with automatic format detection based on file extensions.
//!
//! # Examples
//!
//! ## Automatic format detection
//!
//! ```no_run
//! use serde::{Deserialize, Serialize};
//! use serde_file_formats::*;
//!
//! #[derive(Serialize, Deserialize)]
//! struct Config {
//!     name: String,
//!     port: u16,
//! }
//!
//! # fn main() -> Result<(), SerdeFileFormatError> {
//! let config = Config {
//!     name: "app".to_string(),
//!     port: 8080,
//! };
//!
//! // Format inferred from .json extension
//! config.to_file("config.json")?;
//! let loaded = Config::from_file("config.json")?;
//! # Ok(())
//! # }
//! ```
//!
//! ## Explicit format specification
//!
//! ```no_run
//! # use serde::{Deserialize, Serialize};
//! # use serde_file_formats::*;
//! # #[derive(Serialize, Deserialize)]
//! # struct Config { name: String }
//! # fn main() -> Result<(), SerdeFileFormatError> {
//! # let config = Config { name: "app".to_string() };
//! // Write as JSON regardless of file extension
//! config.to_file_with_format("settings", SerdeFileFormat::Json)?;
//! let loaded = Config::from_file_with_format("settings", SerdeFileFormat::Json)?;
//! # Ok(())
//! # }
//! ```
//!
//! # Features
//!
//! - `serde_json`: JSON support (enabled by default)
//! - `serde_yml`: YAML support (enabled by default)
//! - `toml`: TOML support (enabled by default)
//! - `clap`: Adds `clap::ValueEnum` derive to [`SerdeFileFormat`]
//! - `schemars`: Adds `schemars::JsonSchema` derive to [`SerdeFileFormat`]

mod error;
mod format;
mod traits;

pub use error::*;
pub use format::*;
pub use traits::*;
