use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const ENGAGEMENT_FILE: &str = "engagement.toml";

#[derive(Debug, Serialize, Deserialize)]
pub struct Engagement {
    pub client: String,
    pub slug: String,
    pub created: DateTime<Utc>,
    #[serde(default)]
    pub rules_of_engagement: String,
    #[serde(default)]
    pub contacts: Vec<String>,
}

/// Walk up from the current directory looking for `engagement.toml`,
/// the same way `git` walks up looking for `.git`.
pub fn find_root() -> Result<PathBuf> {
    let mut dir = env::current_dir().context("failed to read current directory")?;
    loop {
        if dir.join(ENGAGEMENT_FILE).is_file() {
            return Ok(dir);
        }
        if !dir.pop() {
            bail!(
                "not inside an engagement (no {} found in this or any parent directory)",
                ENGAGEMENT_FILE
            );
        }
    }
}

pub fn load(root: &Path) -> Result<Engagement> {
    let text = fs::read_to_string(root.join(ENGAGEMENT_FILE))
        .with_context(|| format!("failed to read {}", ENGAGEMENT_FILE))?;
    toml::from_str(&text).context("failed to parse engagement.toml")
}

pub fn scaffold(slug: &str, client: &str) -> Result<PathBuf> {
    let root = PathBuf::from(slug);
    if root.exists() {
        bail!("directory '{}' already exists", slug);
    }

    for sub in ["notes", "recon", "loot", "findings", "evidence", "report", ".harness"] {
        fs::create_dir_all(root.join(sub))
            .with_context(|| format!("failed to create {}/{}", slug, sub))?;
    }

    let engagement = Engagement {
        client: client.to_string(),
        slug: slug.to_string(),
        created: Utc::now(),
        rules_of_engagement: String::new(),
        contacts: Vec::new(),
    };
    let toml_str = toml::to_string_pretty(&engagement)?;
    fs::write(root.join(ENGAGEMENT_FILE), toml_str)
        .with_context(|| format!("failed to write {}/{}", slug, ENGAGEMENT_FILE))?;

    crate::scope::init_empty(&root)?;

    fs::write(
        root.join(".harness").join("manifest.jsonl"),
        "",
    )
    .context("failed to create manifest.jsonl")?;

    Ok(root)
}
