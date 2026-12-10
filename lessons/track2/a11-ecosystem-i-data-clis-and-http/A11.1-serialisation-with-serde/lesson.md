# Serialisation with serde

Derive Serialize and Deserialize, read and write JSON and TOML, rename fields, defaults and optional fields, enums with tags, and handling unknown or invalid data.

## Idea

**serde** is Rust's serialisation framework: it separates **data structures** (which derive `Serialize` and `Deserialize`) from **formats** (separate crates: `serde_json`, `toml`, `serde_yaml`, `csv`, `bincode`...). Derive once, and the same type reads and writes every format, with conversions generated at compile time, so there is no reflection and no run-time cost.

**Attributes** adapt the mapping without changing your Rust names: `#[serde(rename_all = "camelCase")]` on a struct, `#[serde(rename = "type")]` on a field, `#[serde(default)]` to fill a missing field with its Default, `Option<T>` for optional fields (with `skip_serializing_if = "Option::is_none"` to omit them), `#[serde(deny_unknown_fields)]` to reject typos in config files, and `#[serde(flatten)]` to inline a nested struct.

**Enums** have several representations: externally tagged by default (`{"Card": {...}}`), internally tagged with `#[serde(tag = "type")]` (`{"type": "card", ...}`, common in APIs), adjacently tagged, or untagged. Deserialising **validates the shape**: missing required fields, wrong types and unknown variants produce errors with line and column numbers. For untyped data, `serde_json::Value` represents any JSON.

## How

- `#[derive(Serialize, Deserialize)]`; `serde_json::to_string_pretty`, `from_str`; `toml::from_str`.
- Field attributes: `rename`, `default`, `skip_serializing_if`, `alias`.
- Container attributes: `rename_all = "camelCase"`, `deny_unknown_fields`.
- Enums: `#[serde(tag = "type", rename_all = "snake_case")]` for API-style tags.
- Errors report what and where; `serde_json::Value` for dynamic JSON.

## Common mistakes

**Parsing JSON by hand with string operations.** Derive and let serde validate.

**Renaming Rust fields to match a format.** Use `rename`/`rename_all` and keep idiomatic names.

**Silently ignoring typos in config files.** Add `deny_unknown_fields`.

## Key points

- Derive once; any serde format can read and write the type.
- Attributes adapt names, defaults and optional fields.
- Internally tagged enums match common API shapes.
- Deserialising validates shape and reports precise errors.
