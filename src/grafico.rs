//! Deterministic SVG chart: dishes per region in the atlas.
use crate::nucleo::region_counts;

pub fn grafico_svg() -> String {
    let counts = region_counts();
    let top = counts.iter().map(|c| c.1).max().unwrap_or(1) as f64;
    let mut rows = String::new();
    for (i, (region, count)) in counts.iter().enumerate() {
        let y = 84 + i * 52;
        let bw = (430.0 * *count as f64 / top * 10.0).round() / 10.0;
        rows.push_str(&format!(
            "<text x=\"36\" y=\"{}\" fill=\"#c6d2e4\" font-size=\"16\">{}</text>\
             <rect x=\"150\" y=\"{}\" width=\"{}\" height=\"30\" rx=\"8\" fill=\"#38bdf8\"/>\
             <text x=\"{}\" y=\"{}\" fill=\"#e8edf5\" font-size=\"16\" font-weight=\"700\">{}</text>\n",
            y + 22, region, y, bw, 158.0 + bw, y + 22, count));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 340\" role=\"img\" aria-label=\"dishes per region\">\n\
         <rect width=\"720\" height=\"340\" rx=\"18\" fill=\"#0b0f17\"/>\n\
         <text x=\"36\" y=\"44\" fill=\"#e8edf5\" font-size=\"22\" font-weight=\"800\">ara1951 · dishes per region</text>\n{}</svg>\n",
        rows)
}
