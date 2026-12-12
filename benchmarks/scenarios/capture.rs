//! Separate test-support builds use the real Metal renderer's readback path.
use super::*;
use std::io::Write;

pub(super) fn snapshot(cx: &mut AsyncWindowContext) -> Result<(), String> {
    let image = cx.update(|w, _| w.render_to_image()).unwrap().map_err(|e| e.to_string())?;
    let path = std::env::temp_dir().join(format!("opensolo-plane-{}.png", std::process::id()));
    image.save(&path).map_err(|e| e.to_string())?;
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    std::fs::remove_file(path).map_err(|e| e.to_string())?;
    std::io::stdout().write_all(&bytes).map_err(|e| e.to_string())
}

pub(super) async fn gpu(cx: &mut AsyncWindowContext) -> Result<(), String> {
    let window = cx.update(|w, _| platform::native_window(w)).unwrap();
    window.setContentSize(objc2_foundation::NSSize::new(960., 640.));
    draw(cx);
    for round in 0..6 {
        let mut times = Vec::new();
        let mut size = (0, 0);
        for _ in 0..16 {
            draw(cx);
            let start = Instant::now();
            let image = cx.update(|w, _| w.render_to_image()).unwrap().map_err(|e| e.to_string())?;
            times.push(start.elapsed().as_secs_f64() * 1000.);
            size = image.dimensions();
            pause(cx, 40).await;
        }
        record("metal_readback", json!({"round":round,"pixels":size,"ms":times}));
    }
    Ok(())
}
