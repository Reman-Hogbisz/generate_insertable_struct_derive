# CreateInsertableStruct

- Keep public examples self-contained. Use fictional data and omit consumer names, links, paths and business logic.
- Use the README’s branch table and examples for `main` (0.1.1).
- Provide both `crate::util` and `crate::db_connection`. Import the Serde derives and `ts_rs::TS`. Use `#[table_name = "books"]` and `#[changeset_options(treat_none_as_null = "true")]`.
- Use `#[non_new_fields(list(id, created_at, updated_at, internal_code))]` to replace the default exclusions. Include internal fields explicitly because the generated insert payload omits source field attributes.
- Run the README example with `cargo test` in the calling crate. Verify that converting a borrowed row and moving the owned row produce identical payloads.
