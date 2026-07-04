# Seed DB

Seed DB is an embedded document database for Rust, built around pluggable
storage engines, catalogs, routers, and placement strategies. The core crate
defines the traits and orchestration logic; concrete implementations are
swapped in as plugins, so the same `Db`/`Collection` API can run fully
in-memory today and against other backends in the future.

## Status

Early stage / work in progress. The API surface is minimal (create
collections, insert/get/delete/scan documents) and only in-memory plugins are
implemented so far. Hash-based sharding is defined in the API but not yet
implemented.

## Workspace layout

| Crate | Description |
| --- | --- |
| [`crates/core`](crates/core) | `seed-core` — trait definitions (`Catalog`, `StorageEngine`, `ShardRouter`, `ShardRuntime`, `PlacementStrategy`, `QueryPlanner`, `CommandAdapter`) and the `Db`/`Collection`/`Kernel` orchestration logic. |
| [`crates/catalog-memory`](crates/catalog-memory) | `seed-catalog-memory` — in-memory `Catalog` implementation for collection metadata. |
| [`crates/engine-memory`](crates/engine-memory) | `seed-engine-memory` — in-memory `StorageEngine` implementation. |
| [`crates/router-single`](crates/router-single) | `seed-router-single` — `ShardRouter` implementation for the single-shard case. |
| [`crates/placement-local`](crates/placement-local) | `seed-placement-local` — `PlacementStrategy` implementation that places every shard locally. |
| [`crates/runtime-local`](crates/runtime-local) | `seed-runtime-local` — `ShardRuntime` implementation that executes shard operations against a local storage engine. |
| [`crates/seed-db`](crates/seed-db) | `seed-db` — umbrella crate that re-exports `seed-core` and wires up the default in-memory plugins behind the `memory` feature. |

## Getting started

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
seed-db = { git = "https://github.com/n25inc/seed-db" }
```

The default `memory` feature wires together the in-memory catalog, engine,
router, and placement plugins so you can open a database without composing
any plugins yourself:

```rust
use seed_db::{CollectionOptions, Db};

#[tokio::main]
async fn main() -> seed_db::Result<()> {
    let db = Db::builder().path("./data").open().await?;

    db.create_collection("users", CollectionOptions::default())
        .await?;

    let users = db.collection("users").await?;
    users
        .insert("u1", serde_json::json!({"name": "Alice", "age": 20}))
        .await?;

    let user = users.get("u1").await?;
    println!("user: {user:?}");

    let all = users.scan().await?;
    println!("scan: {all:?}");

    users.delete("u1").await?;
    Ok(())
}
```

See [`crates/seed-db/examples/embedded_smoke.rs`](crates/seed-db/examples/embedded_smoke.rs)
for a runnable version of this example:

```bash
cargo run -p seed-db --example embedded_smoke
```

## Architecture

`seed-core` defines five plugin traits that a `Db` is generic over:

- **`Catalog`** — stores collection metadata (names, options).
- **`StorageEngine`** — the underlying key/value storage for a shard.
- **`ShardRouter`** — maps a document/operation to a logical shard.
- **`PlacementStrategy`** — maps a logical shard to a physical placement (e.g. local).
- **`ShardRuntime`** — executes operations against the storage engine for a placed shard.

The `Kernel` ties these together to implement collection and document
operations, which are exposed through the `Db` and `Collection` handles. This
separation lets alternative backends (different storage engines, sharding
strategies, or placement schemes) be implemented without changing the public
API.

## Building and testing

```bash
cargo build --workspace
cargo test --workspace
```

## License

Licensed under the [GPL-3.0](LICENSE) license.
