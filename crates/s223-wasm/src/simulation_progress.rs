//! Coarse progress from the real solver; the final envelope remains the only completed result.
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = globalThis, js_name = __s223NativeProgress)]
    fn emit_progress(payload: &str) -> Result<(), JsValue>;
}
pub(crate) fn observer<'a>(
    projection: &'a pid_model::GraphProjection,
    duration: f64,
) -> impl FnMut(&s223_plant_sim::Sample) + 'a {
    let mut next = 0.;
    move |sample| {
        if sample.time_seconds + 1e-9 < next && sample.time_seconds + 1e-9 < duration {
            return;
        }
        next = sample.time_seconds + duration / 64.;
        let mut sample = sample.clone();
        sample.restore_source_ids(projection);
        #[cfg(target_arch = "wasm32")]
        {
            let _ = emit_progress(&serde_json::to_string(&sample).expect("native progress sample"));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = sample;
        }
    }
}
