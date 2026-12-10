# Examples for A11.1

## Worked example: JSON and TOML from the same types

One derive works with every format serde supports (JSON, TOML, YAML, CBOR, MessagePack and more). Option fields may be missing, #[serde(default)] fills missing values, and tagged enums map cleanly onto API shapes. Invalid input becomes a descriptive error, never a panic.

## Example 1: JSON and TOML from the same types

The TOML file omitted `port`, so `default_port` filled it in, and the camelCase keys mapped onto snake_case fields. Serialising to JSON skipped the empty `pool` thanks to `skip_serializing_if`. The payment enum used an internal `type` tag, the format most web APIs use, in both directions.

## Example 2: What invalid data looks like

Each error names the problem and its position: a missing field, a negative number for an unsigned type, an unknown field (rejected because of `deny_unknown_fields`) and truncated input. Validation happens during parsing, so the program never holds a half-valid `Item`. `serde_json::Value` handles JSON whose shape isn't known ahead of time.
