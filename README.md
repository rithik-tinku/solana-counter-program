# Solana Native Counter Program

A native Rust Solana Counter program using `solana-program` and `borsh`.

## State

- `CounterAccount { pub counter: u32 }`

## Instructions

1-byte variant tag followed by Borsh-serialized `u32` (little-endian) where applicable:

- `0`: `Increment(u32)` — adds `value` to `counter`
- `1`: `Decrement(u32)` — subtracts `value` from `counter` using `saturating_sub` (floors at `0`)
- `2`: `Update(UpdateArgs { value: u32 })` — sets `counter` to `value`
- `3`: `Reset` — sets `counter` to `0`

## Setup & Testing

Run the unit and integration tests:

```bash
cargo test
```

If you have the Solana CLI / SBF toolchain installed:

```bash
cargo test-sbf
```

