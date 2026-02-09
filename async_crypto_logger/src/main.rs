use serde::Deserialize;
use std::error::Error;
use tokio::sync::mpsc; // Import channels
use std::time::Duration; // For sleep

// 1. The outer wrapper: {"bitcoin": ...}
#[derive(Debug, Deserialize)]
struct CoinGeckoResponse {
    bitcoin: CurrencyData,
}

// 2. The inner wrapper: {"usd": 123.45}
#[derive(Debug, Deserialize)]
struct CurrencyData {
    usd: f64, // CoinGecko returns a number, not a string!
}

#[derive(Debug)]
struct BitcoinPrice {
    price: f64,
    timestamp: i64,
}

async fn fetch_price() -> Result<BitcoinPrice, Box<dyn Error + Send + Sync>> {
    let url = "https://api.coingecko.com/api/v3/simple/price?ids=bitcoin&vs_currencies=usd";

    // 1. Send request (CoinGecko requires a User-Agent sometimes, but let's try simple first)
    let resp = reqwest::Client::new()
        .get(url)
        .header("User-Agent", "rust-learning-bot") // Good practice
        .send()
        .await?;

    // 2. Parse JSON
    let response: CoinGeckoResponse = resp.json().await?;

    // 3. Extract data
    let price = response.bitcoin.usd;
    let timestamp = chrono::Utc::now().timestamp();

    Ok(BitcoinPrice { price, timestamp })
}

#[tokio::main]
async fn main() {
    println!("Async Crypto Logger Starting...");

    // 1. Create a Channel
    // tx = Transmitter (Producer), rx = Receiver (Consumer)
    // Buffer size 32 means it can hold 32 messages before the sender has to wait.
    let (tx, mut rx) = mpsc::channel::<BitcoinPrice>(32);

    // 2. Spawn the Producer Task
    let producer_handle = tokio::spawn(async move {
        loop {
            match fetch_price().await {
                Ok(price) => {
                    println!("Producer: Sending price ${}", price.price);
                    if let Err(e) = tx.send(price).await {
                        println!("Receiver dropped, stopping producer: {}", e);
                        break;
                    }
                }
                Err(e) => println!("Producer Error: {}", e),
            }
            // Wait 5 seconds before next fetch
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    });

    // 3. The Consumer Loop (Main Thread)
    // We receive messages while the channel is open
    while let Some(price) = rx.recv().await {
        println!("Consumer: Received price ${} at {}", price.price, price.timestamp);
    }
    
    // If we get here, the channel closed.
    // Wait for the producer to finish (it won't, unless we stop it, which we'll do later)
    let _ = producer_handle.await;
}