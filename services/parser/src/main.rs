use async_nats::jetstream::stream;
use gitclip_gh_parser::boundary::BoundaryTracker;
use gitclip_gh_parser::cfg::Config;
use gitclip_gh_parser::try_pull_batch;
use std::time::Duration;
use tokio::signal;
use tokio::signal::unix::{SignalKind, signal};
use tokio::time::{MissedTickBehavior, interval};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sigterm = signal(SignalKind::terminate())?;

    let cfg = Config::from_env();
    let nats = async_nats::connect("nats://nats:4222").await?;

    let jetstream = async_nats::jetstream::new(nats.clone());
    jetstream
        .get_or_create_stream(stream::Config {
            name: "PARSED".into(),
            subjects: vec!["snippets.new.>".into()],
            ..Default::default()
        })
        .await?;

    let octocrab = {
        let mut builder = octocrab::Octocrab::builder()
            .set_connect_timeout(Some(Duration::from_secs(5)))
            .set_read_timeout(Some(Duration::from_secs(5)))
            .add_retry_config(octocrab::service::middleware::retry::RetryConfig::Simple(3));
        if let Ok(token) = std::env::var("GITHUB_API_TOKEN") {
            builder = builder.personal_token(token);
        }

        builder.build()?
    };

    let state = Arc::new(State {
        cfg,
        nats,
        octocrab,
    });

    let mut parse_ticker = interval(Duration::from_mins(1));
    parse_ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    let mut boundary_ticker = interval(Duration::from_mins(60));
    boundary_ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = parse_ticker.tick() => {
                let jetstream = jetstream.clone();
                let octocrab = octocrab.clone();

                tokio::spawn(async move {
                    if let Err(err) = try_pull_batch(octocrab, jetstream).await {
                        eprintln!("Parsing job failed: {:?}", err);
                    }
                });
            }

            _ = boundary_ticker.tick() => {

            }

            _ = sigterm.recv() => {
                println!("Received SIGTERM, stopping...");
                break;
            }

            _ = signal::ctrl_c() => {
                println!("Received Ctrl+C, stopping...");
                break;
            }
        }
    }

    nats.drain().await?;
    Ok(())
}
