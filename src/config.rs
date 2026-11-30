pub struct Config {
    pub address: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            address: std::env::var("ADDRESS").unwrap_or("0.0.0.0:8080".into()),
        }
    }
}
