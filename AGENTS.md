# CreateInsertableStruct

- Keep public examples self-contained. Use fictional data and omit consumer names, links, paths and business logic.
- Use the README’s branch table and examples for `feat/diesel-2.0.0-optional` (0.1.2).
- For plain Rust, disable default features, expose `crate::util` and import the Serde derives. Enable `db`, `ts` and `utoipa` only alongside the corresponding dependencies. Import `ts_rs::TS` when using `ts`.
- With `db`, add `#[diesel(table_name = books)]`. Import `diesel::{AsChangeset, Insertable}` if the calling crate lacks its own `db` feature. Gate `insertable_ts_type` when disabling TypeScript.
- Use `#[non_new_fields(id, created_at, updated_at, internal_code)]` to replace the default exclusions. Include internal fields explicitly because the generated insert payload omits source field attributes.
- Run the README example with `cargo test` in the calling crate. Verify that converting a borrowed row and moving the owned row produce identical payloads.
