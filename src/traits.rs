pub trait SerdeFileFormatExt: SerializeToFile + DeserializeFromFile {}

impl<T: SerializeToFile + DeserializeFromFile> SerdeFileFormatExt for T {}

pub trait SerializeToFile: serde::Serialize + Sized {
    fn to_file(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> Result<&Self, crate::SerdeFileFormatError> {
        self.to_file_with_format(
            &path,
            crate::SerdeFileFormat::from_file_extension_or_try_default(&path)?,
        )
    }

    fn to_file_with_format(
        &self,
        path: impl AsRef<std::path::Path>,
        format: crate::SerdeFileFormat,
    ) -> Result<&Self, crate::SerdeFileFormatError> {
        format.serialize_to_file(self, path).map(|_| self)
    }
}

impl<T: serde::Serialize + Sized> SerializeToFile for T {}

pub trait DeserializeFromFile: serde::de::DeserializeOwned {
    fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, crate::SerdeFileFormatError> {
        Self::from_file_with_format(
            &path,
            crate::SerdeFileFormat::from_file_extension_or_try_default(&path)?,
        )
    }

    fn from_file_with_format(
        path: impl AsRef<std::path::Path>,
        format: crate::SerdeFileFormat,
    ) -> Result<Self, crate::SerdeFileFormatError> {
        format.deserialize_from_file(path)
    }
}

impl<T: serde::de::DeserializeOwned> DeserializeFromFile for T {}
