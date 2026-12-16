pub const DEFAULT_ENDPOINT: &str = "http://127.0.0.1:11434";

pub fn pull_manifest_tag(quant: &str) -> String {
    format!("jev-27b:{quant}")
}
