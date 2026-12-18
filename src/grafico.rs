//! Deterministic SVG bar chart from the demo rows.
use crate::nucleo::demo_result;

pub fn grafico_svg() -> String {
    let res = demo_result();
    let max = res
        .rows
        .iter()
        .map(|r| r.value.abs())
        .fold(1.0f64, f64::max);
    let height = 90 + res.rows.len() * 44;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 {height}\" font-family=\"sans-serif\">\n<rect width=\"900\" height=\"{height}\" fill=\"#0b1220\"/>\n<text x=\"36\" y=\"42\" font-size=\"24\" font-weight=\"bold\" fill=\"#f8fafc\">ARA 1883 — Event Transport Planner</text>\n"
    );
    for (i, r) in res.rows.iter().enumerate() {
        let y = 70 + i * 44;
        let width = (r.value.abs() / max * 480.0).round() as i64;
        out.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-size=\"16\" fill=\"#e2e8f0\">{}</text>\n<rect x=\"300\" y=\"{y}\" width=\"{width}\" height=\"24\" rx=\"8\" fill=\"#e879f9\"/>\n<text x=\"{}\" y=\"{}\" font-size=\"16\" fill=\"#e879f9\">{:.0}</text>\n",
            y + 18,
            r.label,
            312 + width,
            y + 18,
            r.value
        ));
    }
    out.push_str("</svg>\n");
    out
}
