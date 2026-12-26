pub struct LimitManager {
    repos_fetched: usize,
    files_fetched: usize,
    r_files_fetched: usize,
}

impl LimitManager {
    pub fn new() -> Self {
        Self {
            repos_fetched: 0,
            files_fetched: 0,
            r_files_fetched: 0,
        }
    }

    #[inline(always)]
    pub fn file_size_fits(&self, file_size: i64) -> bool {
        file_size <= FILE_SIZE_LIMIT
    }

    #[inline(always)]
    pub fn consume_repo(&mut self) -> bool {
        if self.repos_fetched + 1 > REPOS_LIMIT {
            println!("-> repo limit exceeded");
            false
        } else {
            self.repos_fetched += 1;
            true
        }
    }

    #[inline(always)]
    fn consume_file_total(&mut self) -> bool {
        if self.files_fetched + 1 > FILES_LIMIT {
            false
        } else {
            self.files_fetched += 1;
            true
        }
    }

    #[inline(always)]
    pub fn consume_file(&mut self) -> bool {
        let total_limit_available: bool = self.consume_file_total();

        let mut repo_limit_available: bool = false;
        if self.r_files_fetched < PER_REPO_FILES_LIMIT {
            self.r_files_fetched += 1;
            repo_limit_available = true;
        }

        if repo_limit_available {
            println!("\t-> files per repo limit exceeded");
        }

        if total_limit_available {
            println!("-> files limit exceeded");
        }

        repo_limit_available && total_limit_available
    }

    #[inline(always)]
    pub fn next_repo(&mut self) {
        self.r_files_fetched = 0;
    }
}
