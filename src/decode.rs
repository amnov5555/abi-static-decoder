use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Address,
    Bool,
    Bytes32,
}

impl AbiType {
    pub fn parse(input: &str) -> Result<Self, AbiError> {
        match input {
            "uint256" => Ok(Self::Uint256),
            "address" => Ok(Self::Address),
            "bool" => Ok(Self::Bool),
            "bytes32" => Ok(Self::Bytes32),
            other => Err(AbiError::UnsupportedType(other.to_string())),
        }
    }
}

impl fmt::Display for AbiType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Uint256 => "uint256",
            Self::Address => "address",
            Self::Bool => "bool",
            Self::Bytes32 => "bytes32",
        };
        f.write_str(name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct U256 {
    bytes: [u8; 32],
}

impl U256 {
    pub fn from_be_bytes(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    pub fn to_hex(&self) -> String {
        let mut out = String::with_capacity(66);
        out.push_str("0x");
        for byte in self.bytes {
            out.push_str(&format!("{byte:02x}"));
        }
        out
    }

    pub fn to_dec(&self) -> String {
        if self.bytes.iter().all(|byte| *byte == 0) {
            return "0".to_string();
        }
        let mut work = self.bytes;
        let mut digits = Vec::new();
        while work.iter().any(|byte| *byte != 0) {
            let mut remainder: u16 = 0;
            for byte in work.iter_mut() {
                let current = (remainder << 8) | u16::from(*byte);
                *byte = (current / 10) as u8;
                remainder = current % 10;
            }
            digits.push(b'0' + remainder as u8);
        }
        digits.reverse();
        String::from_utf8(digits).expect("decimal digits are valid utf-8")
    }
}

impl fmt::Display for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_dec())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Uint(U256),
    Address([u8; 20]),
    Bool(bool),
    Bytes32([u8; 32]),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Uint(value) => write!(f, "{value}"),
            Self::Address(bytes) => write!(f, "0x{}", hex_bytes(bytes)),
            Self::Bool(value) => write!(f, "{value}"),
            Self::Bytes32(bytes) => write!(f, "0x{}", hex_bytes(bytes)),
        }
    }
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiError {
    EmptyTypes,
    UnsupportedType(String),
    EmptyData,
    OddHexLength(usize),
    InvalidHex(String),
    DataNotWordAligned(usize),
    TooFewWords { expected: usize, actual: usize },
    TooManyWords { expected: usize, actual: usize },
    AddressPadding,
    InvalidBool(u8),
}

impl fmt::Display for AbiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTypes => f.write_str("at least one type is required"),
            Self::UnsupportedType(name) => write!(f, "unsupported type: {name}"),
            Self::EmptyData => f.write_str("hex data is empty"),
            Self::OddHexLength(len) => write!(f, "hex data has odd length: {len}"),
            Self::InvalidHex(text) => write!(f, "invalid hex data: {text}"),
            Self::DataNotWordAligned(len) => write!(f, "data length is not a multiple of 32: {len}"),
            Self::TooFewWords { expected, actual } => {
                write!(f, "expected {expected} words, found {actual}")
            }
            Self::TooManyWords { expected, actual } => {
                write!(f, "expected {expected} words, found {actual}")
            }
            Self::AddressPadding => f.write_str("address has non-zero high padding"),
            Self::InvalidBool(byte) => write!(f, "bool word must be 0 or 1, found {byte}"),
        }
    }
}

impl std::error::Error for AbiError {}

