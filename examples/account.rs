//! Show account balance + info.

use clicksend_rs::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = std::env::var("CLICKSEND_USERNAME")?;
    let key = std::env::var("CLICKSEND_API_KEY")?;

    let c = Client::new(user, key);
    let env = c.account().get().await?;
    let data = env.data.unwrap_or_default();
    println!(
        "user_id={:?} username={:?} balance={:?} email={:?}",
        data.user_id,
        data.username,
        data.balance,
        data.email()
    );
    Ok(())
}
