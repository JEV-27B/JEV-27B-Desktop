# JEV-27B-Desktop

Local workstation companion for **JEV 27B** GGUF checkpoints—combining calibrated score routing, automatic Q4/Q8 VRAM layer fitting, and multimodal `mmproj` vision bridging over local **Ollama** sockets.

<p align="center">
<img width="400" height="400" alt="images1" src="https://github.com/user-attachments/assets/6d8d2789-a52f-41f9-9177-c5d67948022c" />
<img width="1609" height="977" alt="images2" src="https://github.com/user-attachments/assets/47bd1a93-1968-4576-880e-8ccfcf3bacec" />
<img width="638" height="480" alt="images3" src="https://github.com/user-attachments/assets/3ae25f6d-62ae-4e91-9139-ad991ae04a2a" />

## Calibrated GGUF Quant Fitting
- **Adaptive quant selection**: inspects available GPU VRAM in Rust (`src/quant_planner.rs`) to pick `Q4_K_M` or `Q8_0` profiles and GPU layer offload ratios cleanly.
- **Vision-language sidecar**: attaches multimodal projector weights (`mmproj`) for structured UI captioning and screenshot inspection.

<p align="center">
<img width="1028" height="579" alt="images4" src="https://github.com/user-attachments/assets/2a3ef2cd-6b74-4399-9dd7-33a1078df813" />

<img width="734" height="418" alt="images5" src="https://github.com/user-attachments/assets/af42eb55-1ab0-41df-877a-eafc1093b648" />
<img width="738" height="414" alt="images6" src="https://github.com/user-attachments/assets/8fb97563-22a3-4de4-b318-9a87de233557" />

## Local Ollama Socket Bridge
1. Verify local Ollama availability at `127.0.0.1:11434` and resolve model digests before starting interactive scoring passes.
2. Check crate manifests in [`files/Cargo.toml`](files/Cargo.toml) (`cargo check`).

<img width="596" height="335" alt="images7" src="https://github.com/user-attachments/assets/cd014abd-e881-419f-b8ab-ff669e33b6fc" />
