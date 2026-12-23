use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("password hashing failed: {e}"))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok(),
        Err(_) => false,
    }
}

/// The hashing pool had no free slot within the queue timeout: the server is overloaded.
#[derive(Debug)]
pub struct PoolBusy;

/// Bounds how many password hashes run at once.
///
/// Each Argon2 hash holds ~19 MiB, so unbounded concurrency means unbounded memory. Worst-case hashing
/// memory is `concurrency * argon2_memory`. Requests that cannot get a slot within `queue_timeout` fail
/// fast (HTTP 503) instead of piling up.
#[derive(Clone)]
pub struct HashingPool {
    permits: Arc<Semaphore>,
    queue_timeout: Duration,
}

impl HashingPool {
    pub fn new(concurrency: usize, queue_timeout: Duration) -> Self {
        Self { permits: Arc::new(Semaphore::new(concurrency.max(1))), queue_timeout }
    }

    /// Verifies on the blocking pool. The permit is held until the hash finishes, even if the caller
    /// is cancelled, so the memory bound always holds.
    pub async fn verify(&self, password: String, hash: String) -> Result<bool, PoolBusy> {
        let permit = tokio::time::timeout(self.queue_timeout, self.permits.clone().acquire_owned())
            .await
            .map_err(|_| PoolBusy)?
            .map_err(|_| PoolBusy)?;
        let ok = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            verify_password(&password, &hash)
        })
        .await
        .unwrap_or(false);
        Ok(ok)
    }
}

pub async fn hash_password_async(password: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || hash_password(&password)).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_roundtrip() {
        let h = hash_password("correct horse").unwrap();
        assert!(verify_password("correct horse", &h));
        assert!(!verify_password("wrong", &h));
        assert!(!verify_password("x", "not-a-hash"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn pool_sheds_load_instead_of_queueing_forever() {
        let hash = hash_password("pw").unwrap();
        let pool = HashingPool::new(1, Duration::from_millis(20));

        // Occupy the only slot with a real (slow) hash.
        let busy = {
            let (pool, hash) = (pool.clone(), hash.clone());
            tokio::spawn(async move { pool.verify("pw".into(), hash).await })
        };
        tokio::time::sleep(Duration::from_millis(5)).await;

        assert!(pool.verify("pw".into(), hash).await.is_err(), "second request must be shed");
        assert!(busy.await.unwrap().unwrap(), "first request still completes correctly");
    }
}
