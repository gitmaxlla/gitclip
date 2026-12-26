pub struct State {
    pub cfg: crate::cfg::Config,
    pub nats: async_nats::Client,
    pub octocrab: octocrab::Octocrab,
}
