use std::error::Error;
use crate::models::{BitcoinPrice, CoinGeckoResponse}; // Import from models.rs

// Note: Function must be 'pub'
pub async fn fetch_price() -> Result<BitcoinPrice, Box<dyn Error + Send + Sync>> {
    let url = "https://api.coingecko.com/api/v3/simple/price?ids=bitcoin&vs_currencies=usd";

    let resp = reqwest::Client::new()
        .get(url)
        .header("User-Agent", "rust-learning-bot")
        .send()
        .await?;

    let response: CoinGeckoResponse = resp.json().await?;

    let price = response.bitcoin.usd;
    let timestamp = chrono::Utc::now().timestamp();

    Ok(BitcoinPrice { price, timestamp })
}