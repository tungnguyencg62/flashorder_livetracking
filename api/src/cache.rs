use std::time::Duration;

use async_trait::async_trait;
use redis::aio::ConnectionManager;

pub async fn connect(redis_url: &str) -> Result<ConnectionManager, redis::RedisError> {
    let client = redis::Client::open(redis_url)?;

    client.get_connection_manager().await
}

#[async_trait]
pub trait ProductCache: Send + Sync {
    async fn get(&self, key: &str) -> Option<String>;
    async fn set(&self, key: &str, value: String, ttl: Duration);
    async fn invalidate(&self, key: &str);
}

pub struct RedisProductCache {
    conn: ConnectionManager,
}

impl RedisProductCache {
    pub fn new(conn: ConnectionManager) -> Self {
        Self { conn }
    }
}

#[async_trait]
impl ProductCache for RedisProductCache {
    async fn get(&self, key: &str) -> Option<String> {
        let mut conn = self.conn.clone();
        match redis::cmd("GET")
            .arg(key)
            .query_async::<Option<String>>(&mut conn)
            .await
        {
            Ok(value) => value,
            Err(err) => {
                tracing::warn!("Lỗi đọc cache key={key}: {err}");
                None
            }
        }
    }
    async fn set(&self, key: &str, value: String, ttl: Duration) {
        let mut conn = self.conn.clone();
        if let Err(err) = redis::cmd("SET")
            .arg(key)
            .arg(value)
            .arg("EX")
            .arg(ttl.as_secs())
            .query_async::<()>(&mut conn)
            .await
        {
            tracing::warn!("Lỗi ghi cache key={key}: {err}");
        }
    }
    async fn invalidate(&self, key: &str) {
        let mut conn = self.conn.clone();
        if let Err(err) = redis::cmd("DEL")
            .arg(key)
            .query_async::<()>(&mut conn)
            .await
        {
            tracing::warn!("Lỗi xóa cache key={key}: {err}");
        }
    }
}

#[cfg(test)]
pub struct InMemoryProductCache {
    store: std::sync::Mutex<std::collections::HashMap<String, String>>,
}

#[cfg(test)]
impl InMemoryProductCache {
    pub fn new() -> Self {
        Self {
            store: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }
}

#[cfg(test)]
#[async_trait]
impl ProductCache for InMemoryProductCache {
    async fn get(&self, key: &str) -> Option<String> {
        self.store.lock().unwrap().get(key).cloned()
    }

    async fn set(&self, key: &str, value: String, _ttl: Duration) {
        self.store
            .lock()
            .unwrap()
            .insert(key.to_string(), value.to_string());
    }

    async fn invalidate(&self, key: &str) {
        self.store.lock().unwrap().remove(key);
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn ket_noi_va_ping_thanh_cong() {
        let redis_url = std::env::var("REDIS_URL")
            .expect("cần REDIS_URL — nhớ `source .env` và `docker compose up -d redis`");

        let mut conn = connect(&redis_url).await.expect("không kết nối được Redis");

        let pong: String = redis::cmd("PING")
            .query_async(&mut conn)
            .await
            .expect("PING phải thành công");

        assert_eq!(pong, "PONG");
    }

    #[tokio::test]
    async fn set_get_invalidate_hoat_dong_dung() {
        let redis_url = std::env::var("REDIS_URL").expect("cần REDIS_URL");
        let conn = connect(&redis_url).await.expect("không kết nối được Redis");
        let cache = RedisProductCache::new(conn);
        let key = format!("test:cache:{}", Uuid::new_v4());

        cache
            .set(&key, "gia-tri-mau".to_string(), Duration::from_secs(10))
            .await;
        assert_eq!(cache.get(&key).await.as_deref(), Some("gia-tri-mau"));

        cache.invalidate(&key).await;
        assert_eq!(cache.get(&key).await, None);
    }
}
