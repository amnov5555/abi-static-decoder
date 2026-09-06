# abi-static-decoder

`abi-static-decoder` is a small Rust CLI for decoding static ABI return data. It turns 32-byte words into readable numbers, addresses, booleans, and bytes32 values without pulling in a full Ethereum library.

## Quick start

```sh
cargo run -- uint256,address 0x00000000000000000000000000000000000000000000000000000000000000010000000000000000000000001111111111111111111111111111111111111111
```

Expected output:

```text
uint256: 1
address: 0x1111111111111111111111111111111111111111
```

The CLI takes two arguments: a comma-separated type list and a hex string. The data must contain exactly one 32-byte word per type.

## Supported types

- `uint256`: one big-endian word, printed in decimal.
- `address`: one word with the top 12 bytes zero, printed as a 20-byte hex address.
- `bool`: one word containing only 0 or 1.
- `bytes32`: one raw word, printed as 32 hex bytes.

## How decoding works

ABI return data is a sequence of 32-byte words. The decoder checks the total length first, then validates address padding and bool values before formatting each result. A malformed payload is rejected instead of being shown as a plausible value.

For `uint256`, the tool converts the 32-byte big-endian integer to decimal with repeated division. That keeps the crate dependency-free while still printing useful values.

## Examples

Decode a bool and a bytes32 value:

```sh
cargo run -- bool,bytes32 0x000000000000000000000000000000000000000000000000000000000000000161626300000000000000000000000000000000000000000000000000000000
```

```text
bool: true
bytes32: 0x6162630000000000000000000000000000000000000000000000000000000000
```

An address must be left-padded:

```sh
cargo run -- address 0x0000000000000000000000001111111111111111111111111111111111111111
```

## Project layout

```text
src/main.rs     command line parsing and output
src/decode.rs   ABI type checks, hex parsing, word decoding
Cargo.toml      package metadata
```

## Development and tests

Run the unit tests with:

```sh
cargo test
```

The decoder has no third-party dependencies. Tests cover valid words, padding failures, bool failures, and word-count mismatches.

## Limits

Only static types are supported. Dynamic arrays, strings, tuples, and nested values are out of scope for this version.

To build from a clone:

```sh
git clone https://github.com/amnov5555/abi-static-decoder
cd abi-static-decoder
cargo test
```

License: MIT.
