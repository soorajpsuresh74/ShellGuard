#![allow(clippy::unwrap_used)] // tests may unwrap freely

use shellguard_core::domain::RefreshOutcome;
use shellguard_core::store::Store;
use shellguard_store_sqlite::SqliteStore;

async fn store_with_admin() -> SqliteStore {
    let store = SqliteStore::open_in_memory().unwrap();
    assert!(store.bootstrap_admin("admin", "admin@example.test", "hash").await.unwrap());
    store
}

#[tokio::test]
async fn bootstrap_creates_admin_once() {
    let store = store_with_admin().await;
    assert_eq!(store.user_count().await.unwrap(), 1);
    // A second bootstrap must be a no-op.
    assert!(!store.bootstrap_admin("evil", "evil@example.test", "hash").await.unwrap());
    assert_eq!(store.user_count().await.unwrap(), 1);

    let admin = store.find_user_by_username("admin").await.unwrap().unwrap();
    assert_eq!(admin.tenant_name, "Administration");
    assert!(admin.role_id.is_some());
    assert!(store.find_user_by_username("nobody").await.unwrap().is_none());
}

#[tokio::test]
async fn refresh_token_is_single_use_and_reuse_revokes_all_sessions() {
    let store = store_with_admin().await;
    let admin = store.find_user_by_username("admin").await.unwrap().unwrap();
    store.save_refresh_token(&admin.id, "hash-a", 4_000_000_000).await.unwrap();
    store.save_refresh_token(&admin.id, "hash-b", 4_000_000_000).await.unwrap();

    assert!(matches!(store.redeem_refresh_token("hash-a", 1).await.unwrap(), RefreshOutcome::Redeemed(_)));
    // Presenting the already-used token again looks like theft...
    assert!(matches!(store.redeem_refresh_token("hash-a", 1).await.unwrap(), RefreshOutcome::Reused));
    // ...so the user's other sessions are gone too.
    assert!(matches!(store.redeem_refresh_token("hash-b", 1).await.unwrap(), RefreshOutcome::NotFound));
}

#[tokio::test]
async fn expired_and_unknown_tokens_are_rejected() {
    let store = store_with_admin().await;
    let admin = store.find_user_by_username("admin").await.unwrap().unwrap();
    store.save_refresh_token(&admin.id, "old", 100).await.unwrap();
    assert!(matches!(store.redeem_refresh_token("old", 200).await.unwrap(), RefreshOutcome::Expired));
    assert!(matches!(store.redeem_refresh_token("missing", 200).await.unwrap(), RefreshOutcome::NotFound));
}

#[tokio::test]
async fn revoked_token_cannot_be_redeemed() {
    let store = store_with_admin().await;
    let admin = store.find_user_by_username("admin").await.unwrap().unwrap();
    store.save_refresh_token(&admin.id, "t", 4_000_000_000).await.unwrap();
    store.revoke_refresh_token("t").await.unwrap();
    assert!(matches!(store.redeem_refresh_token("t", 1).await.unwrap(), RefreshOutcome::NotFound));
}
