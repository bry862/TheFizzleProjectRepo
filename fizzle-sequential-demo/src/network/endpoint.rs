
use serde::Deserialize;
use std::error::Error;
use std::fs;

// Represents the complete network configuration.
#[derive(Debug, Deserialize)]
pub struct NetworkConfig {
    pub io: IoConfig,
}

// Contains all configured network endpoints.
#[derive(Debug, Deserialize)]
pub struct IoConfig {
    pub tcp_endpoint: EndpointConfig,
    pub udp_endpoint: EndpointConfig,
}

// Represents an individual network endpoint.
#[derive(Debug, Deserialize)]
pub struct EndpointConfig {
    // Network protocol: TCP or UDP.
    pub endpoint_type: String,

    // IP address used by the endpoint.
    pub address: String,

    // Port used for communication.
    pub port: u16,

    // Defines whether the endpoint receives fuzzing input or uses a plugin.
    pub method: String,

    // Optional plugin startup configuration.
    pub when: Option<String>,
    pub module: Option<String>,
    pub plugin: Option<String>,
}

// Loads the network configuration from a TOML file.
impl NetworkConfig {
    pub fn load(path: &str) -> Result<Self, Box<dyn Error>> {
        // Read the contents of the configuration file.
        let contents = fs::read_to_string(path)?;

        // Convert the TOML contents into Rust structures.
        let config: NetworkConfig = toml::from_str(&contents)?;

        println!("Network configuration loaded successfully.");

        Ok(config)
    }
}
