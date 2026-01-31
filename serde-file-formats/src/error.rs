#[derive(Debug, thiserror::Error)]
pub enum SerdeFileFormatError {
    #[cfg(feature = "serde_json")]
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    #[cfg(feature = "serde_yml")]
    Yaml(#[from] serde_yml::Error),
    #[cfg(feature = "toml")]
    #[error(transparent)]
    Toml(#[from] TomlSerdeFileFormatError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[cfg(not(any(feature = "serde_json", feature = "serde_yml", feature = "toml")))]
    #[error("No format features enabled")]
    NoFormatFeatures,
}

#[cfg(feature = "toml")]
#[derive(Debug, thiserror::Error)]
pub enum TomlSerdeFileFormatError {
    #[error(transparent)]
    De(#[from] toml::de::Error),
    #[error(transparent)]
    Ser(#[from] toml::ser::Error),
}
