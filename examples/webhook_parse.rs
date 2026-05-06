//! Demo: parse an inbound SMS webhook payload.

use clicksend_rs::webhook::parse_inbound_sms;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sample = br#"{
        "message_id": "abc123",
        "from": "+15551234567",
        "to": "+15557654321",
        "body": "STOP",
        "timestamp": 1700000000,
        "originator": "clicksend"
    }"#;

    let parsed = parse_inbound_sms(sample)?;
    println!("inbound from {:?}: {:?}", parsed.from, parsed.body);
    Ok(())
}
