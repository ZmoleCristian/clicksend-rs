//! Live API tests. All `#[ignore]` so they never run by accident.
//! Run manually:
//!   cargo test --test live -- --ignored sms_price_async --nocapture
//!
//! `sms_price` is FREE (estimate only). `sms_send` actually charges money — gated extra.

use clicksend_rs::{Client, SmsMessage, SmsMessageCollection};

fn creds() -> (String, String, String) {
    dotenvy::dotenv().ok();
    let user = std::env::var("CLICKSEND_USERNAME").expect("CLICKSEND_USERNAME");
    let key = std::env::var("CLICKSEND_API_KEY").expect("CLICKSEND_API_KEY");
    let phone = std::env::var("CLICKSEND_TEST_PHONE").expect("CLICKSEND_TEST_PHONE");
    (user, key, phone)
}

#[tokio::test]
#[ignore]
async fn account_async() {
    let (u, k, _) = creds();
    let c = Client::new(u, k);
    let env = c.account().get().await.expect("account");
    println!("{env:#?}");
    assert_eq!(env.http_code, 200);
}

#[tokio::test]
#[ignore]
async fn sms_price_async() {
    let (u, k, phone) = creds();
    let c = Client::new(u, k);
    let coll = SmsMessageCollection::new(vec![SmsMessage::new(phone, "price check")]);
    let env = c.sms().price(&coll).await.expect("price");
    println!("{env:#?}");
    assert_eq!(env.http_code, 200);
}

/// COSTS MONEY — do not enable casually.
#[tokio::test]
#[ignore]
async fn sms_send_async_costs_money() {
    let (u, k, phone) = creds();
    let c = Client::new(u, k);
    let coll = SmsMessageCollection::new(vec![SmsMessage::new(
        phone,
        "clicksend-rs hello from rust",
    )]);
    let env = c.sms().send(&coll).await.expect("send");
    println!("{env:#?}");
    assert_eq!(env.http_code, 200);
}

#[tokio::test]
#[ignore]
async fn sms_history_async() {
    let (u, k, _) = creds();
    let c = Client::new(u, k);
    let env = c.sms().history(&[("limit", "5")]).await.expect("history");
    println!("{env:#?}");
    assert_eq!(env.http_code, 200);
}

#[tokio::test]
#[ignore]
async fn sms_receipts_async() {
    let (u, k, _) = creds();
    let c = Client::new(u, k);
    let env = c.sms().receipts(&[("limit", "5")]).await.expect("receipts");
    println!("{env:#?}");
    assert_eq!(env.http_code, 200);
}

#[tokio::test]
#[ignore]
async fn sms_inbound_async() {
    let (u, k, _) = creds();
    let c = Client::new(u, k);
    let env = c.sms().inbound(&[("limit", "5")]).await.expect("inbound");
    println!("{env:#?}");
    assert_eq!(env.http_code, 200);
}

#[tokio::test]
#[ignore]
async fn debug_redacts_api_key() {
    let c = Client::new("user", "supersecret");
    let s = format!("{:?}", c);
    assert!(s.contains("<redacted>"));
    assert!(!s.contains("supersecret"));
    println!("{s}");
}

#[cfg(feature = "blocking")]
#[test]
#[ignore]
fn sms_price_blocking() {
    use clicksend_rs::BlockingClient;
    let (u, k, phone) = creds();
    let c = BlockingClient::new(u, k);
    let coll = SmsMessageCollection::new(vec![SmsMessage::new(phone, "price check")]);
    let env = c.sms().price(&coll).expect("price");
    println!("{env:#?}");
    assert_eq!(env.http_code, 200);
}
