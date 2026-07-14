///
/// Prove the Immutability (click to expand)
/// A C# colleague claims their record is immutable. Translate this C# code to Rust and explain why Rust’s version is truly immutable:
///
/// public record Config(string Host, int Port, List<string> AllowedOrigins);
///
/// var config = new Config("localhost", 8080, new List<string> { "example.com" });
/// // "Immutable" record... but:
/// config.AllowedOrigins.Add("evil.com"); // Compiles! List is mutable.
/// Create an equivalent Rust struct that is truly immutable
/// Show that attempting to mutate allowed_origins is a compile error
/// Write a function that creates a modified copy (new host) without mutation
///

#[derive(Debug, Clone)]
struct Config {
    host: String,
    port: u32,
    origins: Vec<String>,
}

impl Config {
    fn with_host(&self, host: impl Into<String>) -> Self {
        Config {
            host: host.into(),
            ..self.clone()
        }
    }
}

pub fn exercise() {
    let config = Config {
        host: "localhost".to_string(),
        port: 8080,
        origins: vec!["example.com".to_string()],
    };

    println!("config: {:?}", config);

    // config.origins.push("another_host.com".to_string());  // compile time error

    let altered_config: Config = copy_host("another_host.com".to_string(), &config);
    println!("altered_config: {:?}", altered_config);

    let production = config.with_host("prod.example.com");
    println!("Prod: {:?}", production); // new copy with different host
}

fn copy_host(alteredhost: String, config: &Config) -> Config {
    let config_host: Config = Config {
        host: alteredhost.to_string(),
        ..config.clone()
    };

    return config_host;
}
