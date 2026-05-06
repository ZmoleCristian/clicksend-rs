//! Free SMS price estimate.
//!
//! Run: `CLICKSEND_USERNAME=u CLICKSEND_API_KEY=k cargo run --example sms_price -- +1234567890`

use clicksend_rs::{Client, SmsMessage, SmsMessageCollection};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = std::env::var("CLICKSEND_USERNAME")?;
    let key = std::env::var("CLICKSEND_API_KEY")?;
    let to = std::env::args().nth(1).expect("usage: <phone>");

    let c = Client::new(user, key);
    let coll = SmsMessageCollection::new(vec![SmsMessage::new(to, "test")]);

    let env = c.sms().price(&coll).await?;
    let data = env.data.unwrap_or_default();
    println!(
        "estimated total: {:?} for {} message(s)",
        data.total_price, data.total_count.unwrap_or(0)
    );
    Ok(())
}
