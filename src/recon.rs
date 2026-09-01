use anyhow::{Context, Result, bail};
use chrono::Utc;
use owo_colors::OwoColorize;
use serde::Deserialize;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use crate::scope;
use crate::util::slugify;

pub const RECON_DIR: &str = "recon";
pub const MANIFEST_FILE: &str = ".harness/manifest.jsonl";

#[derive(Debug, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
pub struct Step {
    pub tool: String,
    #[serde(default)]
    pub args: Vec<String>,
    pub output: String,
    #[serde(default)]
    pub requires_prev: bool,
}

fn append_manifest(root: &Path, entry: serde_json::Value) -> Result<()> {
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(MANIFEST_FILE))
        .context("failed to open manifest.jsonl")?;
    writeln!(file, "{entry}")?;
    Ok(())
}

pub fn run(root: &Path, profile: &Profile, target: &str, force: bool) -> Result<()> {
    let scope_data = scope::load(root)?;
    let in_scope = scope::is_in_scope(&scope_data, target);

    if !in_scope {
        eprintln!(
            "{} '{}' is not in scope for this engagement.",
            "REFUSED:".red().bold(),
            target
        );
        if !force {
            eprintln!("Add it with `harness scope add {target}`, or re-run with --force to override (this will be logged).");
            bail!("target out of scope");
        }
        eprintln!(
            "{} proceeding anyway due to --force (recorded in manifest.jsonl)",
            "WARNING:".yellow().bold()
        );
        append_manifest(
            root,
            serde_json::json!({
                "timestamp": Utc::now().to_rfc3339(),
                "event": "scope_override",
                "target": target,
                "profile": profile.name,
            }),
        )?;
    }

    let target_dir = root.join(RECON_DIR).join(slugify(target));
    fs::create_dir_all(&target_dir)
        .with_context(|| format!("failed to create {}", target_dir.display()))?;

    let mut prev_output: Option<std::path::PathBuf> = None;

    for step in &profile.steps {
        if which::which(&step.tool).is_err() {
            eprintln!(
                "{} '{}' not found on PATH, skipping step (output: {})",
                "SKIP:".yellow().bold(),
                step.tool,
                step.output
            );
            continue;
        }

        if step.requires_prev && prev_output.is_none() {
            eprintln!(
                "{} step for '{}' requires output from a previous step that was skipped; skipping too",
                "SKIP:".yellow().bold(),
                step.tool
            );
            continue;
        }

        let prev_str = prev_output
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let args: Vec<String> = step
            .args
            .iter()
            .map(|a| a.replace("{target}", target).replace("{prev_output}", &prev_str))
            .collect();

        println!("{} {} {}", "RUN:".green().bold(), step.tool, args.join(" "));

        let start = Instant::now();
        let output = Command::new(&step.tool)
            .args(&args)
            .output()
            .with_context(|| format!("failed to execute {}", step.tool))?;
        let duration_ms = start.elapsed().as_millis();

        let out_path = target_dir.join(&step.output);
        fs::write(&out_path, &output.stdout)
            .with_context(|| format!("failed to write {}", out_path.display()))?;

        append_manifest(
            root,
            serde_json::json!({
                "timestamp": Utc::now().to_rfc3339(),
                "event": "recon_step",
                "target": target,
                "profile": profile.name,
                "tool": step.tool,
                "args": args,
                "output": out_path.to_string_lossy(),
                "exit_code": output.status.code(),
                "duration_ms": duration_ms,
            }),
        )?;

        if !output.status.success() {
            eprintln!(
                "{} {} exited with {:?}",
                "WARN:".yellow().bold(),
                step.tool,
                output.status.code()
            );
        }

        prev_output = Some(out_path);
    }

    Ok(())
}
