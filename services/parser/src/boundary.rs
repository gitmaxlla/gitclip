use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::{fs, io};

use crate::cfg::Config;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundaryTracker {
    pub current: u64,
    pub step: u64,

    #[serde(skip)]
    path: PathBuf,
}

impl BoundaryTracker {
    pub fn open(cfg: Config, path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut loaded) = serde_json::from_str::<Self>(&raw) {
                loaded.path = path;
                return Ok(loaded);
            }
        }

        let baseline = Self {
            current: cfg.repo_pool_boundary,
            step: cfg.repo_pool_boundary / 100,
            path,
        };

        baseline.save()?;
        Ok(baseline)
    }

    fn save(&self) -> io::Result<()> {
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(tmp, &self.path)
    }

    pub async fn poke<F, Fut>(&mut self, probe: F) -> io::Result<bool>
    where
        F: FnOnce(u64) -> Fut,
        Fut: Future<Output = bool>,
    {
        let candidate = self.current + self.step;
        let hit = probe(candidate).await;

        if hit {
            self.current = candidate;
            self.step = self.step * 2;
        } else {
            self.step = self.step / 2;
        }

        self.save()?;
        Ok(hit)
    }
}
