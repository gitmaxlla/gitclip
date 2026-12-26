use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub repos_limit: usize,
    pub files_limit: usize,
    pub per_repo_files_limit: usize,
    pub snippet_len_lines: usize,
    pub file_size_limit: i64,
    pub repo_pool_boundary: u64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            repos_limit: parse_env("REPOS_LIMIT", 10),
            files_limit: parse_env("FILES_LIMIT", 30),
            per_repo_files_limit: parse_env("PER_REPO_FILES_LIMIT", 3),
            snippet_len_lines: parse_env("SNIPPET_LEN_LINES", 30),
            file_size_limit: parse_env("FILE_SIZE_LIMIT", 1_000_000),
            repo_pool_boundary: parse_env("REPO_POOL_BOUNDARY", 500_000_000),
        }
    }
}

fn parse_env<T: std::str::FromStr>(key: &str, default: T) -> T {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}
