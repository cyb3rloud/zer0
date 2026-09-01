use clap::{Parser, Subcommand};

use crate::finding::Severity;

#[derive(Parser)]
#[command(name = "harness", version, about = "A personal pentest engagement harness")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Scaffold a new engagement directory
    New {
        /// Directory name / engagement slug
        slug: String,
        #[arg(long)]
        client: String,
    },
    /// Manage the engagement's scope
    Scope {
        #[command(subcommand)]
        action: ScopeAction,
    },
    /// Run recon tool pipelines
    Recon {
        #[command(subcommand)]
        action: ReconAction,
    },
    /// Manage findings
    Finding {
        #[command(subcommand)]
        action: FindingAction,
    },
    /// Generate a report from recorded findings
    Report {
        #[command(subcommand)]
        action: ReportAction,
    },
}

#[derive(Subcommand)]
pub enum ScopeAction {
    /// Add a target (IP, CIDR, or domain) to scope
    Add {
        target: String,
        /// Add as an out-of-scope exclusion instead of an inclusion
        #[arg(long)]
        exclude: bool,
    },
    /// List current scope
    List,
    /// Check whether a target is in scope
    Check { target: String },
}

#[derive(Subcommand)]
pub enum ReconAction {
    /// List available recon profiles
    Profiles,
    /// Run a recon profile against a target
    Run {
        profile: String,
        #[arg(long)]
        target: String,
        /// Run even if the target is not in scope (logged in the manifest)
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
pub enum FindingAction {
    /// Record a new finding
    New {
        #[arg(long)]
        title: String,
        #[arg(long, value_enum)]
        severity: Severity,
        #[arg(long)]
        cvss: Option<f32>,
        #[arg(long = "asset")]
        affected: Vec<String>,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long, default_value = "")]
        impact: String,
        #[arg(long, default_value = "")]
        remediation: String,
    },
    /// List recorded findings
    List {
        #[arg(long, value_enum)]
        severity: Option<Severity>,
    },
}

#[derive(Subcommand)]
pub enum ReportAction {
    /// Generate a Markdown report from all findings
    Generate {
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
}
