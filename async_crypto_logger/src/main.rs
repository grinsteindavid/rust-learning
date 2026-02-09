// 1. Declare the modules (look for files named models.rs and fetcher.rs)
mod models;
mod fetcher;

use tokio::sync::mpsc;
use std::time::Duration;
use sqlx::sqlite::SqlitePoolOptions;
use std::error::Error;

// Use the public items from our modules
use crate::models::BitcoinPrice;
use crate::fetcher::fetch_price;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Async Crypto Logger Starting...");

    // --- DB SETUP ---
    let db_url = "sqlite://crypto.db?mode=rwc";
    let pool = SqlitePoolOptions::new()
        .connect(db_url)
        .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS prices (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            price REAL NOT NULL,
            timestamp INTEGER NOT NULL
        )"
    )
    .execute(&pool)
    .await?;
    println!("Database ready.");

    // --- CONCURRENCY SETUP ---
    let (tx, mut rx) = mpsc::channel::<BitcoinPrice>(32);

    // Producer Task
    tokio::spawn(async move {
        loop {
            match fetch_price().await {
                Ok(price) => {
                    println!("Producer: Sending price ${}", price.price);
                    if tx.send(price).await.is_err() { break; }
                }
                Err(e) => println!("Producer Error: {}", e),
            }
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    });

    // Consumer Loop
    while let Some(price) = rx.recv().await {
        println!("Consumer: Saving price ${}", price.price);
        
        sqlx::query("INSERT INTO prices (price, timestamp) VALUES (?, ?)")
            .bind(price.price)
            .bind(price.timestamp)
            .execute(&pool)
            .await?;
    }

    Ok(())
}