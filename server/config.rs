pub struct Config {
    pub database_uri: String
}

impl Config {
    pub fn new() -> Self {
        Self {
            database_uri: "".to_string()
        }
    }
}