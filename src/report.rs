use anyhow::{Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::engagement::Engagement;
use crate::finding;

pub fn generate(root: &Path, engagement: &Engagement, out: Option<PathBuf>) -> Result<PathBuf> {
    let findings = finding::list(root)?;

    let mut md = String::new();
    writeln!(md, "# Penetration Test Report — {}", engagement.client)?;
    writeln!(md)?;
    writeln!(md, "- **Engagement:** {}", engagement.slug)?;
    writeln!(
        md,
        "- **Date:** {}",
        engagement.created.format("%Y-%m-%d")
    )?;
    if !engagement.rules_of_engagement.is_empty() {
        writeln!(md)?;
        writeln!(md, "## Rules of Engagement")?;
        writeln!(md)?;
        writeln!(md, "{}", engagement.rules_of_engagement)?;
    }

    writeln!(md)?;
    writeln!(md, "## Findings Summary")?;
    writeln!(md)?;
    if findings.is_empty() {
        writeln!(md, "No findings recorded.")?;
    } else {
        writeln!(md, "| ID | Title | Severity | CVSS |")?;
        writeln!(md, "|---|---|---|---|")?;
        for f in &findings {
            writeln!(
                md,
                "| {} | {} | {} | {} |",
                f.id,
                f.title,
                f.severity,
                f.cvss.map(|c| c.to_string()).unwrap_or_else(|| "-".to_string())
            )?;
        }
    }

    for f in &findings {
        writeln!(md)?;
        writeln!(md, "## {} — {} ({})", f.id, f.title, f.severity)?;
        writeln!(md)?;
        if let Some(cvss) = f.cvss {
            writeln!(md, "**CVSS:** {cvss}")?;
            writeln!(md)?;
        }
        if !f.affected.is_empty() {
            writeln!(md, "**Affected assets:** {}", f.affected.join(", "))?;
            writeln!(md)?;
        }
        if !f.description.is_empty() {
            writeln!(md, "### Description")?;
            writeln!(md)?;
            writeln!(md, "{}", f.description)?;
            writeln!(md)?;
        }
        if !f.impact.is_empty() {
            writeln!(md, "### Impact")?;
            writeln!(md)?;
            writeln!(md, "{}", f.impact)?;
            writeln!(md)?;
        }
        if !f.remediation.is_empty() {
            writeln!(md, "### Remediation")?;
            writeln!(md)?;
            writeln!(md, "{}", f.remediation)?;
            writeln!(md)?;
        }
        if !f.evidence.is_empty() {
            writeln!(md, "### Evidence")?;
            writeln!(md)?;
            for e in &f.evidence {
                writeln!(md, "- {e}")?;
            }
        }
    }

    let out_path = out.unwrap_or_else(|| {
        root.join("report")
            .join(format!("report-{}.md", chrono::Utc::now().format("%Y-%m-%d")))
    });
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(&out_path, md).with_context(|| format!("failed to write {}", out_path.display()))?;

    Ok(out_path)
}
