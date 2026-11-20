use gitclip_gh_parser::queue_data;
use std::time::Duration;
use tokio::time::{MissedTickBehavior, interval};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let broker_client = redis::Client::open("redis://10.0.0.1:6379")?;
    let broker_conn = broker_client.get_multiplexed_async_connection().await?;

    let mut ticker = interval(Duration::from_mins(1));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        let conn_local = broker_conn.clone();

        ticker.tick().await;
        tokio::spawn(async move {
            _ = queue_data(conn_local).await;
        });
    }
}
