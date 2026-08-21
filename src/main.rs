mod decode;

use decode::{decode_words, parse_hex_data, AbiType};
use std::env;
use std::process::ExitCode;

const USAGE: &str = "usage: abidec <type,...> <0x-data>\ntypes: uint256, address, bool, bytes32";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        return Ok(format!("{USAGE}\n"));
    }
    if args.len() != 2 {
        return Err(format!("expected two arguments\n{USAGE}"));
    }
    let types = parse_types(&args[0])?;
    let data = parse_hex_data(&args[1]).map_err(|error| error.to_string())?;
    let values = decode_words(&types, &data).map_err(|error| error.to_string())?;
    let mut output = String::new();
    for (ty, value) in types.iter().zip(values.iter()) {
        output.push_str(&format!("{ty}: {value}\n"));
    }
    Ok(output)
}

fn parse_types(input: &str) -> Result<Vec<AbiType>, String> {
    let mut types = Vec::new();
    for part in input.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return Err("type list contains an empty item".to_string());
        }
        types.push(AbiType::parse(trimmed).map_err(|error| error.to_string())?);
    }
    if types.is_empty() {
        return Err("at least one type is required".to_string());
    }
    Ok(types)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_type_list() {
        let types = parse_types("uint256, address,bool").unwrap();
        assert_eq!(types.len(), 3);
        assert_eq!(types[1], AbiType::Address);
    }

    #[test]
    fn rejects_empty_type_item() {
        assert!(parse_types("uint256,,bool").is_err());
    }

    #[test]
    fn formats_decoded_values() {
        let args = vec![
            "uint256,bool".to_string(),
            "0x00000000000000000000000000000000000000000000000000000000000000070000000000000000000000000000000000000000000000000000000000000001".to_string(),
        ];
        let output = run(&args).unwrap();
        assert_eq!(output, "uint256: 7\nbool: true\n");
    }
}
