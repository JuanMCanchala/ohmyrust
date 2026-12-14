use std::fs;
use std::path::Path;

use super::FixStep;
use crate::cli::ApplyMode;
use crate::fs_util::atomic_write;

pub(crate) fn fix_overflow_checks_in_toml(toml: &str) -> (String, usize) {
    let mut in_profile = false;
    let mut fixed = 0_usize;
    let mut out_lines = Vec::new();

    for line in toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && !trimmed.starts_with("[[") {
            let header = trimmed.split('#').next().unwrap_or("").trim();
            in_profile = header.starts_with("[profile.") && header.ends_with(']');
            out_lines.push(line.to_owned());
            continue;
        }
        if in_profile {
            let (code, comment) = match line.find('#') {
                Some(idx) => (&line[..idx], &line[idx..]),
                None => (line, ""),
            };
            if let Some(eq_pos) = code.find('=') {
                let key = code[..eq_pos].trim();
                let val = code[eq_pos + 1..].trim();
                if key == "overflow-checks" && val == "false" {
                    let updated_code = code.replacen("false", "true", 1);
                    out_lines.push(format!("{updated_code}{comment}"));
                    fixed += 1;
                    continue;
                }
            }
        }
        out_lines.push(line.to_owned());
    }

    let mut result = out_lines.join("\n");
    if toml.ends_with('\n') {
        result.push('\n');
    }
    (result, fixed)
}

pub(super) fn apply_fix_overflow_checks(cwd: &Path, apply: ApplyMode) -> FixStep {
    let cargo_path = cwd.join("Cargo.toml");
    let Ok(existing) = fs::read_to_string(&cargo_path) else {
        return FixStep {
            name: "fix_overflow_checks".to_owned(),
            status: "fail".to_owned(),
            detail: "Failed to read Cargo.toml.".to_owned(),
        };
    };
    let (updated, count) = fix_overflow_checks_in_toml(&existing);
    if count == 0 {
        return FixStep {
            name: "fix_overflow_checks".to_owned(),
            status: "pass".to_owned(),
            detail: "No profile sections disable overflow-checks in Cargo.toml.".to_owned(),
        };
    }
    if apply == ApplyMode::DryRun {
        return FixStep {
            name: "fix_overflow_checks".to_owned(),
            status: "would_fix".to_owned(),
            detail: format!(
                "Would re-enable overflow-checks = true in {count} profile section(s) of Cargo.toml."
            ),
        };
    }
    match atomic_write(&cargo_path, updated.as_bytes()) {
        Ok(()) => FixStep {
            name: "fix_overflow_checks".to_owned(),
            status: "fixed".to_owned(),
            detail: format!(
                "Re-enabled overflow-checks = true in {count} profile section(s) of Cargo.toml."
            ),
        },
        Err(e) => FixStep {
            name: "fix_overflow_checks".to_owned(),
            status: "fail".to_owned(),
            detail: format!("Failed to update Cargo.toml: {e}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::fix_overflow_checks_in_toml;

    #[test]
    fn re_enables_overflow_checks_only_in_profile_sections() {
        let input = "[package]\nname = \"demo\"\n\n[profile.release]\nopt-level = 3\noverflow-checks = false # keep comment\n\n[profile.dev]\noverflow-checks = true\n";
        let (updated, count) = fix_overflow_checks_in_toml(input);
        assert_eq!(count, 1);
        assert!(updated.contains("overflow-checks = true # keep comment"));
        assert!(!updated.contains("overflow-checks = false"));
    }
}
