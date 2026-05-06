//! Send a real SMS — costs money.
//!
//! Run: `CLICKSEND_USERNAME=u CLICKSEND_API_KEY=k cargo run --example sms_send -- +1234567890 "hello"`

use clicksend_rs::{Client, SmsMessage, SmsMessageCollection};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = std::env::var("CLICKSEND_USERNAME")?;
    let key = std::env::var("CLICKSEND_API_KEY")?;
    let to = std::env::args().nth(1).expect("usage: <phone> <body>");
    let body = std::env::args().nth(2).expect("usage: <phone> <body>");

    let c = Client::builder(user, key)
        .timeout(Duration::from_secs(20))
        .build()?;

    let coll = SmsMessageCollection::new(vec![SmsMessage::new(to, body)]);
    let env = c.sms().send(&coll).await?;
    println!("{env:#?}");
    Ok(())
}
