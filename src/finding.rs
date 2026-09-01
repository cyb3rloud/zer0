use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io::IsTerminal;
use std::path::Path;
use std::process::Command;

pub const FINDINGS_DIR: &str = "findings";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Severity::Critical => "Critical",
            Severity::High => "High",
            Severity::Medium => "Medium",
            Severity::Low => "Low",
            Severity::Info => "Info",
        };
        write!(f, "{s}")
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    #[serde(default)]
    pub cvss: Option<f32>,
    #[serde(default)]
    pub affected: Vec<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub impact: String,
    #[serde(default)]
    pub remediation: String,
    #[serde(default)]
    pub evidence: Vec<String>,
    pub created: DateTime<Utc>,
}

fn next_id(root: &Path) -> Result<String> {
    let dir = root.join(FINDINGS_DIR);
    let mut max = 0u32;
    if dir.is_dir() {
        for entry in fs::read_dir(&dir).context("failed to read findings directory")? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(rest) = name.strip_prefix('F') {
                let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(n) = digits.parse::<u32>() {
                    max = max.max(n);
                }
            }
        }
    }
    Ok(format!("F{:03}", max + 1))
}

#[allow(clippy::too_many_arguments)]
pub fn new(
    root: &Path,
    title: &str,
    severity: Severity,
    cvss: Option<f32>,
    affected: Vec<String>,
    description: String,
    impact: String,
    remediation: String,
) -> Result<Finding> {
    let id = next_id(root)?;
    let finding = Finding {
        id: id.clone(),
        title: title.to_string(),
        severity,
        cvss,
        affected,
        description,
        impact,
        remediation,
        evidence: Vec::new(),
        created: Utc::now(),
    };

    let path = root
        .join(FINDINGS_DIR)
        .join(format!("{id}-{}.toml", crate::util::slugify(title)));
    let toml_str = toml::to_string_pretty(&finding)?;
    fs::write(&path, toml_str).with_context(|| format!("failed to write {}", path.display()))?;

    // If the caller left the free-text fields empty and we're attached to a
    // terminal, hand off to $EDITOR for the write-up instead of forcing
    // multi-line text through CLI flags.
    if finding.description.is_empty()
        && finding.impact.is_empty()
        && finding.remediation.is_empty()
        && std::io::stdin().is_terminal()
    {
        let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
        let status = Command::new(&editor).arg(&path).status();
        match status {
            Ok(s) if s.success() => {
                let text = fs::read_to_string(&path)?;
                let edited: Finding = toml::from_str(&text)
                    .context("edited finding file is no longer valid TOML")?;
                return Ok(edited);
            }
            _ => {
                eprintln!("(editor exited without saving changes; finding left as scaffold)");
            }
        }
    }

    Ok(finding)
}

pub fn list(root: &Path) -> Result<Vec<Finding>> {
    let dir = root.join(FINDINGS_DIR);
    let mut findings = Vec::new();
    if dir.is_dir() {
        for entry in fs::read_dir(&dir).context("failed to read findings directory")? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                let text = fs::read_to_string(&path)
                    .with_context(|| format!("failed to read {}", path.display()))?;
                let finding: Finding = toml::from_str(&text)
                    .with_context(|| format!("failed to parse {}", path.display()))?;
                findings.push(finding);
            }
        }
    }
    findings.sort_by(|a, b| a.severity.cmp(&b.severity).then_with(|| a.id.cmp(&b.id)));
    Ok(findings)
}
