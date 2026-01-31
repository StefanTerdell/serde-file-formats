use serde::{Deserialize, Serialize};
use serde_file_formats::*;

#[derive(Serialize, Deserialize, Debug)]
struct Config {
    name: String,
    version: u32,
}

fn main() -> Result<(), SerdeFileFormatError> {
    let config = Config {
        name: "my-app".to_string(),
        version: 42,
    };

    for path in ["config.json", "config.yaml", "config.yml", "config.toml"] {
        // Write (serialize) to file
        config.to_file(path)?;
        println!("Wrote {config:#?} to '{path}'");

        // Read (deserialize) from file
        let read = Config::from_file(path)?;
        println!("Read {read:#?} from '{path}'");
    }

    Ok(())
}
