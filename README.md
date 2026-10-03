# abidec-static

Static ABI decoder for fixed-width Ethereum return data. It accepts a comma-separated type list and one hex payload, then prints each decoded word in order.

## Quick start

```sh
cargo run --quiet -- uint256,bool 0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000000000000000000000000000000000000000000001
```

```text
[0] uint256 = 0x000000000000000000000000000000000000000000000000000000000000002a
[1] bool = true
```

## Arguments

| Argument | Required | Description |
| --- | --- | --- |
| `types` | yes | Comma-separated static types: `uint256`, `int256`, `address`, `bool`, `bytes32` |
| `data` | yes | Hex string, with or without `0x`; exactly one 32-byte word per type |

## Flags

| Flag | Description |
| --- | --- |
| `-h`, `--help` | Print usage and exit |
| `--version` | Print crate version and exit |

Environment variables: none.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Decoding completed |
| `1` | Invalid hex, unsupported type, padding violation, or length mismatch |
| `2` | Missing or extra command-line arguments |

## Type rules

- `uint256` and `int256` print the raw 32-byte word as `0x` hex.
- `address` requires 12 zero high bytes and prints the 20-byte address as `0x` hex.
- `bool` requires 31 zero bytes followed by `00` or `01`.
- `bytes32` prints all 32 bytes as `0x` hex.

## Development

```sh
cargo test
cargo run --quiet -- --help
```

Static types only; dynamic arrays, tuples, and strings are rejected. See `docs/abi-notes.md` for encoding details.
