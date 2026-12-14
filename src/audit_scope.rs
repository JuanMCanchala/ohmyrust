//! Path-based code scope classification shared by `audit`, `investigate`, and `prescribe`.
//!
//! Scope answers "would a finding here ship to users?" from the workspace-relative
//! path alone. In-file `#[cfg(test)]` regions are handled separately by the audit scanner.

/// Where a source file lives in a Cargo package layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    /// Library or binary code that ships (`src/**` that is not a test helper).
    Production,
    /// Integration tests (`tests/**`) or unit-test files (`*_test.rs`, `*_tests.rs`, `**/tests/**`).
    Test,
    /// Benchmarks (`benches/**`).
    Bench,
    /// Examples (`examples/**`).
    Example,
    /// Cargo build scripts (`build.rs` at a package root).
    BuildScript,
}

impl Scope {
    /// Stable lower-case name used in JSON output.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Production => "production",
            Self::Test => "test",
            Self::Bench => "bench",
            Self::Example => "example",
            Self::BuildScript => "build-script",
        }
    }

    /// True for source that is not shipped as application runtime code.
    /// Build scripts are included here even though their failures can stop a build.
    pub fn is_non_production(self) -> bool {
        !matches!(self, Self::Production)
    }

    /// True for shipped application code and build scripts, excluding test/demo code.
    pub fn is_production_code(self) -> bool {
        matches!(self, Self::Production | Self::BuildScript)
    }
}

fn has_segment(rel_path: &str, segment: &str) -> bool {
    rel_path.split('/').any(|part| part == segment)
}

/// Classify a workspace-relative, `/`-separated path.
pub fn classify_path(rel_path: &str) -> Scope {
    let path = rel_path.replace('\\', "/");
    let file_name = path.rsplit('/').next().unwrap_or(path.as_str());

    if has_segment(&path, "benches") {
        return Scope::Bench;
    }
    if has_segment(&path, "examples") {
        return Scope::Example;
    }
    if has_segment(&path, "tests")
        || file_name.ends_with("_test.rs")
        || file_name.ends_with("_tests.rs")
        || file_name == "tests.rs"
    {
        return Scope::Test;
    }
    if file_name == "build.rs" {
        let parent_is_src = path
            .rsplit('/')
            .nth(1)
            .is_some_and(|parent| parent == "src");
        if !parent_is_src {
            return Scope::BuildScript;
        }
    }
    Scope::Production
}

pub(crate) fn normalize_rel(root: &std::path::Path, full: &std::path::Path) -> String {
    full.strip_prefix(root)
        .unwrap_or(full)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Compute a 0-100 size-normalized score from severity-weighted production finding density.
/// Uses a 1,000-line floor so small repos match the raw `score` scale while large workspaces
/// with low finding density do not bottom out at 0.
pub(crate) fn compute_normalized_score(
    prod_errors: usize,
    prod_warnings: usize,
    production_lines_scanned: usize,
    raw_score: u32,
) -> u32 {
    if production_lines_scanned == 0 {
        return raw_score;
    }
    let weighted = prod_errors
        .saturating_mul(15)
        .saturating_add(prod_warnings.saturating_mul(5));
    if weighted == 0 {
        return 100;
    }
    let effective_lines = u128::try_from(production_lines_scanned.max(1000)).unwrap_or(1000);
    let numerator = u128::try_from(weighted)
        .unwrap_or(u128::MAX)
        .saturating_mul(1000);
    let penalty = numerator.div_ceil(effective_lines).min(100);
    100_u32.saturating_sub(u32::try_from(penalty).unwrap_or(100))
}

#[cfg(test)]
mod tests {
    use super::{Scope, classify_path};

    #[test]
    fn classifies_cargo_layout() {
        let cases = [
            ("src/lib.rs", Scope::Production),
            ("crates/a/src/app/mod.rs", Scope::Production),
            ("tests/integration.rs", Scope::Test),
            ("crates/a/tests/canvas/moves.rs", Scope::Test),
            ("crates/a/src/svg_tests.rs", Scope::Test),
            ("crates/a/src/foo_test.rs", Scope::Test),
            ("crates/a/src/i18n/tests.rs", Scope::Test),
            ("crates/a/src/document/tests/save.rs", Scope::Test),
            ("crates/a/benches/draw.rs", Scope::Bench),
            ("crates/a/benches/inputs/mod.rs", Scope::Bench),
            ("examples/demo.rs", Scope::Example),
            ("build.rs", Scope::BuildScript),
            ("crates/a/build.rs", Scope::BuildScript),
            ("crates/a/src/build.rs", Scope::Production),
            ("crates\\a\\benches\\x.rs", Scope::Bench),
        ];
        for (path, expected) in cases {
            assert_eq!(classify_path(path), expected, "{path}");
        }
    }

    #[test]
    fn only_production_ships() {
        assert!(!Scope::Production.is_non_production());
        assert!(Scope::Bench.is_non_production());
        assert_eq!(Scope::BuildScript.as_str(), "build-script");
    }
}
