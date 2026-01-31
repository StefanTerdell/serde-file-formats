/// Error type for serialisation and deserialisation operations.
#[derive(Debug, thiserror::Error)]
pub enum SerdeFileFormatError {
    /// JSON serialisation/deserialisation error
    #[cfg(feature = "serde_json")]
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// YAML serialisation/deserialisation error
    #[error(transparent)]
    #[cfg(feature = "serde_yml")]
    Yaml(#[from] serde_yml::Error),
    /// TOML serialisation/deserialisation error
    #[cfg(feature = "toml")]
    #[error(transparent)]
    Toml(#[from] TomlSerdeFileFormatError),
    /// I/O error (e.g., file not found, permission denied)
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// No format features are enabled
    #[cfg(not(any(feature = "serde_json", feature = "serde_yml", feature = "toml")))]
    #[error("No format features enabled")]
    NoFormatFeatures,
}

/// TOML-specific error type.
///
/// Wraps both deserialisation and serialisation errors from the `toml` crate.
#[cfg(feature = "toml")]
#[derive(Debug, thiserror::Error)]
pub enum TomlSerdeFileFormatError {
    /// TOML deserialisation error
    #[error(transparent)]
    De(#[from] toml::de::Error),
    /// TOML serialisation error
    #[error(transparent)]
    Ser(#[from] toml::ser::Error),
}
