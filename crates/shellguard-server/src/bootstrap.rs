use shellguard_core::security::{password::hash_password_async, random_token};
use shellguard_core::store::Store;

use crate::config::Config;

/// First run only: create the admin account. No default password ships with the product.
pub async fn ensure_admin(store: &dyn Store, config: &Config) -> Result<(), String> {
    if store.user_count().await? > 0 {
        return Ok(());
    }
    let (password, generated) = match &config.admin_password {
        Some(p) => (p.clone(), false),
        None => (random_token(15), true),
    };
    let hash = hash_password_async(password.clone()).await?;
    if store.bootstrap_admin("admin", "admin@shellguard.local", &hash).await? {
        if generated {
            tracing::warn!("=====================================================");
            tracing::warn!(" Initial admin account created");
            tracing::warn!("   username: admin");
            tracing::warn!("   password: {password}");
            tracing::warn!(" This is shown ONCE. Change it after first login.");
            tracing::warn!("=====================================================");
        } else {
            tracing::info!("initial admin account created from SHELLGUARD_ADMIN_PASSWORD");
        }
    }
    Ok(())
}
