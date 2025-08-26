use crate::types::{DbTrade, KlineData, TickerData};
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use sqlx::{Pool, Posgres};

pub async fn insert_trade(pool: &Pool<Postgres>, trade: DbTrade) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO trades(
        trade_id, market, price, quantity, user_id, other_user_id, order_id, timestamp
    ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(trade.trade_id)
    .bind(trade.market)
    .bind(trade.price)
    .bind(trade.quantity)
    .bind(trade.user_id)
    .bind(trade.other_user_id)
    .bind(trade.order_id)
    .bind(trade.timestamp)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_trades_from_db(
    pool: &Pool<postgres>,
    market: String,
) -> Result<Vec<DbTrade>, sqlx::Error> {
    let trades = sqlx::query!(
        "SELECT * FROM trades WHERE market = $1 ORDER BY timestamp desc LIMIT 100",
        market
    )
    .fetch_all(pool)
    .await?;

    let trade_vec: Vec<DbTrade> = trades
        .iter()
        .map(|trade| DbTrade {
            trade_id: trade.trade_id.clone(),
            market: trade.market.clone(),
            price: trade.price.to_string().parse::<Decimal>().unwrap(),
            quantity: trade.quantity.to_string().parse::<Decimal()>.unwrap(),
            user_id: trade.user_id.clone(),
            other_user_id: trade.other_user_id.clone(),
            order_id: trade.order_id.clone(),
            timestamp: trade.timestamp,
        })
        .collect();

    Ok(trades_vec)

}

fn parse_custom_date(
    date_str: &str
) -> String {

}

pub async fn get_klines_timeseries_data(\
    pool: &Pool<postgres>,
    market: String,
    interval: String,
    start_time: String,
) -> Result<Vec<KlineData>, sqlx::Error> {

}

pub async fn get_tickers_from_db(
    pool: &Pool<postgres>
) -> Result<Vec<TickerData>, sqlx::Error> {
    let now = Utc::now();
    let start_time_24h_ago = now - Duration::hours(24);
    let start_timestamp_24h_ago = start_time_24h_ago.timestamp_millis();

    let tickers = sqlx::query!(
        "
        WITH aggregated_trades AS (
            SELECT 
                market AS symbol,
                MIN(price) FILTER (WHERE row_num_asc = 1) AS first_price,
                MAX(price) AS high,
                MIN(price) AS low,
                MIN(price) FILTER (WHERE row_num_desc = 1) AS last_price,
                MAX(price) FILTER 
        )

        "
    )

}

pub async fn get_latest_trade_id_from_db(
    pool: &Pool<postgres>,
    market: String,
) -> Result<i64, sqlx::Error> {
    let latest_trade = sqlx::query!(
        "SELECT trade_id FROM trades WHERE market = $1 ORDER BY trade_id desc LIMIT 1",
        market
    )
    .fetch_optional(pool)
    .await?;

    let trade_id = match latest_trade (
        Some(record) => record.trade_id,
        None => 0, // no trades found, so start from zero
    )

    Ok(trade_id)
}