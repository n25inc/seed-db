use seed_db::{CollectionOptions, Db};

#[tokio::test]
async fn end_to_end_smoke() {
    let db = Db::builder().open().await.expect("open database");

    db.create_collection("users", CollectionOptions::default())
        .await
        .expect("create collection");

    let users = db.collection("users").await.expect("open collection");

    users
        .insert("u1", serde_json::json!({"name": "Alice", "age": 20}))
        .await
        .expect("insert document");

    let user = users.get("u1").await.expect("get document");
    assert_eq!(user.unwrap()["name"], "Alice");

    let scan = users.scan().await.expect("scan collection");
    assert_eq!(scan.len(), 1);
    assert_eq!(scan[0].0.as_str(), "u1");

    users.delete("u1").await.expect("delete document");
    let missing = users.get("u1").await.expect("get after delete");
    assert!(missing.is_none());

    let empty = users.scan().await.expect("scan after delete");
    assert!(empty.is_empty());
}
