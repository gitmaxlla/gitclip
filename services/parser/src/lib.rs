mod boundary;
mod lang;
mod limits;

use chrono::{DateTime, Utc};
use limits::LimitManager;
use octocrab::{Page, models};
use redis::AsyncCommands;
use redis::aio::MultiplexedConnection;
use serde::Serialize;
use std::error::Error;
use std::time::Duration;

const BOUNDARY_FB: u64 = 500_000_000;

// TODO: ID boundary discovery with exponential+binary search
// function goes here
fn poke_boundary() -> u64 {
    BOUNDARY_FB
}

#[derive(Serialize, Debug)]
pub struct Repo {
    full_name: String,
    owner_avatar_url: String,
    description: String,
    stargazers_count: u32,
    last_parsed_at: DateTime<Utc>,
    topics: Vec<String>,
    snippets: Vec<Snippet>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Snippet {
    lang_display_name: String,
    lang_client_name: String,
    content: String,
    path: String,
    url: String,
}

pub async fn parse_repos() -> Result<Vec<Repo>, Box<dyn Error + Send + Sync>> {
    let mut limits = LimitManager::new();
    let mut result: Vec<Repo> = Vec::new();

    let ext_to_lang = lang::build_ext_to_lang();
    let rnd_since: u64 = rand::random_range(0..=poke_boundary());
    let rnd_picker_params = [("since", rnd_since.to_string())];

    let fetcher = {
        let mut builder = octocrab::Octocrab::builder()
            .set_connect_timeout(Some(Duration::from_secs(5)))
            .set_read_timeout(Some(Duration::from_secs(5)))
            .add_retry_config(octocrab::service::middleware::retry::RetryConfig::Simple(3));
        if let Ok(token) = std::env::var("GITHUB_API_TOKEN") {
            builder = builder.personal_token(token);
        }

        builder.build()?
    };

    if !limits.inc_req() {
        return Ok(result);
    }

    println!("Using `since` seed <{}>", rnd_since);
    let repos: Page<models::Repository> = fetcher
        .get("/repositories", Some(&rnd_picker_params))
        .await?;
    println!("Got metadata for {} repositories", repos.items.len());

    for repo in repos.items {
        if !limits.inc_repo() {
            return Ok(result);
        }

        let Some(r_full_name) = repo.full_name else {
            println!("Repository full name didn't parse, skipping...");
            continue;
        };

        let Some((r_owner, r_name)) = r_full_name.split_once("/") else {
            println!("Repository address didn't parse, skipping...");
            continue;
        };

        if !limits.inc_req() || !limits.inc_req() {
            return Ok(result);
        }
        println!(
            "\nBrowsing repository <{}> @{} for source files...",
            r_name, r_owner
        );
        let repo_ls = match fetcher.repos(r_owner, r_name).get_content().send().await {
            Ok(content) => content,
            Err(e) => {
                println!("\tSkipping... {}", e);
                continue;
            }
        };

        let mut snippets: Vec<Snippet> = Vec::new();

        for item in repo_ls.items {
            if item.r#type != "file" {
                continue;
            }

            let Some(dot_idx) = item.name.rfind(".") else {
                continue;
            };

            let Some(lang) = ext_to_lang.get(&item.name[dot_idx..]) else {
                continue;
            };

            if item.size <= limits.file_size() {
                print!("\tFound file <{}> in {}", item.name, lang.display_name);
            } else {
                continue;
            }

            let Some(file_url) = item.html_url else {
                continue;
            };

            let Some(file_download_url) = item.download_url else {
                continue;
            };

            if !limits.inc_req() || !limits.inc_file() {
                return Ok(result);
            }
            if !limits.inc_r_file() {
                break;
            }
            println!(", downloading...");
            let file_bytes: Vec<u8> = fetcher
                .download(file_download_url, "application/vnd.github.v3.raw")
                .await?;

            let file_str = String::from_utf8(file_bytes)?;

            print!("\t\tChunking...");

            let lines: Vec<&str> = file_str.lines().collect();

            let chunks: Vec<String> = if lines.len() < 30 {
                Vec::new()
            } else {
                (0..lines.len())
                    .step_by(28)
                    .map(|start| {
                        let end = (start + 30).min(lines.len());
                        lines[start..end].join("\n")
                    })
                    .collect()
            };

            println!(" Found {} chunks...", chunks.len());

            for chunk in chunks {
                if !limits.inc_r_snippet() {
                    break;
                }

                snippets.push(Snippet {
                    lang_display_name: lang.display_name.clone(),
                    lang_client_name: lang.client_name.clone(),
                    content: chunk,
                    path: item.path.clone(),
                    url: file_url.clone(),
                });
            }
        }

        if limits.queue_threshold_reached() {
            // the /repositores does not give most repo metadata back,
            // so we have to do +1 request
            if !limits.inc_req() {
                return Ok(result);
            }
            let repo = fetcher.repos(r_owner, r_name).get().await?;

            let Some(r_description) = repo.description else {
                println!("Repository description count didn't parse, skipping...");
                continue;
            };

            let Some(r_stargazers_count) = repo.stargazers_count else {
                println!("Repository stargazers count didn't parse, skipping...");
                continue;
            };

            let Some(r_topics) = repo.topics else {
                println!("Repository topics didn't parse, skipping...");
                continue;
            };

            let Some(r_owner_avatar_url) = repo
                .owner
                .as_ref()
                .map(|owner| owner.avatar_url.to_string())
            else {
                println!("Repository owner avatar url didn't parse, skipping...");
                continue;
            };

            let mut snippets_to_add = 0;
            while limits.dec_r_snippet() {
                snippets_to_add += 1;
            }

            println!("<- adding {} snippets", snippets_to_add);
            result.push(Repo {
                topics: r_topics,
                full_name: r_full_name,
                description: r_description,
                owner_avatar_url: r_owner_avatar_url,
                stargazers_count: r_stargazers_count,
                last_parsed_at: Utc::now(),
                snippets: snippets[..snippets_to_add].to_vec(),
            });

            if !limits.consume_r_snippet() {
                return Ok(result);
            }
        } else if limits.dec_r_snippet() {
            println!("\t-> not enough snippets");
        }

        limits.r_next();
    }

    Ok(result)
}

pub async fn queue_data(
    mut broker_conn: MultiplexedConnection,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let data = parse_repos().await?;
    for repo in data {
        let repo_json = serde_json::to_string(&repo)?;
        broker_conn.lpush::<_, _, ()>("parsed", &repo_json).await?;
    }

    Ok(())
}
