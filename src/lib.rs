use std::error::Error;
use std::fmt;

pub const WORD_BYTES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiError {
    EmptyInput,
    EmptyTypes,
    OddHexLength,
    InvalidHex(char),
    Truncated { expected: usize, actual: usize },
    TrailingData { expected: usize, actual: usize },
    UnsupportedType(String),
    AddressPadding,
    BoolPadding,
    BoolValue(u8),
}

impl fmt::Display for AbiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AbiError::EmptyInput => write!(f, "hex input is empty"),
            AbiError::EmptyTypes => write!(f, "type list is empty"),
            AbiError::OddHexLength => write!(f, "hex input has an odd number of digits"),
            AbiError::InvalidHex(ch) => write!(f, "invalid hex character: {ch}"),
            AbiError::Truncated { expected, actual } => {
                write!(f, "expected {expected} bytes, found {actual}")
            }
            AbiError::TrailingData { expected, actual } => {
                write!(f, "expected {expected} bytes, found {actual} trailing bytes")
            }
            AbiError::UnsupportedType(name) => write!(f, "unsupported static type: {name}"),
            AbiError::AddressPadding => write!(f, "address word has non-zero high bytes"),
            AbiError::BoolPadding => write!(f, "bool word has non-zero high bytes"),
            AbiError::BoolValue(value) => {
                write!(f, "bool word ends with {value}, expected 0 or 1")
            }
        }
    }
}

impl Error for AbiError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeSpec {
    Uint256,
    Int256,
    Address,
    Bool,
    Bytes32,
}

impl TypeSpec {
    pub fn parse(raw: &str) -> Result<Self, AbiError> {
        match raw.trim() {
            "uint256" => Ok(Self::Uint256),
            "int256" => Ok(Self::Int256),
            "address" => Ok(Self::Address),
            "bool" => Ok(Self::Bool),
            "bytes32" => Ok(Self::Bytes32),
            other => Err(AbiError::UnsupportedType(other.to_string())),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Uint256 => "uint256",
            Self::Int256 => "int256",
            Self::Address => "address",
            Self::Bool => "bool",
            Self::Bytes32 => "bytes32",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Uint256([u8; 32]),
    Int256([u8; 32]),
    Address([u8; 20]),
    Bool(bool),
    Bytes32([u8; 32]),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Uint256(word) => write!(f, "0x{}", hex_encode(word)),
            Value::Int256(word) => write!(f, "0x{}", hex_encode(word)),
            Value::Address(address) => write!(f, "0x{}", hex_encode(address)),
            Value::Bool(flag) => write!(f, "{flag}"),
            Value::Bytes32(word) => write!(f, "0x{}", hex_encode(word)),
        }
    }
}

pub fn parse_types(input: &str) -> Result<Vec<TypeSpec>, AbiError> {
    if input.trim().is_empty() {
        return Err(AbiError::EmptyTypes);
    }
    let mut types = Vec::new();
    for part in input.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return Err(AbiError::EmptyTypes);
        }
        types.push(TypeSpec::parse(trimmed)?);
    }
    Ok(types)
}

pub fn decode(types: &[TypeSpec], data: &str) -> Result<Vec<Value>, AbiError> {
    if types.is_empty() {
        return Err(AbiError::EmptyTypes);
    }
    let bytes = decode_hex(data)?;
    let expected = types.len() * WORD_BYTES;
    if bytes.len() < expected {
        return Err(AbiError::Truncated {
            expected,
            actual: bytes.len(),
        });
    }
    if bytes.len() > expected {
        return Err(AbiError::TrailingData {
            expected,
            actual: bytes.len(),
        });
    }
    let mut values = Vec::with_capacity(types.len());
    for (index, spec) in types.iter().enumerate() {
        let start = index * WORD_BYTES;
        let mut word = [0u8; WORD_BYTES];
        word.copy_from_slice(&bytes[start..start + WORD_BYTES]);
        values.push(decode_word(*spec, &word)?);
    }
    Ok(values)
}

