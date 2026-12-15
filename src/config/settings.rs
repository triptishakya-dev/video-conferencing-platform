use std::env;

#[derive(Debug)]
pub struct Settings {
    pub host: String,
    pub port: u16,
}

impl Settings {
    pub fn load() -> Self {

        dotenvy::dotenv().ok();

        let host = env::var("HOST")
            .unwrap_or_else(|_| String::from("127.0.0.1"));

        let port = env::var("PORT")
            .unwrap_or_else(|_| String::from("3000"))
            .parse::<u16>()
            .expect("PORT must be a valid port number");

        Self {
            host,
            port,
        }
    }

    pub fn address(&self) -> String {

        format!("{}:{}", self.host, self.port)

    }
}      