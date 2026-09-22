# Static ABI decoding notes

Ethereum contract calls return ABI-encoded bytes. For static types every value occupies one 32-byte word, so the decoder can validate total length before reading fields.

## Word layout

- `uint256` and `int256` use the full 32 bytes. Negative integers use two's complement; this tool prints the raw word in hex rather than a signed decimal.
- `address` is right-aligned in the word. The high 12 bytes must be zero; the low 20 bytes are the address.
- `bool` must have 31 zero bytes and a final byte of `00` or `01`.
- `bytes32` uses all 32 bytes without validation.

## Length rules

The input byte length must equal `32 * number_of_types`. Shorter input reports a truncation error; longer input reports trailing data. Dynamic types such as `string`, `bytes`, and arrays are rejected because their offsets are not resolved by this static decoder.

## CLI contract

The command accepts a comma-separated type list and one hex payload. A leading `0x` is optional. Output lines follow the order of the type list and use `0x`-prefixed hex for words and addresses.

## Testing

`cargo test` exercises successful decoding, address padding, bool padding, truncation, trailing data, and invalid hex digits.
