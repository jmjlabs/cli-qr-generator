use qrcode::{Color, EcLevel, QrCode};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCorrection {
    Low,
    Medium,
    Quartile,
    High,
}

impl From<ErrorCorrection> for EcLevel {
    fn from(ec: ErrorCorrection) -> Self {
        match ec {
            ErrorCorrection::Low => EcLevel::L,
            ErrorCorrection::Medium => EcLevel::M,
            ErrorCorrection::Quartile => EcLevel::Q,
            ErrorCorrection::High => EcLevel::H,
        }
    }
}

pub fn encode_qr(data: &str, ec: ErrorCorrection) -> Result<QrCode, String> {
    QrCode::with_error_correction_level(data.as_bytes(), ec.into())
        .map_err(|e| format!("failed to encode QR data: {e}"))
}

/// Renders a compact terminal QR code using Unicode half-block characters (`▀`, `▄`, `█`, ` `).
pub fn render_terminal(code: &QrCode) -> String {
    let width = code.width();
    let quiet = 2usize;
    let total = width + quiet * 2;

    let is_dark = |x: usize, y: usize| -> bool {
        if x < quiet || y < quiet || x >= width + quiet || y >= width + quiet {
            return false;
        }
        code[(x - quiet, y - quiet)] == Color::Dark
    };

    let mut out = String::new();
    let mut y = 0;
    while y < total {
        for x in 0..total {
            let top = is_dark(x, y);
            let bottom = if y + 1 < total {
                is_dark(x, y + 1)
            } else {
                false
            };
            let ch = match (top, bottom) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            };
            out.push(ch);
        }
        out.push('\n');
        y += 2;
    }
    out
}

/// Renders a crisp, standalone vector SVG with quiet zone and zero external dependencies.
pub fn render_svg(code: &QrCode, module_px: usize) -> String {
    let width = code.width();
    let quiet = 4usize;
    let px = module_px.max(1);
    let dim = (width + quiet * 2) * px;

    let mut svg = String::new();
    svg.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {dim} {dim}" width="{dim}" height="{dim}" shape-rendering="crispEdges">"#
    ));
    svg.push_str(&format!(
        r##"<rect width="{dim}" height="{dim}" fill="#ffffff"/>"##
    ));

    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == Color::Dark {
                let rx = (x + quiet) * px;
                let ry = (y + quiet) * px;
                svg.push_str(&format!(
                    r##"<rect x="{rx}" y="{ry}" width="{px}" height="{px}" fill="#000000"/>"##
                ));
            }
        }
    }

    svg.push_str("</svg>\n");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_terminal_and_svg_qr_matrices() {
        let qr = encode_qr("https://jinto-josan.github.io", ErrorCorrection::Medium).unwrap();
        let term = render_terminal(&qr);
        assert!(term.contains('█') || term.contains('▀') || term.contains('▄'));

        let svg = render_svg(&qr, 8);
        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>\n"));
    }
}
