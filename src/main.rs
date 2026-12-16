mod ollama_client;
mod quant_planner;
mod vision_bridge;

fn main() {
    let plan = quant_planner::plan_jev27b_offload(24_576);
    println!(
        "model=jev-27b dtype={} gpu_layers={} endpoint={}",
        plan.dtype,
        plan.gpu_layers,
        ollama_client::DEFAULT_ENDPOINT
    );
    let _vision = vision_bridge::VisionConfig::default();
}
