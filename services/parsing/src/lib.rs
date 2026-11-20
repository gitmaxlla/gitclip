mod lang;

use chrono::{DateTime, Utc};
use octocrab::{Page, models};
use redis::AsyncCommands;
use redis::aio::MultiplexedConnection;
use serde::Serialize;
use std::error::Error;
use std::time::Duration;

const BOUNDARY_FB: u64 = 500_000_000;
const REQUESTS_LIMIT: usize = 80;
const REPOS_LIMIT: usize = 10;
const FILES_LIMIT: usize = 10;
const SNIPPETS_LIMIT: usize = 10;

const PER_REPO_FILES_LIMIT: usize = 3;
const PER_REPO_SNIPPETS_LIMIT: usize = 1;
const PER_REPO_SNIPPETS_MIN: usize = 1;

const FILE_SIZE_LIMIT: i64 = 1_000_000;

// TODO: ID boundary discovery with exponential+binary search
// function goes here
fn poke_boundary() -> u64 {
    BOUNDARY_FB
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_poke_boundary() {
        assert_eq!(poke_boundary(), BOUNDARY_FB);
    }
}

#[derive(Serialize, Debug)]
pub struct Repo {
    full_name: String,
    owner_avatar_url: String,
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

struct ParsingManager {
    requests_made: usize,
    repos_fetched: usize,
    files_fetched: usize,
    snippets_chunked: usize,

    r_files_fetched: usize,
    r_snippets_chunked: usize,
    result: Vec<Repo>,
}

impl ParsingManager {
    fn new() -> Self {
        Self {
            requests_made: 0,
            repos_fetched: 0,
            files_fetched: 0,
            snippets_chunked: 0,

            r_files_fetched: 0,
            r_snippets_chunked: 0,
            result: Vec::new(),
        }
    }

    #[inline(always)]
    fn inc_req(&mut self) -> bool {
        if self.requests_made + 1 > REQUESTS_LIMIT {
            println!("-> requests limit exceeded");
            false
        } else {
            self.requests_made += 1;
            true
        }
    }

    #[inline(always)]
    fn inc_repo(&mut self) -> bool {
        if self.repos_fetched + 1 > REPOS_LIMIT {
            println!("-> repo limit exceeded");
            false
        } else {
            self.repos_fetched += 1;
            true
        }
    }

    #[inline(always)]
    fn inc_file(&mut self) -> bool {
        if self.files_fetched + 1 > FILES_LIMIT {
            println!("-> files limit exceeded");
            false
        } else {
            self.files_fetched += 1;
            true
        }
    }

    #[inline(always)]
    fn inc_snippet(&mut self) -> bool {
        if self.snippets_chunked + 1 > SNIPPETS_LIMIT {
            println!("-> snippets limit exceeded");
            false
        } else {
            self.snippets_chunked += 1;
            true
        }
    }

    #[inline(always)]
    fn inc_r_file(&mut self) -> bool {
        if self.r_files_fetched + 1 > PER_REPO_FILES_LIMIT {
            println!("\t-> files per repo limit exceeded");
            false
        } else {
            self.r_files_fetched += 1;
            true
        }
    }

    #[inline(always)]
    fn inc_r_snippet(&mut self) -> bool {
        if self.r_snippets_chunked + 1 > PER_REPO_SNIPPETS_LIMIT {
            println!("\t-> snippets per repo limit exceeded");
            false
        } else {
            self.r_snippets_chunked += 1;
            true
        }
    }

    #[inline(always)]
    fn r_next(&mut self) {
        self.r_files_fetched = 0;
        self.r_snippets_chunked = 0;
    }
}

pub async fn parse_repos() -> Result<Vec<Repo>, Box<dyn Error + Send + Sync>> {
    let mut state = ParsingManager::new();

    let ext_to_lang = lang::build_ext_to_lang();
    let rnd_since: u64 = rand::random_range(0..=poke_boundary());
    let rnd_picker_params = [("since", rnd_since.to_string())];

    let fetcher = {
        let mut builder = octocrab::Octocrab::builder()
            .set_connect_timeout(Some(Duration::from_secs(5)))
            .set_read_timeout(Some(Duration::from_secs(10)))
            .add_retry_config(octocrab::service::middleware::retry::RetryConfig::Simple(3));
        if let Ok(token) = std::env::var("GITHUB_API_TOKEN") {
            builder = builder.personal_token(token);
        }

        builder.build()?
    };

    println!("Using `since` seed <{}>", rnd_since);

    if !state.inc_req() {
        return Ok(state.result);
    }

    let repos: Page<models::Repository> = fetcher
        .get("/repositories", Some(&rnd_picker_params))
        .await?;
    println!("Got metadata for {} repositories", repos.items.len());

    for repo in repos.items {
        if !state.inc_repo() {
            return Ok(state.result);
        }

        let Some(r_full_name) = repo.full_name else {
            println!("Repository full name didn't parse, skipping...");
            continue;
        };

        let Some((r_owner, r_name)) = r_full_name.split_once("/") else {
            println!("Repository address didn't parse, skipping...");
            continue;
        };

        if !state.inc_req() || !state.inc_req() {
            return Ok(state.result);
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

            if item.size <= FILE_SIZE_LIMIT {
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

            if !state.inc_req() || !state.inc_file() {
                return Ok(state.result);
            }
            if !state.inc_r_file() {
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
                if !state.inc_r_snippet() {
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

        if state.r_snippets_chunked >= PER_REPO_SNIPPETS_MIN {
            // the /repositores does not give most repo metadata back,
            // so we have to do +1 request
            if !state.inc_req() {
                return Ok(state.result);
            }
            let repo = fetcher.repos(r_owner, r_name).get().await?;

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
            while state.r_snippets_chunked > 0 && state.inc_snippet() {
                state.r_snippets_chunked -= 1;
                snippets_to_add += 1;
            }

            println!("<- adding {} snippets", snippets_to_add);
            state.result.push(Repo {
                topics: r_topics,
                full_name: r_full_name,
                owner_avatar_url: r_owner_avatar_url.clone(),
                stargazers_count: r_stargazers_count,
                last_parsed_at: Utc::now(),
                snippets: snippets[..snippets_to_add].to_vec(),
            });

            if state.r_snippets_chunked != 0 {
                return Ok(state.result);
            }
        } else if state.r_snippets_chunked != 0 {
            println!("\t-> not enough snippets");
        }

        state.r_next();
    }

    Ok(state.result)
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
