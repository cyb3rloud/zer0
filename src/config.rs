use anyhow::{Context, Result, bail};
use std::fs;
use std::path::PathBuf;

use crate::recon::Profile;

const BUILTIN_PROFILES: &[(&str, &str)] = &[
    ("web", include_str!("../profiles/web.toml")),
    ("network", include_str!("../profiles/network.toml")),
    ("subdomain", include_str!("../profiles/subdomain.toml")),
];

fn user_profiles_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".config/harness/profiles"))
}

/// Load a profile by name. A user override at
/// `~/.config/harness/profiles/<name>.toml` takes precedence over a
/// built-in of the same name.
pub fn load_profile(name: &str) -> Result<Profile> {
    if let Some(dir) = user_profiles_dir() {
        let path = dir.join(format!("{name}.toml"));
        if path.is_file() {
            let text = fs::read_to_string(&path)
                .with_context(|| format!("failed to read {}", path.display()))?;
            return toml::from_str(&text)
                .with_context(|| format!("failed to parse {}", path.display()));
        }
    }

    for (builtin_name, contents) in BUILTIN_PROFILES {
        if *builtin_name == name {
            return toml::from_str(contents).context("failed to parse built-in profile");
        }
    }

    bail!(
        "no recon profile named '{name}' (built-in: web, network, subdomain; or add one to ~/.config/harness/profiles/)"
    )
}

pub struct ProfileSummary {
    pub name: String,
    pub description: String,
    pub source: &'static str,
}

pub fn list_profiles() -> Result<Vec<ProfileSummary>> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();

    if let Some(dir) = user_profiles_dir()
        && dir.is_dir()
    {
        for entry in fs::read_dir(&dir).context("failed to read profiles directory")? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                let text = fs::read_to_string(&path)
                    .with_context(|| format!("failed to read {}", path.display()))?;
                let profile: Profile = toml::from_str(&text)
                    .with_context(|| format!("failed to parse {}", path.display()))?;
                seen.insert(profile.name.clone());
                out.push(ProfileSummary {
                    name: profile.name,
                    description: profile.description,
                    source: "user",
                });
            }
        }
    }

    for (name, contents) in BUILTIN_PROFILES {
        if seen.contains(*name) {
            continue;
        }
        let profile: Profile = toml::from_str(contents).context("failed to parse built-in profile")?;
        out.push(ProfileSummary {
            name: profile.name,
            description: profile.description,
            source: "built-in",
        });
    }

    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}
