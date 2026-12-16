#[path = "../src/decode.rs"]
mod decode;

use decode::{decode_words, AbiError, AbiType};

#[test]
fn decodes_uint_and_address_words() {
    let mut data = vec![0u8; 64];
    data[31] = 7;
    data[63] = 1;
    let values = decode_words(&[AbiType::Uint256, AbiType::Address], &data).unwrap();
    assert_eq!(values[0].to_string(), "7");
    assert_eq!(
        values[1].to_string(),
        "0x0000000000000000000000000000000000000001"
    );
}

#[test]
fn rejects_extra_word() {
    let data = vec![0u8; 96];
    assert_eq!(
        decode_words(&[AbiType::Uint256], &data),
        Err(AbiError::TooManyWords {
            expected: 1,
            actual: 3
        })
    );
}
