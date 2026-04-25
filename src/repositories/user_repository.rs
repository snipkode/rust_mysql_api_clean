use sqlx::MySqlPool;

use crate::models::user::{CreateUserRequest, UpdateUserRequest, User};

pub async fn find_all(pool: &MySqlPool) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        "SELECT id, name, email FROM users ORDER BY id DESC"
    )
    .fetch_all(pool)
    .await
}

pub async fn find_by_id(pool: &MySqlPool, id: i32) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        "SELECT id, name, email FROM users WHERE id = ?",
        id
    )
    .fetch_optional(pool)
    .await
}

pub async fn create(pool: &MySqlPool, payload: CreateUserRequest) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "INSERT INTO users (name, email) VALUES (?, ?)",
        payload.name,
        payload.email
    )
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

pub async fn update(
    pool: &MySqlPool,
    id: i32,
    payload: UpdateUserRequest,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE users SET name = ?, email = ? WHERE id = ?",
        payload.name,
        payload.email,
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn delete(pool: &MySqlPool, id: i32) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!("DELETE FROM users WHERE id = ?", id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected())
}
