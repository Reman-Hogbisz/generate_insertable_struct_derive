# generate_insertable_struct_derive

Derive `CreateInsertableStruct` on a row model to generate a public insert payload in the same module. For example, `Book` produces `InsertableBook`. By default it omits `id`, `created_at`, and `updated_at`. The remaining fields keep their Rust types and become public.

## Choose a branch

| Git branch | Crate version | Backend | Integrations |
| --- | --- | --- | --- |
| `main` | 0.1.1 | Diesel 1.4 (legacy attributes) | Diesel and TypeScript required |
| `feat/diesel-1-optional` | 0.1.1 | Experimental Diesel 1 | Expansion fails with caller `db` on or off |
| `feat/diesel-2.0.0` | 0.1.2 | Diesel 2 | Diesel and TypeScript required |
| `feat/diesel-2.0.0-optional` | 0.1.2 | Diesel 2 or plain Rust | `db` and `ts` on by default, `utoipa` opt-in |

This guide covers `feat/diesel-2.0.0` (0.1.2). Select the branch explicitly because multiple branches share a version number.

## Build an insert payload

Add the following dependencies to `Cargo.toml` to use `feat/diesel-2.0.0`. This branch always generates Diesel and TypeScript derives.

```toml
[dependencies]
generate_insertable_struct_derive = { git = "https://github.com/Reman-Hogbisz/generate_insertable_struct_derive", branch = "feat/diesel-2.0.0" }
serde = { version = "1", features = ["derive"] }
ts-rs = "7"
diesel = "=2.3.10"
```

Put the example in `src/lib.rs`. The generated code imports `crate::db_connection::*`. Reuse existing modules if present. The table declaration lets you compile the example without a database connection. Import `ts_rs::TS` and both Serde derives in the model module.

```rust
pub mod db_connection {}

use generate_insertable_struct_derive::CreateInsertableStruct;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

diesel::table! {
    books (id) {
        id -> Integer,
        title -> Text,
        subtitle -> Nullable<Text>,
    }
}

#[derive(CreateInsertableStruct)]
#[diesel(table_name = books)]
pub struct Book {
    pub id: i32,
    pub title: String,
    pub subtitle: Option<String>,
}

#[test]
fn build_payload() {
    let row = Book { id: 42, title: "The Orchard".into(), subtitle: None };
    let copy: InsertableBook = (&row).into();
    let moved: InsertableBook = row.into();

    assert_eq!(copy, moved);
    assert_eq!(moved, InsertableBook { title: "The Orchard".into(), subtitle: None });
}
```

Run `cargo test` to exercise the example and export the generated TypeScript type. Converting a reference clones the retained fields. Converting an owned row moves them. Both conversions implement `Into`. The payload derives `Clone`, `Debug`, `Deserialize`, `Serialize`, `PartialEq`, `Insertable`, `AsChangeset` and `TS`.

Pass the payload to `diesel::insert_into(books::table).values(&payload)`. The macro requires `#[diesel(table_name = books)]` and sets `treat_none_as_null = true` for changesets. A `None` in a changeset writes SQL `NULL`. Use `#[insertable_ts_type(type = "string | null")]` on a source field to override its generated TypeScript type.

## Choose the writable fields

Use one struct-level attribute to **replace** the default exclusion list. To let callers set only the product name, list all four fields to omit, including the three defaults.

```rust
diesel::table! {
    products (id) {
        id -> Integer,
        name -> Text,
    }
}

#[derive(CreateInsertableStruct)]
#[diesel(table_name = products)]
#[non_new_fields(id, created_at, updated_at, internal_code)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub internal_code: String,
    pub created_at: i64,
    pub updated_at: i64,
}
```

The list accepts identifiers or string literals. An empty list keeps every field. Unknown names are silently ignored, so check the generated insert payload when renaming a field. Use a concrete struct with named fields. The macro does not copy generic parameters or ordinary field attributes such as `#[serde(skip)]`. Explicitly exclude internal fields that callers must never set.
