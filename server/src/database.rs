use sqlx::{sqlite::{SqlitePoolOptions, SqliteConnectOptions}, SqlitePool};
use crate::errors::{Result, Error};
use std::str::FromStr;

pub type Connection = SqlitePool;

pub type Id = i64;
pub type Integer = i64;
pub type Float = f64;
pub type Bool = bool;
pub type Date = chrono::NaiveDateTime;

pub async fn connection() -> Result<SqlitePool> {
    let options = SqliteConnectOptions::from_str(&"./db.sqlite")
        .unwrap()
        .create_if_missing(true);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .map_err(|e| {
            eprintln!("Database connection error: {}", e);
            Error::DatabaseFailToConnect
        })
}


pub async fn init_database() -> Result<()> {
    let database = connection().await?;

    let queries = std::fs::read_to_string("./migirations/001.1_init.sql")
        .map_err(|e| {
            eprintln!("Failed to read migration file: {}", e);
            Error::DatabaseFailToConnect
        })?;

    sqlx::query(&queries)
        .execute(&database)
        .await
        .map_err(|e| {
            eprintln!("Failed to execute migration: {}", e);
            Error::DatabaseFailToConnect
        })?;

    Ok(())
}