pub fn parse_hex_data(input: &str) -> Result<Vec<u8>, AbiError> {
    let trimmed = input.trim();
    let body = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if body.is_empty() {
        return Err(AbiError::EmptyData);
    }
    if body.len() % 2 != 0 {
        return Err(AbiError::OddHexLength(body.len()));
    }
    let bytes = body.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut index = 0;
    while index < bytes.len() {
        let high = hex_nibble(bytes[index]).ok_or_else(|| AbiError::InvalidHex(body.to_string()))?;
        let low = hex_nibble(bytes[index + 1])
            .ok_or_else(|| AbiError::InvalidHex(body.to_string()))?;
        out.push((high << 4) | low);
        index += 2;
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn decode_words(types: &[AbiType], data: &[u8]) -> Result<Vec<Value>, AbiError> {
    if types.is_empty() {
        return Err(AbiError::EmptyTypes);
    }
    if data.is_empty() {
        return Err(AbiError::EmptyData);
    }
    if data.len() % 32 != 0 {
        return Err(AbiError::DataNotWordAligned(data.len()));
    }
    let actual = data.len() / 32;
    if actual < types.len() {
        return Err(AbiError::TooFewWords {
            expected: types.len(),
            actual,
        });
    }
    if actual > types.len() {
        return Err(AbiError::TooManyWords {
            expected: types.len(),
            actual,
        });
    }
    let mut values = Vec::with_capacity(types.len());
    for (index, ty) in types.iter().enumerate() {
        let start = index * 32;
        values.push(decode_word(ty, &data[start..start + 32])?);
    }
    Ok(values)
}

fn decode_word(ty: &AbiType, word: &[u8]) -> Result<Value, AbiError> {
    debug_assert_eq!(word.len(), 32);
    match ty {
        AbiType::Uint256 => {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(word);
            Ok(Value::Uint(U256::from_be_bytes(bytes)))
        }
        AbiType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(AbiError::AddressPadding);
            }
            let mut address = [0u8; 20];
            address.copy_from_slice(&word[12..]);
            Ok(Value::Address(address))
        }
        AbiType::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) {
                return Err(AbiError::InvalidBool(word[31]));
            }
            match word[31] {
                0 => Ok(Value::Bool(false)),
                1 => Ok(Value::Bool(true)),
                other => Err(AbiError::InvalidBool(other)),
            }
        }
        AbiType::Bytes32 => {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(word);
            Ok(Value::Bytes32(bytes))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last_word(byte: u8) -> [u8; 32] {
        let mut word = [0u8; 32];
        word[31] = byte;
        word
    }

    #[test]
    fn parses_supported_types() {
        for (name, expected) in [
            ("uint256", AbiType::Uint256),
            ("address", AbiType::Address),
            ("bool", AbiType::Bool),
            ("bytes32", AbiType::Bytes32),
        ] {
            assert_eq!(AbiType::parse(name).unwrap(), expected);
        }
        assert!(AbiType::parse("uint128").is_err());
    }

    #[test]
    fn decodes_four_static_words() {
        let mut data = Vec::new();
        data.extend_from_slice(&last_word(7));
        let mut address = [0u8; 32];
        address[12..].copy_from_slice(&[0x11; 20]);
        data.extend_from_slice(&address);
        data.extend_from_slice(&last_word(1));
        data.extend_from_slice(&[0x22; 32]);
        let values = decode_words(
            &[
                AbiType::Uint256,
                AbiType::Address,
                AbiType::Bool,
                AbiType::Bytes32,
            ],
            &data,
        )
        .unwrap();
        assert_eq!(values[0].to_string(), "7");
        assert_eq!(
            values[1].to_string(),
            "0x1111111111111111111111111111111111111111"
        );
        assert_eq!(values[2].to_string(), "true");
        assert_eq!(values[3].to_string(), format!("0x{}", "22".repeat(32)));
    }

    #[test]
    fn rejects_bool_padding() {
        let mut word = last_word(1);
        word[30] = 1;
        assert_eq!(
            decode_words(&[AbiType::Bool], &word),
            Err(AbiError::InvalidBool(1))
        );
    }

    #[test]
    fn rejects_address_padding() {
        let mut word = [0u8; 32];
        word[0] = 1;
        assert_eq!(
            decode_words(&[AbiType::Address], &word),
            Err(AbiError::AddressPadding)
        );
    }

    #[test]
    fn converts_large_decimal() {
        let mut bytes = [0u8; 32];
        bytes[31] = 255;
        assert_eq!(U256::from_be_bytes(bytes).to_dec(), "255");
        let mut high = [0u8; 32];
        high[0] = 1;
        assert!(U256::from_be_bytes(high).to_dec().len() > 70);
    }

    #[test]
    fn rejects_word_count_mismatch() {
        let one_word = last_word(1);
        assert_eq!(
            decode_words(&[AbiType::Uint256, AbiType::Bool], &one_word),
            Err(AbiError::TooFewWords {
                expected: 2,
                actual: 1
            })
        );
        let two_words = [1u8; 64];
        assert_eq!(
            decode_words(&[AbiType::Uint256], &two_words),
            Err(AbiError::TooManyWords {
                expected: 1,
                actual: 2
            })
        );
    }
}
