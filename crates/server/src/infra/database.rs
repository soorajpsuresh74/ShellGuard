// Database infrastructure

use sqlx::postgres::PgPool;
use std::env;

pub async fn create_pool() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PgPool::connect(&database_url).await
}

#[cfg(test)]
mod tests {
    // TODO: Add database tests
}
