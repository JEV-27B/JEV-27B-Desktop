pub struct QuantPlan {
    pub dtype: &'static str,
    pub gpu_layers: u16,
}

pub fn plan_jev27b_offload(vram_mb: u32) -> QuantPlan {
    if vram_mb >= 29_500 {
        QuantPlan { dtype: "Q8_0", gpu_layers: 64 }
    } else if vram_mb >= 16_500 {
        QuantPlan { dtype: "Q4_K_M", gpu_layers: 64 }
    } else {
        QuantPlan { dtype: "Q4_K_M", gpu_layers: 32 }
    }
}
