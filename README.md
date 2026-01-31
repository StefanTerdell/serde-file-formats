# serde-file-formats

A unified interface for serialising and deserialising Rust structs to multiple file formats.

## Features

- Automatic format detection from file extensions
- Support for JSON, YAML, and TOML
- Simple trait-based API
- Optional clap and schemars integration

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
serde-file-formats = "0.1.0"
```

### Basic example

```rust
use serde::{Deserialize, Serialize};
use serde_file_formats::*;

#[derive(Serialize, Deserialize)]
struct Config {
    name: String,
    version: u32,
}

fn main() -> Result<(), SerdeFileFormatError> {
    let config = Config {
        name: "my-app".to_string(),
        version: 1,
    };

    // Format inferred from extension
    config.to_file("config.json")?;
    let loaded = Config::from_file("config.json")?;

    Ok(())
}
```

### Explicit format

```rust
use serde_file_formats::{SerdeFileFormat, SerializeToFile};

config.to_file_with_format("settings", SerdeFileFormat::Json)?;
```

## Features

The crate uses feature flags to control which formats are included:

- `default`: Enables all formats and helpers
- `all_formats`: JSON, YAML, and TOML support
- `all_helpers`: clap and schemars integration
- `serde_json`: JSON support only
- `serde_yml`: YAML support only
- `toml`: TOML support only
- `clap`: Adds `clap::ValueEnum` derive
- `schemars`: Adds `schemars::JsonSchema` derive
