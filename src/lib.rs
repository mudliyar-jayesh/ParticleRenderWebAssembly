use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct StepResult {
    pub sim: f64,
    pub dx: f64,
    pub dy: f64,
}

#[wasm_bindgen]
pub fn calculate_step(px: f64, py: f64, mx: f64, my: f64) -> Vec<f64> {
    // distnace between particle and mouse
    let dx = mx - px;
    let dy = my - py;
    let distance = (dx * dx + dy * dy).sqrt();

    // inverse distance (similarity is high when close )
    let similarity = (100.0 / distance).min(1.0).max(0.0);

    vec![similarity, dx / distance, dy / distance]
}

#[wasm_bindgen]
pub fn calculate_similarity(vec_a: &[f64], vec_b: &[f64]) -> f64 {
    if vec_a.len() != vec_b.len() {
        return 0.0;
    }

    let mut dot = 0.0;
    let mut mag_a = 0.0;
    let mut mag_b = 0.0;

    for i in 0..vec_a.len() {
        dot += vec_a[i] * vec_b[i];
        mag_a += vec_a[i] * vec_a[i];
        mag_b += vec_b[i] * vec_b[i];
    }

    let result = dot / (mag_a.sqrt() * mag_b.sqrt());
    if result.is_nan() { 0.0 } else { result }
}
