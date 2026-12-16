pub struct VisionConfig {
    pub mmproj_file: &'static str,
    pub max_edge_px: u32,
}

impl Default for VisionConfig {
    fn default() -> Self {
        Self {
            mmproj_file: "jev-27b-mmproj-f16.gguf",
            max_edge_px: 1344,
        }
    }
}
