use serde::Deserialize;

// 1. The outer wrapper
#[derive(Debug, Deserialize)]
pub struct CoinGeckoResponse {
    pub bitcoin: CurrencyData,
}

// 2. The inner wrapper
#[derive(Debug, Deserialize)]
pub struct CurrencyData {
    pub usd: f64,
}

// 3. The clean data struct
#[derive(Debug)]
pub struct BitcoinPrice {
    pub price: f64,
    pub timestamp: i64,
}