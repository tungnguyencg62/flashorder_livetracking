use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, prelude::FromRow};
use uuid::Uuid;

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct Product {
    pub id: Uuid,
    pub category_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub stock: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn list_products(
    pool: &PgPool,
    limit: i64,
    offset: i64,
) -> Result<Vec<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        "SELECT * FROM products ORDER BY created_at DESC, id DESC LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

pub async fn find_product_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

#[derive(Debug, FromRow, Serialize)]
pub struct Profile {
    pub id: Uuid,
    pub email: String,
    pub full_name: Option<String>,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn insert_profile(
    pool: &PgPool,
    id: Uuid,
    email: String,
    full_name: Option<String>,
) -> Result<Profile, sqlx::Error> {
    sqlx::query_as::<_, Profile>(
        "INSERT INTO profiles (id, email, full_name) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(id)
    .bind(email)
    .bind(full_name)
    .fetch_one(pool)
    .await
}

pub async fn upsert_profile(
    pool: &PgPool,
    id: Uuid,
    email: String,
) -> Result<Profile, sqlx::Error> {
    sqlx::query_as::<_, Profile>(
        "INSERT INTO profiles (id, email) 
        VALUES ($1, $2) 
        ON CONFLICT (id) DO UPDATE 
        SET email = EXCLUDED.email, updated_at = now() 
        RETURNING *",
    )
    .bind(id)
    .bind(email)
    .fetch_one(pool)
    .await
}

pub async fn find_profile_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Profile>, sqlx::Error> {
    sqlx::query_as::<_, Profile>("SELECT * FROM profiles WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test]
    async fn insert_roi_tim_lai_dung_profile(pool: PgPool) -> sqlx::Result<()> {
        let id = Uuid::new_v4();

        let inserted = insert_profile(
            &pool,
            id,
            "test@example.com".to_string(),
            Some("Test User".to_string()),
        )
        .await?;
        assert_eq!(inserted.email, "test@example.com");
        assert_eq!(inserted.full_name.as_deref(), Some("Test User"));

        let found = find_profile_by_id(&pool, id).await?;
        assert_eq!(found.map(|p| p.id), Some(id));

        Ok(())
    }

    #[sqlx::test]
    async fn khong_tim_thay_profile_tra_ve_none(pool: PgPool) -> sqlx::Result<()> {
        let result = find_profile_by_id(&pool, Uuid::new_v4()).await?;
        assert!(result.is_none());
        Ok(())
    }
    #[sqlx::test]
    async fn upsert_lan_dau_tao_moi_profile(pool: PgPool) -> sqlx::Result<()> {
        let id = Uuid::new_v4();

        let profile = upsert_profile(&pool, id, "first@example.com".to_string()).await?;

        assert_eq!(profile.id, id);
        assert_eq!(profile.email, "first@example.com");

        Ok(())
    }

    #[sqlx::test]
    async fn upsert_lan_hai_cung_id_cap_nhat_khong_tao_dong_moi(pool: PgPool) -> sqlx::Result<()> {
        let id = Uuid::new_v4();

        upsert_profile(&pool, id, "old@example.com".to_string()).await?;
        let updated = upsert_profile(&pool, id, "new@example.com".to_string()).await?;

        assert_eq!(updated.email, "new@example.com");

        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM profiles WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await?;
        assert_eq!(count, 1);

        Ok(())
    }
    #[sqlx::test]
    async fn list_products_tra_ve_dung_thu_tu_va_gioi_han(pool: PgPool) -> sqlx::Result<()> {
        let category_id = Uuid::new_v4();
        sqlx::query("INSERT INTO categories (id, name) VALUES ($1, $2)")
            .bind(category_id)
            .bind("Đồ ăn nhanh")
            .execute(&pool)
            .await?;

        for i in 1..=3i64 {
            sqlx::query(
                "INSERT INTO products (category_id, name, price, stock) VALUES ($1, $2, $3, $4)",
            )
            .bind(category_id)
            .bind(format!("Sản phẩm {i}"))
            .bind(Decimal::new(10000 * i, 0))
            .bind(100)
            .execute(&pool)
            .await?;
        }

        let page_1 = list_products(&pool, 2, 0).await?;
        assert_eq!(page_1.len(), 2);

        let page_2 = list_products(&pool, 2, 2).await?;
        assert_eq!(page_2.len(), 1);

        Ok(())
    }

    #[sqlx::test]
    async fn find_product_by_id_tim_thay_dung_san_pham(pool: PgPool) -> sqlx::Result<()> {
        let category_id = Uuid::new_v4();
        sqlx::query("INSERT INTO categories (id, name) VALUES ($1, $2)")
            .bind(category_id)
            .bind("Đồ ăn")
            .execute(&pool)
            .await?;

        let product_id: Uuid = sqlx::query_scalar(
        "INSERT INTO products (category_id, name, price, stock) VALUES ($1, 'Bánh mì', 15000, 20) RETURNING id",
    )
    .bind(category_id)
    .fetch_one(&pool)
    .await?;

        let found = find_product_by_id(&pool, product_id).await?;

        assert_eq!(found.map(|p| p.name), Some("Bánh mì".to_string()));

        Ok(())
    }

    #[sqlx::test]
    async fn find_product_by_id_khong_ton_tai_tra_ve_none(pool: PgPool) -> sqlx::Result<()> {
        assert!(find_product_by_id(&pool, Uuid::new_v4()).await?.is_none());
        Ok(())
    }
}
