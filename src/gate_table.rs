use super::GateReport;

impl GateReport {
    pub fn total_duration_ms(&self) -> u64 {
        self.gates
            .iter()
            .filter_map(|g| g.duration_ms)
            .fold(0_u64, u64::saturating_add)
    }

    pub fn format_duration_table(&self) -> String {
        let rows: Vec<(&str, String, String)> = self
            .gates
            .iter()
            .map(|g| {
                let status = g.status.as_str().to_uppercase();
                let dur = g
                    .duration_ms
                    .map_or_else(|| "-".to_owned(), |ms| format!("{ms}ms"));
                (g.name.as_str(), status, dur)
            })
            .collect();
        let total_str = format!("{}ms", self.total_duration_ms());

        let step_w = rows
            .iter()
            .map(|(n, _, _)| n.len())
            .max()
            .unwrap_or(0)
            .max("Step".len())
            .max("Total".len());
        let status_w = rows
            .iter()
            .map(|(_, s, _)| s.len())
            .max()
            .unwrap_or(0)
            .max("Status".len());
        let dur_w = rows
            .iter()
            .map(|(_, _, d)| d.len())
            .max()
            .unwrap_or(0)
            .max("Duration".len())
            .max(total_str.len());

        let sep = format!(
            "  {}  {}  {}",
            "-".repeat(step_w),
            "-".repeat(status_w),
            "-".repeat(dur_w),
        );

        let mut lines = Vec::with_capacity(rows.len() + 4);
        lines.push(format!(
            "  {:<step_w$}  {:<status_w$}  {:>dur_w$}",
            "Step", "Status", "Duration"
        ));
        lines.push(sep.clone());
        for (name, status, dur) in &rows {
            lines.push(format!(
                "  {name:<step_w$}  {status:<status_w$}  {dur:>dur_w$}"
            ));
        }
        lines.push(sep);
        lines.push(format!(
            "  {:<step_w$}  {:<status_w$}  {:>dur_w$}",
            "Total", "", total_str
        ));
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::{GateReport, GateStatus, GateStep};
    use crate::json::JsonValue;

    fn sample_report() -> GateReport {
        GateReport {
            status: GateStatus::Pass,
            exit_code: 0,
            score: Some(95),
            cwd: PathBuf::from("/tmp/example"),
            error: None,
            gates: vec![
                GateStep {
                    name: "static_audit".to_owned(),
                    command: None,
                    status: GateStatus::Pass,
                    exit_code: Some(0),
                    timed_out: Some(false),
                    duration_ms: Some(12),
                    reason: None,
                    errors: Some(0),
                    warnings: Some(0),
                    output: None,
                },
                GateStep {
                    name: "fmt".to_owned(),
                    command: Some("cargo fmt --check".to_owned()),
                    status: GateStatus::Pass,
                    exit_code: Some(0),
                    timed_out: Some(false),
                    duration_ms: Some(45),
                    reason: None,
                    errors: None,
                    warnings: None,
                    output: None,
                },
                GateStep {
                    name: "clippy".to_owned(),
                    command: None,
                    status: GateStatus::Degraded,
                    exit_code: None,
                    timed_out: None,
                    duration_ms: None,
                    reason: Some("skipped by --skip".to_owned()),
                    errors: None,
                    warnings: None,
                    output: None,
                },
            ],
            receipt: None,
        }
    }

    #[test]
    fn gate_report_computes_total_duration_ms_and_emits_in_json() {
        let report = sample_report();
        assert_eq!(report.total_duration_ms(), 57);

        let json = report.to_json();
        let obj = json.as_object().expect("gate JSON should be an object");
        assert_eq!(obj.get("total_duration_ms"), Some(&JsonValue::Integer(57)));
        assert_eq!(
            obj.get("status"),
            Some(&JsonValue::String("pass".to_owned()))
        );
        assert!(obj.contains_key("gates"));
    }

    #[test]
    fn gate_report_formats_plain_aligned_duration_table() {
        let report = sample_report();
        let table = report.format_duration_table();
        assert!(!table.contains('\x1b'));
        assert!(table.contains("Step"));
        assert!(table.contains("Status"));
        assert!(table.contains("Duration"));
        assert!(table.contains("static_audit"));
        assert!(table.contains("12ms"));
        assert!(table.contains("45ms"));
        assert!(table.contains("clippy"));
        assert!(table.contains("DEGRADED"));
        assert!(table.contains("Total"));
        assert!(table.contains("57ms"));
    }
}
