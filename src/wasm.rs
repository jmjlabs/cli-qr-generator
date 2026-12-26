use wasm_bindgen::prelude::*;

use crate::{ErrorCorrection, encode_qr, render_svg, render_terminal};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Encodes `data` into both Unicode half-block terminal QR output and standalone SVG.
#[wasm_bindgen]
pub fn generate_qr(data: &str, ec_level: &str) -> String {
    let ec = match ec_level {
        "L" => ErrorCorrection::Low,
        "Q" => ErrorCorrection::Quartile,
        "H" => ErrorCorrection::High,
        _ => ErrorCorrection::Medium,
    };
    let code = match encode_qr(data, ec) {
        Ok(c) => c,
        Err(e) => {
            return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&e));
        }
    };
    let terminal = render_terminal(&code);
    let svg = render_svg(&code, 6);
    format!(
        "{{\"ok\":true,\"modules\":{},\"terminal\":\"{}\",\"svg\":\"{}\"}}",
        code.width(),
        escape_json(&terminal),
        escape_json(&svg)
    )
}
