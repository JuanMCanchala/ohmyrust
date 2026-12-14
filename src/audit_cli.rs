use std::path::Path;

use crate::audit::{AuditOptions, AuditReport, RULES, Severity, run_audit};
use crate::cli::{ArgCursor, StrictMode, push_csv, required_value};
use crate::fs_util::{resolve_cwd, sanitize_terminal_text, write_stdout_line};
use crate::json::JsonValue;

impl AuditReport {
    pub fn to_json(&self) -> JsonValue {
        let findings_json: Vec<JsonValue> = self
            .findings
            .iter()
            .map(|f| {
                JsonValue::from_pairs(vec![
                    ("rule", JsonValue::String(f.rule.clone())),
                    (
                        "severity",
                        JsonValue::String(f.severity.as_str().to_owned()),
                    ),
                    ("file", JsonValue::String(f.file.clone())),
                    (
                        "line",
                        JsonValue::Integer(i64::try_from(f.line).unwrap_or(0)),
                    ),
                    ("message", JsonValue::String(f.message.clone())),
                    ("scope", JsonValue::String(f.scope.as_str().to_owned())),
                ])
            })
            .collect();
        let scope_counts = JsonValue::from_pairs(
            self.findings_by_scope
                .iter()
                .map(|(scope, count)| {
                    (
                        scope.as_str(),
                        JsonValue::Integer(i64::try_from(*count).unwrap_or(0)),
                    )
                })
                .collect(),
        );

        JsonValue::from_pairs(vec![
            ("status", JsonValue::String(self.status.clone())),
            ("exit_code", JsonValue::Integer(i64::from(self.exit_code))),
            ("score", JsonValue::Integer(i64::from(self.score))),
            (
                "normalized_score",
                JsonValue::Integer(i64::from(self.normalized_score)),
            ),
            (
                "cwd",
                JsonValue::String(self.cwd.to_string_lossy().into_owned()),
            ),
            (
                "files_scanned",
                JsonValue::Integer(i64::try_from(self.files_scanned).unwrap_or(0)),
            ),
            (
                "lines_scanned",
                JsonValue::Integer(i64::try_from(self.lines_scanned).unwrap_or(0)),
            ),
            (
                "production_lines_scanned",
                JsonValue::Integer(i64::try_from(self.production_lines_scanned).unwrap_or(0)),
            ),
            ("findings_by_scope", scope_counts),
            ("density_per_kloc", JsonValue::Number(self.density_per_kloc)),
            (
                "errors",
                JsonValue::Integer(i64::try_from(self.errors).unwrap_or(0)),
            ),
            (
                "warnings",
                JsonValue::Integer(i64::try_from(self.warnings).unwrap_or(0)),
            ),
            (
                "waived_count",
                JsonValue::Integer(i64::try_from(self.waived_count).unwrap_or(0)),
            ),
            (
                "expired_waiver_count",
                JsonValue::Integer(i64::try_from(self.expired_waiver_count).unwrap_or(0)),
            ),
            ("findings", JsonValue::Array(findings_json)),
        ])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuditFormat {
    Human,
    Json,
    Github,
    Sarif,
}

fn to_sarif(report: &AuditReport) -> JsonValue {
    let rules_json: Vec<JsonValue> = RULES
        .iter()
        .map(|r| {
            JsonValue::from_pairs(vec![
                ("id", JsonValue::String(r.id.to_owned())),
                (
                    "shortDescription",
                    JsonValue::from_pairs(vec![("text", JsonValue::String(r.summary.to_owned()))]),
                ),
            ])
        })
        .collect();

    let results_json: Vec<JsonValue> = report
        .findings
        .iter()
        .map(|f| {
            let level = match f.severity {
                Severity::Error => "error",
                Severity::Warn => "warning",
            };
            JsonValue::from_pairs(vec![
                ("ruleId", JsonValue::String(f.rule.clone())),
                ("level", JsonValue::String(level.to_owned())),
                (
                    "message",
                    JsonValue::from_pairs(vec![("text", JsonValue::String(f.message.clone()))]),
                ),
                (
                    "properties",
                    JsonValue::from_pairs(vec![(
                        "scope",
                        JsonValue::String(f.scope.as_str().to_owned()),
                    )]),
                ),
                (
                    "locations",
                    JsonValue::Array(vec![JsonValue::from_pairs(vec![(
                        "physicalLocation",
                        JsonValue::from_pairs(vec![
                            (
                                "artifactLocation",
                                JsonValue::from_pairs(vec![(
                                    "uri",
                                    JsonValue::String(f.file.clone()),
                                )]),
                            ),
                            (
                                "region",
                                JsonValue::from_pairs(vec![(
                                    "startLine",
                                    JsonValue::Integer(i64::try_from(f.line).unwrap_or(1)),
                                )]),
                            ),
                        ]),
                    )])]),
                ),
            ])
        })
        .collect();

    JsonValue::from_pairs(vec![
        (
            "$schema",
            JsonValue::String(
                "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/main/sarif-2.1/schema/sarif-schema-2.1.0.json"
                    .to_owned(),
            ),
        ),
        ("version", JsonValue::String("2.1.0".to_owned())),
        (
            "runs",
            JsonValue::Array(vec![JsonValue::from_pairs(vec![
                (
                    "tool",
                    JsonValue::from_pairs(vec![(
                        "driver",
                        JsonValue::from_pairs(vec![
                            ("name", JsonValue::String("ohmyrust".to_owned())),
                            ("version", JsonValue::String(crate::VERSION.to_owned())),
                            ("rules", JsonValue::Array(rules_json)),
                        ]),
                    )]),
                ),
                ("results", JsonValue::Array(results_json)),
            ])]),
        ),
    ])
}

pub fn run_cli(args: &[String]) -> i32 {
    let mut cwd = resolve_cwd(None);
    let mut format = AuditFormat::Human;
    let mut strict = StrictMode::Normal;
    let mut list_rules = false;
    let mut min_score: Option<u32> = None;
    let mut min_normalized_score: Option<u32> = None;
    let mut exclude = Vec::new();
    let mut rules_filter = Vec::new();
    let mut changed_only = false;

    let mut cur = ArgCursor::new(args);
    let mut cli_err: Option<String> = None;
    while let Some(arg) = cur.next_arg() {
        if arg == "-h" || arg == "--help" {
            println!(
                "Usage: ohmyrust audit [--cwd <dir>] [--strict] [--changed] [--list-rules] [--format human|json|github|sarif] [--min-score <0-100>] [--min-normalized-score <0-100>] [--exclude <csv>] [--rule <csv>]"
            );
            return 0;
        } else if arg == "--json" {
            format = AuditFormat::Json;
        } else if arg == "--strict" {
            strict = StrictMode::Strict;
        } else if arg == "--changed" {
            changed_only = true;
        } else if arg == "--list-rules" {
            list_rules = true;
        } else {
            match required_value(&mut cur, arg, "--format") {
                Ok(Some(val)) => {
                    format = match val {
                        "human" => AuditFormat::Human,
                        "json" => AuditFormat::Json,
                        "github" => AuditFormat::Github,
                        "sarif" => AuditFormat::Sarif,
                        _ => {
                            cli_err = Some(format!(
                                "Invalid --format '{val}'. Valid: human, json, github, sarif"
                            ));
                            break;
                        }
                    };
                    continue;
                }
                Ok(None) => {}
                Err(err) => {
                    cli_err = Some(err);
                    break;
                }
            }
            match required_value(&mut cur, arg, "--min-score") {
                Ok(Some(val)) => {
                    let Ok(s) = val.parse::<u32>() else {
                        cli_err = Some(format!("Invalid --min-score '{val}'"));
                        break;
                    };
                    min_score = Some(s.min(100));
                    continue;
                }
                Ok(None) => {}
                Err(err) => {
                    cli_err = Some(err);
                    break;
                }
            }
            match required_value(&mut cur, arg, "--min-normalized-score") {
                Ok(Some(val)) => {
                    let Ok(s) = val.parse::<u32>() else {
                        cli_err = Some(format!("Invalid --min-normalized-score '{val}'"));
                        break;
                    };
                    if s > 100 {
                        cli_err = Some(format!(
                            "Invalid --min-normalized-score '{val}': must be between 0 and 100"
                        ));
                        break;
                    }
                    min_normalized_score = Some(s);
                    continue;
                }
                Ok(None) => {}
                Err(err) => {
                    cli_err = Some(err);
                    break;
                }
            }
            match required_value(&mut cur, arg, "--cwd") {
                Ok(Some(val)) => {
                    cwd = resolve_cwd(Some(Path::new(val)));
                    continue;
                }
                Ok(None) => {}
                Err(err) => {
                    cli_err = Some(err);
                    break;
                }
            }
            match required_value(&mut cur, arg, "--exclude") {
                Ok(Some(val)) => {
                    push_csv(&mut exclude, val);
                    continue;
                }
                Ok(None) => {}
                Err(err) => {
                    cli_err = Some(err);
                    break;
                }
            }
            match required_value(&mut cur, arg, "--rule") {
                Ok(Some(val)) => {
                    push_csv(&mut rules_filter, val);
                    continue;
                }
                Ok(None) => {}
                Err(err) => {
                    cli_err = Some(err);
                    break;
                }
            }
            cli_err = Some(format!("Unknown argument '{arg}'"));
            break;
        }
    }

    if let Some(err) = cli_err {
        if format == AuditFormat::Json {
            let val = JsonValue::from_pairs(vec![
                ("status", JsonValue::String("error".to_owned())),
                ("exit_code", JsonValue::Integer(2)),
                ("error", JsonValue::String(err)),
            ]);
            write_stdout_line(&val.to_pretty_string());
        } else {
            eprintln!("Error: {err}");
        }
        return 2;
    }

    if list_rules {
        match format {
            AuditFormat::Json => {
                let list: Vec<JsonValue> = RULES
                    .iter()
                    .map(|r| {
                        JsonValue::from_pairs(vec![
                            ("id", JsonValue::String(r.id.to_owned())),
                            (
                                "severity",
                                JsonValue::String(r.severity.as_str().to_owned()),
                            ),
                            ("summary", JsonValue::String(r.summary.to_owned())),
                        ])
                    })
                    .collect();
                write_stdout_line(&JsonValue::Array(list).to_pretty_string());
            }
            AuditFormat::Human | AuditFormat::Github | AuditFormat::Sarif => {
                for r in RULES {
                    if !write_stdout_line(&format!(
                        "{:<24} {:<6} {}",
                        r.id,
                        r.severity.as_str(),
                        r.summary
                    )) {
                        break;
                    }
                }
            }
        }
        return 0;
    }

    let mut report = run_audit(&AuditOptions {
        cwd,
        strict,
        exclude,
        rules_filter,
        changed_only,
    });

    if let Some(min) = min_score
        && report.score < min
    {
        report.status = "fail".to_owned();
        report.exit_code = 2;
    }
    if let Some(min_norm) = min_normalized_score
        && report.normalized_score < min_norm
    {
        report.status = "fail".to_owned();
        report.exit_code = 2;
    }

    match format {
        AuditFormat::Json => {
            write_stdout_line(&report.to_json().to_pretty_string());
        }
        AuditFormat::Sarif => {
            write_stdout_line(&to_sarif(&report).to_pretty_string());
        }
        AuditFormat::Github => {
            let esc_prop = |s: &str| {
                s.replace('%', "%25")
                    .replace('\r', "%0D")
                    .replace('\n', "%0A")
                    .replace(':', "%3A")
                    .replace(',', "%2C")
            };
            let esc_msg = |s: &str| {
                s.replace('%', "%25")
                    .replace('\r', "%0D")
                    .replace('\n', "%0A")
            };
            for f in &report.findings {
                let level = match f.severity {
                    Severity::Error => "error",
                    Severity::Warn => "warning",
                };
                if !write_stdout_line(&format!(
                    "::{level} file={},line={}::[{}][scope={}] {}",
                    esc_prop(&f.file),
                    f.line,
                    esc_msg(&f.rule),
                    f.scope.as_str(),
                    esc_msg(&f.message)
                )) {
                    break;
                }
            }
        }
        AuditFormat::Human => {
            let scope_summary = report
                .findings_by_scope
                .iter()
                .map(|(scope, count)| format!("{scope}:{count}"))
                .collect::<Vec<_>>()
                .join(", ");
            if !write_stdout_line(&format!(
                "ohmyrust audit — {} (score: {}/100, normalized: {}/100, {} files, {} lines, {} production lines, {} errors, {} warnings, {} expired waivers, density {:.1}/KLOC; scopes: {})",
                report.status.to_uppercase(),
                report.score,
                report.normalized_score,
                report.files_scanned,
                report.lines_scanned,
                report.production_lines_scanned,
                report.errors,
                report.warnings,
                report.expired_waiver_count,
                report.density_per_kloc,
                scope_summary
            )) {
                return report.exit_code;
            }
            for f in &report.findings {
                if !write_stdout_line(&format!(
                    "  [{}] {}:{} ({}) {}",
                    f.severity.as_str().to_uppercase(),
                    sanitize_terminal_text(&f.file),
                    f.line,
                    f.rule,
                    sanitize_terminal_text(&f.message)
                )) {
                    break;
                }
            }
        }
    }

    report.exit_code
}
