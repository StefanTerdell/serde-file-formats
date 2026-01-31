#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
pub enum SerdeFileFormat {
    #[cfg(feature = "serde_json")]
    Json,
    #[cfg(feature = "serde_yml")]
    Yaml,
    #[cfg(feature = "toml")]
    Toml,
}

impl SerdeFileFormat {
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

    pub fn from_file_extension_or_try_default(
        path: impl AsRef<std::path::Path>,
    ) -> Result<Self, crate::SerdeFileFormatError> {
        Self::from_file_extension(&path).map_or_else(Self::try_default, Ok)
    }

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

    pub fn deserialize_from_file<T: serde::de::DeserializeOwned>(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> Result<T, crate::SerdeFileFormatError> {
        self.deserialize_from_slice(&std::fs::read(&path)?)
    }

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
