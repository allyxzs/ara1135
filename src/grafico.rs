use crate::nucleo::{assess, Routine};

/// Component-score bars (0–100) with a cyan/violet iris, deterministic.
pub fn chart_svg(routine: &Routine) -> String {
    let a = assess(routine).expect("demo routine is valid");
    let rows: [(&str, f64, &str); 5] = [
        ("Overall score", a.score, "#22d3ee"),
        ("Breaks 20-20-20", a.breaks_score, "#a78bfa"),
        ("Longest stretch", a.stretch_score, "#818cf8"),
        ("Outdoor time", a.outdoor_score, "#34d399"),
        ("Sleep", a.sleep_score, "#e879f9"),
    ];
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 470\" role=\"img\" aria-label=\"Vision routine component scores\">\n");
    out.push_str("<rect width=\"880\" height=\"470\" fill=\"#070714\"/>");
    // iris motif, top right
    out.push_str("<circle cx=\"790\" cy=\"62\" r=\"44\" fill=\"none\" stroke=\"#22d3ee\" stroke-width=\"5\"/>");
    out.push_str("<circle cx=\"790\" cy=\"62\" r=\"30\" fill=\"none\" stroke=\"#a78bfa\" stroke-width=\"7\"/>");
    out.push_str("<circle cx=\"790\" cy=\"62\" r=\"13\" fill=\"#0b0b1e\" stroke=\"#22d3ee\" stroke-width=\"3\"/>");
    out.push_str("<circle cx=\"782\" cy=\"53\" r=\"4\" fill=\"#ffffff\"/>\n");
    out.push_str("<text x=\"40\" y=\"48\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#ecfeff\">ARA 1135 — Vision routine scores (0-100)</text>\n");
    out.push_str(&format!(
        "<text x=\"40\" y=\"78\" font-family=\"monospace\" font-size=\"16\" fill=\"#a5b4fc\">20-20-20 adherence {:.1}% · {}/{} breaks · next break in {:.0} min</text>\n",
        a.adherence_pct, a.breaks_taken, a.expected_breaks, a.minutes_to_next_break
    ));
    for (i, (label, value, color)) in rows.iter().enumerate() {
        let y = 116 + i * 66;
        let w = value / 100.0 * 470.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#cffafe\">{}</text>",
            y + 23, label
        ));
        out.push_str(&format!(
            "<rect x=\"250\" y=\"{}\" width=\"470\" height=\"34\" rx=\"17\" fill=\"#ffffff\" fill-opacity=\"0.08\"/>",
            y
        ));
        out.push_str(&format!(
            "<rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"17\" fill=\"{}\"/>",
            y, w, color
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1}</text>\n",
            262.0 + w, y + 23, value
        ));
    }
    out.push_str("</svg>\n");
    out
}
