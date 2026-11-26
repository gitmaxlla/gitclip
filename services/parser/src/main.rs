use gitclip_gh_parser::queue_data;
use std::time::Duration;
use tokio::signal;
use tokio::time::{MissedTickBehavior, interval};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let broker_client = redis::Client::open("redis://valkey:6379")?;
    let broker_conn = broker_client.get_multiplexed_async_connection().await?;

    let mut ticker = interval(Duration::from_mins(1));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                let conn_local = broker_conn.clone();
                tokio::spawn(async move {
                    if let Err(err) = queue_data(conn_local).await {
                        eprintln!("Parsing job failed: {:?}", err);
                    }
                });
            }

            _ = signal::ctrl_c() => {
                println!("Received Ctrl+C, stopping...");
                break;
            }
        }
    }

    Ok(())
}
