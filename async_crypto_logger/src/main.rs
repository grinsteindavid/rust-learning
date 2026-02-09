use serde::Deserialize;
use std::error::Error;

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

async fn fetch_price() -> Result<BitcoinPrice, Box<dyn Error>> {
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

    match fetch_price().await {
        Ok(bp) => println!("Fetched: {:?}", bp),
        Err(e) => println!("Error: {}", e),
    }
}