fn decode_word(spec: TypeSpec, word: &[u8; WORD_BYTES]) -> Result<Value, AbiError> {
    match spec {
        TypeSpec::Uint256 => Ok(Value::Uint256(*word)),
        TypeSpec::Int256 => Ok(Value::Int256(*word)),
        TypeSpec::Bytes32 => Ok(Value::Bytes32(*word)),
        TypeSpec::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(AbiError::AddressPadding);
            }
            let mut address = [0u8; 20];
            address.copy_from_slice(&word[12..]);
            Ok(Value::Address(address))
        }
        TypeSpec::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) {
                return Err(AbiError::BoolPadding);
            }
            match word[31] {
                0 => Ok(Value::Bool(false)),
                1 => Ok(Value::Bool(true)),
                other => Err(AbiError::BoolValue(other)),
            }
        }
    }
}

fn decode_hex(input: &str) -> Result<Vec<u8>, AbiError> {
    let raw = input.trim();
    let body = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .unwrap_or(raw);
    if body.is_empty() {
        return Err(AbiError::EmptyInput);
    }
    if body.len() % 2 != 0 {
        return Err(AbiError::OddHexLength);
    }
    let mut bytes = Vec::with_capacity(body.len() / 2);
    let digits = body.as_bytes();
    let mut index = 0;
    while index < digits.len() {
        let high = hex_nibble(digits[index])?;
        let low = hex_nibble(digits[index + 1])?;
        bytes.push((high << 4) | low);
        index += 2;
    }
    Ok(bytes)
}

fn hex_nibble(byte: u8) -> Result<u8, AbiError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(AbiError::InvalidHex(byte as char)),
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(HEX[(*byte >> 4) as usize] as char);
        text.push(HEX[(*byte & 0x0f) as usize] as char);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(tail: u8) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        bytes[31] = tail;
        bytes
    }

    #[test]
    fn decodes_uint_and_bool() {
        let number = word(0x2a);
        let flag = word(1);
        let data = format!("0x{}{}", hex_encode(&number), hex_encode(&flag));
        let types = parse_types("uint256,bool").unwrap();
        let values = decode(&types, &data).unwrap();
        assert_eq!(values[0], Value::Uint256(number));
        assert_eq!(values[1], Value::Bool(true));
    }

    #[test]
    fn decodes_address_and_checks_padding() {
        let mut encoded = [0u8; 32];
        for byte in &mut encoded[12..] {
            *byte = 0x11;
        }
        let types = parse_types("address").unwrap();
        let values = decode(&types, &format!("0x{}", hex_encode(&encoded))).unwrap();
        let mut expected = [0u8; 20];
        expected.fill(0x11);
        assert_eq!(values[0], Value::Address(expected));

        let mut bad = [0u8; 32];
        bad[0] = 1;
        assert_eq!(
            decode(&types, &format!("0x{}", hex_encode(&bad))),
            Err(AbiError::AddressPadding)
        );
    }

    #[test]
    fn rejects_wrong_length() {
        let types = parse_types("uint256").unwrap();
        assert_eq!(
            decode(&types, "0x00"),
            Err(AbiError::Truncated {
                expected: 32,
                actual: 1
            })
        );
        let data = format!("0x{}{}", hex_encode(&[0u8; 32]), hex_encode(&[0u8; 32]));
        assert_eq!(
            decode(&types, &data),
            Err(AbiError::TrailingData {
                expected: 32,
                actual: 64
            })
        );
    }

    #[test]
    fn rejects_bad_bool_and_hex() {
        let mut flag = [0u8; 32];
        flag[31] = 2;
        let types = parse_types("bool").unwrap();
        assert_eq!(
            decode(&types, &format!("0x{}", hex_encode(&flag))),
            Err(AbiError::BoolValue(2))
        );
        assert_eq!(parse_types("uint256,,bool"), Err(AbiError::EmptyTypes));
        assert_eq!(decode(&types, "0x0"), Err(AbiError::OddHexLength));
        assert_eq!(decode(&types, "0xzz"), Err(AbiError::InvalidHex('z')));
    }

    #[test]
    fn renders_values() {
        let number = word(0x2a);
        assert_eq!(
            Value::Uint256(number).to_string(),
            format!("0x{}", hex_encode(&number))
        );
        assert_eq!(Value::Bool(false).to_string(), "false");
    }
}
