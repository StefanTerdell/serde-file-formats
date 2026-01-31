use serde_file_formats::{SerdeFileFormat, SerdeFileFormatError};

#[cfg_attr(test, test)]
fn main() -> Result<(), SerdeFileFormatError> {
    for (path, expected) in [
        ("config.json", Some(SerdeFileFormat::Json)),
        ("config.yaml", Some(SerdeFileFormat::Yaml)),
        ("config.yml", Some(SerdeFileFormat::Yaml)),
        ("config.toml", Some(SerdeFileFormat::Toml)),
        ("config.unknown", None),
    ] {
        let result = SerdeFileFormat::from_file_extension(path);

        println!("Result of `SerdeFileFormat::from_file_extension(\"{path}\")`: {result:#?}");

        assert_eq!(result, expected);
    }

    Ok(())
}
