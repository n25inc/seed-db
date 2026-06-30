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
    let deleted = users.get("u1").await?;
    assert!(deleted.is_none());

    Ok(())
}
