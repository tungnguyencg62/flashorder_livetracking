use std::sync::Arc;

use sqlx::PgPool;

use crate::{cache::ProductCache, config::Config, revocation::RevocationStore};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: PgPool,
    pub revocation: Arc<dyn RevocationStore>,
    pub product_cache: Arc<dyn ProductCache>,
}
#[cfg(test)]
impl AppState {
    /// Dựng AppState cho test KHÔNG cần Postgres thật đang chạy.
    /// `db` chỉ là pool "lazy" (connect_lazy không mở kết nối thật ngay) —
    /// chỉ dùng được cho test không thực sự chạy query qua state.db
    /// (ví dụ info, echo). Test cần DB thật phải dùng #[sqlx::test] (bước 13).
    pub fn for_test(port: u16) -> Self {
        // AppState {
        //     config: Arc::new(Config {
        //         port,
        //         database_url: "postgres://test".to_string(),
        //         jwt_secret: "test-secret".to_string(),
        //         jwt_issuer: "http://localhost:9999/auth/v1".to_string(),
        //         jwt_audience: "authenticated".to_string(),
        //     }),
        //     db: sqlx::postgres::PgPoolOptions::new()
        //         .connect_lazy("postgres://test")
        //         .expect("connect_lazy không lỗi vì chưa thực sự mở kết nối"),
        // }
        let db = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://test")
            .expect("connect_lazy không lỗi vì chưa thực sự mở kết nối");
        Self::for_test_with_db(db)
    }
    pub fn for_test_with_db(db: PgPool) -> Self {
        AppState {
            config: Arc::new(Config {
                port: 4000,
                database_url: "postgres://test".to_string(),
                jwt_secret: "test-secret".to_string(),
                jwt_issuer: "http://localhost:9999/auth/v1".to_string(),
                jwt_audience: "authenticated".to_string(),
                redis_url: "redis://127.0.0.1:6379/".to_string(),
                gotrue_url: "http://127.0.0.1:9".to_string(),
            }),
            db,
            revocation: Arc::new(crate::revocation::InMemoryRevocationStore::new()),
            product_cache: Arc::new(crate::cache::InMemoryProductCache::new()),
        }
    }
}
