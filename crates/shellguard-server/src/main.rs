mod bootstrap;
mod config;
mod http;

use std::sync::Arc;
use std::time::Duration;

use shellguard_core::auth::service::AuthService;
use shellguard_core::security::password::HashingPool;
use shellguard_core::security::tokens::TokenService;
use shellguard_core::store::Store;
use shellguard_store_sqlite::SqliteStore;
use tracing_subscriber::EnvFilter;

use config::Config;

// mimalloc returns freed memory to the OS promptly; glibc malloc kept every hashing buffer cached per thread.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    // Cap the blocking pool: every extra thread is another stack and allocator cache.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .max_blocking_threads(32)
        .build()
        .expect("failed to build tokio runtime");

    if let Err(e) = runtime.block_on(run()) {
        tracing::error!("fatal: {e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), String> {
    let config = Config::load()?;

    let store: Arc<dyn Store> = Arc::new(SqliteStore::open(&config.db_path())?);
    bootstrap::ensure_admin(store.as_ref(), &config).await?;

    let tokens = TokenService::new(
        &config.jwt_secret,
        config.issuer.clone(),
        config.access_ttl_secs,
        config.refresh_ttl_secs,
    );
    let hashing = HashingPool::new(config.hash_concurrency, Duration::from_millis(config.hash_queue_ms));
    tracing::info!(
        "password hashing: max {} concurrent (~{} MiB peak), queue timeout {} ms",
        config.hash_concurrency,
        config.hash_concurrency * 19,
        config.hash_queue_ms
    );
    let auth = AuthService::new(store, tokens, hashing).await?;
    let app = http::router(auth);

    let listener = tokio::net::TcpListener::bind(&config.bind)
        .await
        .map_err(|e| format!("cannot bind {}: {e}", config.bind))?;
    tracing::info!("ShellGuard listening on http://{}", config.bind);
    axum::serve(listener, app).await.map_err(|e| e.to_string())
}
