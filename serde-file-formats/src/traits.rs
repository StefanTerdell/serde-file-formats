/// Extension trait for serialising types to files.
///
/// Automatically implemented for all types that implement [`serde::Serialize`].
pub trait SerializeToFile: serde::Serialize + Sized {
    /// Serialises the value to a file, inferring the format from the extension.
    ///
    /// If the extension cannot be recognised, falls back to the default format.
    ///
    /// # Errors
    ///
    /// Returns an error if the format cannot be inferred, serialisation fails,
    /// or the file cannot be written.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use serde::Serialize;
    /// use serde_file_formats::*;
    ///
    /// #[derive(Serialize)]
    /// struct Config { port: u16 }
    ///
    /// # fn main() -> Result<(), SerdeFileFormatError> {
    /// let config = Config { port: 8080 };
    /// config.to_file("config.json")?;
    /// # Ok(())
    /// # }
    /// ```
    fn to_file(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> Result<&Self, crate::SerdeFileFormatError> {
        self.to_file_with_format(
            &path,
            crate::SerdeFileFormat::from_file_extension_or_try_default(&path)?,
        )
    }

    /// Serialises the value to a file using an explicit format.
    ///
    /// # Errors
    ///
    /// Returns an error if serialisation fails or the file cannot be written.
    fn to_file_with_format(
        &self,
        path: impl AsRef<std::path::Path>,
        format: crate::SerdeFileFormat,
    ) -> Result<&Self, crate::SerdeFileFormatError> {
        format.serialize_to_file(self, path).map(|_| self)
    }
}

impl<T: serde::Serialize + Sized> SerializeToFile for T {}

/// Extension trait for deserialising types from files.
///
/// Automatically implemented for all types that implement [`serde::de::DeserializeOwned`].
pub trait DeserializeFromFile: serde::de::DeserializeOwned {
    /// Deserialises a value from a file, inferring the format from the extension.
    ///
    /// If the extension cannot be recognised, falls back to the default format.
    ///
    /// # Errors
    ///
    /// Returns an error if the format cannot be inferred, the file cannot be read,
    /// or deserialisation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use serde::Deserialize;
    /// use serde_file_formats::*;
    ///
    /// #[derive(Deserialize)]
    /// struct Config { port: u16 }
    ///
    /// # fn main() -> Result<(), SerdeFileFormatError> {
    /// let config = Config::from_file("config.json")?;
    /// # Ok(())
    /// # }
    /// ```
    fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, crate::SerdeFileFormatError> {
        Self::from_file_with_format(
            &path,
            crate::SerdeFileFormat::from_file_extension_or_try_default(&path)?,
        )
    }

    /// Deserialises a value from a file using an explicit format.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or deserialisation fails.
    fn from_file_with_format(
        path: impl AsRef<std::path::Path>,
        format: crate::SerdeFileFormat,
    ) -> Result<Self, crate::SerdeFileFormatError> {
        format.deserialize_from_file(path)
    }
}

impl<T: serde::de::DeserializeOwned> DeserializeFromFile for T {}
