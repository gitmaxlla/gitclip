const REQUESTS_LIMIT: usize = 80;
const REPOS_LIMIT: usize = 10;
const FILES_LIMIT: usize = 10;
const SNIPPETS_LIMIT: usize = 10;

const PER_REPO_FILES_LIMIT: usize = 3;
const PER_REPO_SNIPPETS_LIMIT: usize = 1;

const PER_REPO_SNIPPETS_MIN: usize = 1;
const FILE_SIZE_LIMIT: i64 = 1_000_000;

pub struct LimitManager {
    requests_made: usize,
    repos_fetched: usize,
    files_fetched: usize,
    snippets_chunked: usize,

    r_files_fetched: usize,
    r_snippets_chunked: usize,
}

impl LimitManager {
    pub fn new() -> Self {
        Self {
            requests_made: 0,
            repos_fetched: 0,
            files_fetched: 0,

            snippets_chunked: 0,
            r_files_fetched: 0,
            r_snippets_chunked: 0,
        }
    }

    #[inline(always)]
    pub fn file_size(&self) -> i64 {
        FILE_SIZE_LIMIT
    }

    #[inline(always)]
    pub fn queue_threshold_reached(&self) -> bool {
        self.r_snippets_chunked >= PER_REPO_SNIPPETS_MIN
    }

    #[inline(always)]
    pub fn inc_req(&mut self) -> bool {
        if self.requests_made + 1 > REQUESTS_LIMIT {
            println!("-> requests limit exceeded");
            false
        } else {
            self.requests_made += 1;
            true
        }
    }

    #[inline(always)]
    pub fn inc_repo(&mut self) -> bool {
        if self.repos_fetched + 1 > REPOS_LIMIT {
            println!("-> repo limit exceeded");
            false
        } else {
            self.repos_fetched += 1;
            true
        }
    }

    #[inline(always)]
    pub fn inc_file(&mut self) -> bool {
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
    pub fn inc_r_file(&mut self) -> bool {
        if self.r_files_fetched + 1 > PER_REPO_FILES_LIMIT {
            println!("\t-> files per repo limit exceeded");
            false
        } else {
            self.r_files_fetched += 1;
            true
        }
    }

    #[inline(always)]
    pub fn inc_r_snippet(&mut self) -> bool {
        if self.r_snippets_chunked + 1 > PER_REPO_SNIPPETS_LIMIT {
            println!("\t-> snippets per repo limit exceeded");
            false
        } else {
            self.r_snippets_chunked += 1;
            true
        }
    }

    #[inline(always)]
    pub fn dec_r_snippet(&mut self) -> bool {
        if self.r_snippets_chunked > 0 {
            self.r_snippets_chunked -= 1;
            return true;
        }

        false
    }

    #[inline(always)]
    pub fn consume_r_snippet(&mut self) -> bool {
        if self.dec_r_snippet() && self.inc_snippet() {
            return true;
        }

        false
    }

    #[inline(always)]
    pub fn r_next(&mut self) {
        self.r_files_fetched = 0;
        self.r_snippets_chunked = 0;
    }
}
