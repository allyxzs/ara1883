//! ARA 1883 Event Transport Planner — domain core.
//! Clearance = ceil(crowd / people-per-minute). Utilisation = exact
//! clearance / opening window. Extra lanes: if the crowd arrives in a
//! 30-minute peak, each extra lane adds 60 people/minute.
use crate::json::{escape, parse, Value};

#[derive(Debug, Clone)]
pub struct Row {
    pub label: String,
    pub value: f64,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct Result {
    pub rows: Vec<Row>,
    pub summary: String,
    pub gates: usize,
    pub crowd: f64,
    pub throughput: f64,
    pub bottleneck: String,
    pub clearance_min: f64,
    pub extra_lanes: i64,
}

pub const DEMO_JSON: &str = r#"{"gates": [{"name": "North Gate", "per_min": 420, "crowd": 18000, "open_min": 90, "mode": "metro"}, {"name": "South Gate", "per_min": 300, "crowd": 12600, "open_min": 90, "mode": "bus"}, {"name": "East Gate", "per_min": 180, "crowd": 7200, "open_min": 60, "mode": "walk"}, {"name": "West Gate", "per_min": 240, "crowd": 8400, "open_min": 75, "mode": "tram"}, {"name": "VIP Gate", "per_min": 90, "crowd": 2700, "open_min": 45, "mode": "taxi"}]}"#;

pub fn analyze_text(text: &str) -> std::result::Result<Result, String> {
    analyze(&parse(text)?)
}

pub fn analyze(input: &Value) -> std::result::Result<Result, String> {
    let gates = input
        .get("gates")
        .and_then(|g| g.as_arr())
        .filter(|g| !g.is_empty())
        .ok_or("no gates provided")?;
    let mut rows = Vec::new();
    let mut crowd_total = 0.0;
    let mut throughput = 0.0;
    let mut bottleneck = String::new();
    let mut worst_clearance = 0.0f64;
    let mut extra_lanes: i64 = 0;
    for gate in gates {
        let name = gate
            .get("name")
            .map(|v| v.as_str())
            .unwrap_or("gate")
            .to_string();
        let per_min = gate.get("per_min").map(|v| v.as_num()).unwrap_or(0.0);
        let crowd = gate.get("crowd").map(|v| v.as_num()).unwrap_or(0.0);
        let open_min = gate.get("open_min").map(|v| v.as_num()).unwrap_or(0.0);
        let mode = gate
            .get("mode")
            .map(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if per_min <= 0.0 || open_min <= 0.0 {
            return Err(format!(
                "gate {name}: per_min and open_min must be positive"
            ));
        }
        let exact = crowd / per_min;
        let clearance = exact.ceil();
        let utilisation = exact / open_min * 100.0;
        let required_peak = crowd / 30.0;
        let deficit = (required_peak - per_min).max(0.0);
        let lanes = (deficit / 60.0).ceil() as i64;
        extra_lanes += lanes;
        crowd_total += crowd;
        throughput += per_min;
        if clearance > worst_clearance {
            worst_clearance = clearance;
            bottleneck = name.clone();
        }
        let status = if utilisation > 85.0 {
            "bad"
        } else if utilisation > 60.0 {
            "warn"
        } else {
            "good"
        };
        rows.push(Row {
            label: name,
            value: clearance,
            status: status.to_string(),
            detail: format!(
                "{crowd:.0} people via {mode} at {per_min:.0}/min, clears in {clearance:.0} min, {utilisation:.1}% of the {open_min:.0} min window, {lanes} extra lanes for a 30 min peak"
            ),
        });
    }
    let summary = format!(
        "{} gates · {crowd_total:.0} people · combined {throughput:.0}/min · bottleneck {bottleneck} ({worst_clearance:.0} min) · {extra_lanes} extra lanes for a 30 min peak",
        gates.len()
    );
    Ok(Result {
        rows,
        summary,
        gates: gates.len(),
        crowd: crowd_total,
        throughput,
        bottleneck,
        clearance_min: worst_clearance,
        extra_lanes,
    })
}

pub fn demo_result() -> Result {
    analyze_text(DEMO_JSON).expect("demo input is valid")
}

pub fn demo_text() -> String {
    let res = demo_result();
    let mut out = String::from("ARA 1883 — Event Transport Planner (demo, 2026-12-18)\n");
    for r in &res.rows {
        out.push_str(&format!(
            "- {:<14} {:>4.0} min  {:<5} {}\n",
            r.label, r.value, r.status, r.detail
        ));
    }
    out.push_str(&res.summary);
    out.push('\n');
    out
}

impl Result {
    pub fn to_json(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"label\":\"{}\",\"value\":{},\"status\":\"{}\",\"detail\":\"{}\"}}",
                    escape(&r.label),
                    r.value,
                    r.status,
                    escape(&r.detail)
                )
            })
            .collect();
        format!(
            "{{\"agent\":\"ara1883\",\"rows\":[{}],\"summary\":\"{}\",\"gates\":{},\"crowd\":{},\"throughput\":{},\"bottleneck\":\"{}\",\"clearance_min\":{},\"extra_lanes\":{}}}",
            rows.join(","),
            escape(&self.summary),
            self.gates,
            self.crowd,
            self.throughput,
            escape(&self.bottleneck),
            self.clearance_min,
            self.extra_lanes
        )
    }
}
