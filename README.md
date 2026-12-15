# generate_insertable_struct_derive

Derive `CreateInsertableStruct` on a row model to generate a public insert payload in the same module. For example, `Book` produces `InsertableBook`. By default it omits `id`, `created_at`, and `updated_at`. The remaining fields keep their Rust types and become public.

## Choose a branch

| Git branch | Crate version | Backend | Integrations |
| --- | --- | --- | --- |
| `main` | 0.1.1 | Diesel 1.4 (legacy attributes) | Diesel and TypeScript required |
| `feat/diesel-1-optional` | 0.1.1 | Experimental Diesel 1 | Expansion fails with caller `db` on or off |
| `feat/diesel-2.0.0` | 0.1.2 | Diesel 2 | Diesel and TypeScript required |
| `feat/diesel-2.0.0-optional` | 0.1.2 | Diesel 2 or plain Rust | `db` and `ts` on by default, `utoipa` opt-in |

This guide covers `feat/diesel-2.0.0-optional` (0.1.2). Select the branch explicitly because multiple branches share a version number.

## Build an insert payload

Add the following dependencies to `Cargo.toml`. Disable the default features to try the derive without Diesel or TypeScript.

```toml
[dependencies]
generate_insertable_struct_derive = { git = "https://github.com/Reman-Hogbisz/generate_insertable_struct_derive", branch = "feat/diesel-2.0.0-optional", default-features = false }
serde = { version = "1", features = ["derive"] }
```

Put the following in `src/lib.rs`. The expansion imports `crate::util::*` even without features. An empty module works here. If your crate already exposes `util` at its root, omit the empty module.

```rust
pub mod util {}

use generate_insertable_struct_derive::CreateInsertableStruct;
use serde::{Deserialize, Serialize};

#[derive(CreateInsertableStruct)]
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

Run `cargo test` in the consumer. Converting a reference clones the retained fields. Converting an owned row moves them. The macro implements `Into` in both cases. The generated type derives `Clone`, `Debug`, `Deserialize`, `Serialize`, and `PartialEq`.

## Choose the writable fields

Use one struct-level attribute to **replace** the default exclusion list. To let callers set only the product name, list all four fields to omit, including the three defaults.

```rust
#[derive(CreateInsertableStruct)]
#[non_new_fields(id, created_at, updated_at, internal_code)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub internal_code: String,
    pub created_at: i64,
    pub updated_at: i64,
}
```

The list accepts identifiers or string literals. An empty list keeps every field. Unknown names are silently ignored, so check the generated payload when renaming a field. Use a concrete struct with named fields. The macro does not copy generic parameters or ordinary field attributes such as `#[serde(skip)]`. Explicitly exclude internal fields that callers must never set.

## Enable integrations

The default features are `db` and `ts`. To enable selected features, keep `default-features = false` and add, for example, `features = ["db", "utoipa"]`. Add the corresponding libraries to the consuming crate.

| Feature | Generated code and consumer requirements |
| --- | --- |
| `db` | Adds Diesel's `Insertable` and `AsChangeset`. Put `#[diesel(table_name = books)]` on the model and import the table module. The generated `use diesel::prelude::*` is gated by the **consumer's** `db` feature. If that feature is absent, import `diesel::{AsChangeset, Insertable}` yourself. |
| `ts` | Adds `#[derive(TS)]` and `#[ts(export)]`. Import `ts_rs::TS`. Use `#[insertable_ts_type(type = "string")]` on a source field to override its generated TypeScript type. |
| `utoipa` | Adds `#[derive(utoipa::ToSchema)]`. Enable the relevant type support in the consumer's `utoipa` dependency. |

The TypeScript override emits `#[ts(...)]` even with `ts` disabled. For a consumer that forwards a matching `ts` feature, use `#[cfg_attr(feature = "ts", insertable_ts_type(type = "string | null"))]`.

With Diesel, pass the payload to `diesel::insert_into(books::table).values(&payload)`. When using it as a **changeset**, `treat_none_as_null = true` makes `None` write SQL `NULL`. For partial updates that should leave omitted fields untouched, use `generate_update_derive::CreateUpdate` instead.
