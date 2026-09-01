use anyhow::{Context, Result};
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::IpAddr;
use std::path::Path;

pub const SCOPE_FILE: &str = "scope.toml";

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Scope {
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
}

pub fn init_empty(root: &Path) -> Result<()> {
    let scope = Scope::default();
    let toml_str = toml::to_string_pretty(&scope)?;
    fs::write(root.join(SCOPE_FILE), toml_str).context("failed to write scope.toml")?;
    Ok(())
}

pub fn load(root: &Path) -> Result<Scope> {
    let text = fs::read_to_string(root.join(SCOPE_FILE)).context("failed to read scope.toml")?;
    toml::from_str(&text).context("failed to parse scope.toml")
}

pub fn save(root: &Path, scope: &Scope) -> Result<()> {
    let toml_str = toml::to_string_pretty(scope)?;
    fs::write(root.join(SCOPE_FILE), toml_str).context("failed to write scope.toml")?;
    Ok(())
}

pub fn add(root: &Path, target: &str, exclude: bool) -> Result<()> {
    let mut scope = load(root)?;
    let list = if exclude {
        &mut scope.exclude
    } else {
        &mut scope.include
    };
    if !list.iter().any(|t| t == target) {
        list.push(target.to_string());
    }
    save(root, &scope)
}

/// Does `entry` (an include/exclude rule: IP, CIDR, or domain) match `target`?
fn matches(entry: &str, target: &str) -> bool {
    if let Ok(entry_net) = entry.parse::<IpNet>() {
        return target
            .parse::<IpAddr>()
            .map(|ip| entry_net.contains(&ip))
            .unwrap_or(false);
    }
    if let Ok(entry_ip) = entry.parse::<IpAddr>() {
        return target
            .parse::<IpAddr>()
            .map(|ip| ip == entry_ip)
            .unwrap_or(false);
    }
    let entry_lower = entry.to_lowercase();
    let target_lower = target.to_lowercase();
    target_lower == entry_lower || target_lower.ends_with(&format!(".{entry_lower}"))
}

/// A target is in scope if it matches at least one include rule and no exclude rule.
pub fn is_in_scope(scope: &Scope, target: &str) -> bool {
    let included = scope.include.iter().any(|e| matches(e, target));
    if !included {
        return false;
    }
    !scope.exclude.iter().any(|e| matches(e, target))
}
