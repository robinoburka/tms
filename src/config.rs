use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Config {
    pub dst_host: String,
    pub dst_port: u16,
}
