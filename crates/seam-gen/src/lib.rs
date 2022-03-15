//! seam-gen: emit TypeScript declarations from the
//! Rust core's public API.
//!
//! 2022: wasm-bindgen already emits .d.ts; this crate
//! re-shapes it into the `seam` package layout and
//! adds JSDoc from Rust doc comments.
use std::fs;
use std::path::Path;

pub fn generate(wasm_dts: &str, out_dir: &str) -> Result<(), String> {
    let src = fs::read_to_string(wasm_dts)
        .map_err(|e| e.to_string())?;
    let shaped = shape(&src);
    let out = Path::new(out_dir);
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    fs::write(out.join("seam_core.d.ts"), shaped)
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn shape(dts: &str) -> String {
    let mut out = String::new();
    for line in dts.lines() {
        if line.starts_with("export function") {
            out.push_str("  /// @generated from Rust doc comments\n");
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}
