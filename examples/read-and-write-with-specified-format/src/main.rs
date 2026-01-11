use serde::{Deserialize, Serialize};
use serde_file_format::*;

#[derive(Serialize, Deserialize, Debug)]
struct Config {
    name: String,
    version: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config {
        name: "my-app".to_string(),
        version: 42,
    };

    let path = "config.unknown";
    let format = SerdeFileFormat::Json;

    // Write (serialize) to file
    config.to_file_with_format(path, format)?;
    println!("Wrote {config:#?} to '{path}'");

    // Read (deserialize) from file
    let read = Config::from_file_with_format(path, format)?;
    println!("Read {read:#?} from '{path}'");

    Ok(())
}
