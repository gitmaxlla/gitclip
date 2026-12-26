pub mod cfg;
pub mod state;

mod boundary;
mod lang;
mod limits;
mod rating;

use async_nats::jetstream::Context;
use chrono::{DateTime, Utc};
use limits::LimitManager;
use octocrab::{OctoBody, Page, models};
use rand::seq::SliceRandom;
use serde::Serialize;
use std::{error::Error, sync::Mutex};
use uuid::Uuid;

use rating::LinearModel;

const RATER: LinearModel = LinearModel {
    bias: -0.5415970683097839,
    coefs: [
        -0.23956751823425293,
        0.2620864510536194,
        -0.05160822719335556,
        0.6476288437843323,
        -0.19438616931438446,
        0.24685154855251312,
        0.8402032256126404,
        0.2587374448776245,
        0.08040554076433182,
        0.363343745470047,
    ],
};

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
    id: Uuid,
    lang_display_name: String,
    lang_client_name: String,
    content: String,
    path: String,
    url: String,
}

fn digest_snippet(repo_full_name: &str, file_path: &str, content: &str) -> Uuid {
    let mut hasher = blake3::Hasher::new();

    hasher.update(repo_full_name.as_bytes());
    hasher.update(file_path.as_bytes());
    hasher.update(content.as_bytes());

    let hash = hasher.finalize();
    let bytes: [u8; 16] = hash.as_bytes()[..16].try_into().unwrap();
    Uuid::from_bytes(bytes)
}

async fn parse_repos(
    octocrab: octocrab::Octocrab,
) -> Result<Vec<Repo>, Box<dyn Error + Send + Sync>> {
    let mut limits = LimitManager::new();
    let mut result: Vec<Repo> = Vec::new();

    let ext_to_lang = lang::build_ext_to_lang();
    let since: u64 = rand::random_range(0..=boundary::poke());

    println!("Using `since` seed <{}>", since);
    let repos: Page<models::Repository> = octocrab
        .get("/repositories", Some(&[("since", since.to_string())]))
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

        let (r_owner, r_name) = r_full_name.split_once("/").unwrap();

        if !limits.inc_req() || !limits.inc_req() {
            return Ok(result);
        }
        println!(
            "\nBrowsing repository <{}> @{} for source files...",
            r_name, r_owner
        );
        let repo_ls = match octocrab.repos(r_owner, r_name).get_content().send().await {
            Ok(content) => content,
            Err(e) => {
                println!("\tSkipping... {}", e);
                continue;
            }
        };

        let mut snippets: Vec<Snippet> = Vec::new();

        let mut files: Vec<octocrab::models::repos::Content> = repo_ls
            .items
            .iter()
            .filter(|item| item.r#type != "file")
            .cloned()
            .collect();

        files.shuffle(&mut rand::rng());

        for item in files {
            let Some(dot_idx) = item.name.rfind(".") else {
                continue;
            };

            let Some(lang) = ext_to_lang.get(&item.name[dot_idx..]) else {
                continue;
            };

            if limits.file_size_fits(item.size) {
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
            let file_bytes: Vec<u8> = octocrab
                .download(file_download_url, "application/vnd.github.v3.raw")
                .await?;

            let file_str = String::from_utf8(file_bytes)?;

            print!("\t\tRating and extracting top chunk...");

            let chunk = rating::guess_chunk(&file_str, &RATER, SNIPPET_LEN_LINES);

            if !limits.inc_r_snippet() {
                break;
            }

            snippets.push(Snippet {
                id: Uuid::nil(),
                lang_display_name: lang.display_name.clone(),
                lang_client_name: lang.client_name.clone(),
                content: chunk.clone(),
                path: item.path.clone(),
                url: file_url.clone(),
            });
        }

        if limits.queue_threshold_reached() {
            // the /repositores does not give most repo metadata back,
            // so we have to do +1 request
            if !limits.inc_req() {
                return Ok(result);
            }
            let repo = octocrab.repos(r_owner, r_name).get().await?;

            let r_description = repo.description.unwrap_or_else(|| {
                println!("Repository description didn't parse, ignoring...");
                "".to_string()
            });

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

            if !limits.inc_file() {
                return Ok(result);
            }

            for snippet in &mut snippets {
                snippet.id = digest_snippet(&r_full_name, &snippet.path, &snippet.content)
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
        } else if limits.dec_r_snippet() {
            println!("\t-> not enough snippets");
        }

        limits.r_next();
    }

    Ok(result)
}

pub async fn try_pull_batch(
    octocrab: octocrab::Octocrab,
    nats: Context,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let repos = parse_repos(octocrab).await?;
    for repo in repos {
        let repo_json = serde_json::to_string(&repo)?;
        let ack = nats.publish("snippets.new.>", repo_json.into()).await?;
        ack.await?;
    }

    Ok(())
}

pub async fn nudge_boundary(
    octocrab: octocrab::Octocrab,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    Ok(())
}
