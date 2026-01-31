/// File format for serialisation and deserialisation.
///
/// Supports JSON, YAML, and TOML formats depending on enabled features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
pub enum SerdeFileFormat {
    /// JSON format (requires `serde_json` feature)
    #[cfg(feature = "serde_json")]
    Json,
    /// YAML format (requires `serde_yml` feature)
    #[cfg(feature = "serde_yml")]
    Yaml,
    /// TOML format (requires `toml` feature)
    #[cfg(feature = "toml")]
    Toml,
}

impl SerdeFileFormat {
    /// Returns the first available format based on enabled features.
    ///
    /// Checks in order: JSON, YAML, TOML. Returns an error if no format features are enabled.
    ///
    /// # Errors
    ///
    /// Returns an error if no format features are enabled.
    #[allow(unreachable_code)]
    pub fn try_default() -> Result<Self, crate::SerdeFileFormatError> {
        #[cfg(feature = "serde_json")]
        return Ok(Self::Json);

        #[cfg(feature = "serde_yml")]
        return Ok(Self::Yaml);

        #[cfg(feature = "toml")]
        return Ok(Self::Toml);

        #[cfg(not(any(feature = "serde_json", feature = "serde_yml", feature = "toml")))]
        return Err(crate::SerdeFileFormatError::NoFormatFeatures);

        unreachable!()
    }

    /// Infers the file format from a path's extension.
    ///
    /// Recognises `.json`, `.yaml`/`.yml`, and `.toml` extensions (case-insensitive).
    ///
    /// # Returns
    ///
    /// - `Some(format)` if the extension matches a supported format
    /// - `None` if the extension is unrecognised or missing
    ///
    /// # Examples
    ///
    /// ```
    /// use serde_file_formats::SerdeFileFormat;
    ///
    /// assert_eq!(
    ///     SerdeFileFormat::from_file_extension("config.json"),
    ///     Some(SerdeFileFormat::Json)
    /// );
    /// assert_eq!(SerdeFileFormat::from_file_extension("data"), None);
    /// ```
    pub fn from_file_extension(path: impl AsRef<std::path::Path>) -> Option<Self> {
        path.as_ref()
            .extension()
            .and_then(|x| x.to_str())
            .and_then(|x| match x.to_lowercase().as_str() {
                #[cfg(feature = "serde_json")]
                "json" => Some(Self::Json),
                #[cfg(feature = "serde_yml")]
                "yaml" | "yml" => Some(Self::Yaml),
                #[cfg(feature = "toml")]
                "toml" => Some(Self::Toml),
                _ => None,
            })
    }

    /// Infers format from extension, falling back to the default format.
    ///
    /// Attempts to detect the format from the file extension first. If that fails,
    /// returns the first available format.
    ///
    /// # Errors
    ///
    /// Returns an error if no format features are enabled.
    pub fn from_file_extension_or_try_default(
        path: impl AsRef<std::path::Path>,
    ) -> Result<Self, crate::SerdeFileFormatError> {
        Self::from_file_extension(&path).map_or_else(Self::try_default, Ok)
    }

    /// Deserialises a value from a byte slice.
    ///
    /// # Errors
    ///
    /// Returns an error if deserialisation fails or no format features are enabled.
    pub fn deserialize_from_slice<'de, T: serde::Deserialize<'de>>(
        &self,
        #[allow(unused)] slice: &'de [u8],
    ) -> Result<T, crate::SerdeFileFormatError> {
        Ok(match self {
            #[cfg(feature = "serde_json")]
            SerdeFileFormat::Json => serde_json::from_slice(slice)?,
            #[cfg(feature = "serde_yml")]
            SerdeFileFormat::Yaml => serde_yml::from_slice(slice)?,
            #[cfg(feature = "toml")]
            SerdeFileFormat::Toml => {
                toml::from_slice(slice).map_err(crate::TomlSerdeFileFormatError::from)?
            }
            #[cfg(not(any(feature = "serde_json", feature = "serde_yml", feature = "toml")))]
            _ => Err(crate::SerdeFileFormatError::NoFormatFeatures)?,
        })
    }

    /// Deserialises a value from a file.
    ///
    /// Reads the entire file into memory before deserialising.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or deserialisation fails.
    pub fn deserialize_from_file<T: serde::de::DeserializeOwned>(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> Result<T, crate::SerdeFileFormatError> {
        self.deserialize_from_slice(&std::fs::read(&path)?)
    }

    /// Serialises a value to a string.
    ///
    /// Uses pretty-printing where available (JSON and TOML).
    ///
    /// # Errors
    ///
    /// Returns an error if serialisation fails or no format features are enabled.
    pub fn serialize_to_string<T: serde::Serialize>(
        &self,
        #[allow(unused)] value: &T,
    ) -> Result<String, crate::SerdeFileFormatError> {
        Ok(match self {
            #[cfg(feature = "serde_json")]
            SerdeFileFormat::Json => serde_json::to_string_pretty(value)?,
            #[cfg(feature = "serde_yml")]
            SerdeFileFormat::Yaml => serde_yml::to_string(value)?,
            #[cfg(feature = "toml")]
            SerdeFileFormat::Toml => {
                toml::to_string_pretty(value).map_err(crate::TomlSerdeFileFormatError::from)?
            }
            #[cfg(not(any(feature = "serde_json", feature = "serde_yml", feature = "toml")))]
            _ => Err(crate::SerdeFileFormatError::NoFormatFeatures)?,
        })
    }

    /// Serialises a value to a file.
    ///
    /// Creates the file if it doesn't exist, or overwrites it if it does.
    ///
    /// # Errors
    ///
    /// Returns an error if serialisation fails or the file cannot be written.
    pub fn serialize_to_file<T: serde::Serialize>(
        &self,
        value: &T,
        path: impl AsRef<std::path::Path>,
    ) -> Result<&Self, crate::SerdeFileFormatError> {
        std::fs::write(path, self.serialize_to_string(value)?)?;

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_file_extension_should_work() {
        for (path, expected) in [
            ("config.json", Some(SerdeFileFormat::Json)),
            ("config.yaml", Some(SerdeFileFormat::Yaml)),
            ("config.yml", Some(SerdeFileFormat::Yaml)),
            ("config.toml", Some(SerdeFileFormat::Toml)),
            ("config.unknown", None),
        ] {
            assert_eq!(SerdeFileFormat::from_file_extension(path), expected);
        }
    }
}
