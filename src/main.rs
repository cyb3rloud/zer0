mod cli;
mod config;
mod engagement;
mod finding;
mod recon;
mod report;
mod scope;
mod util;

use anyhow::Result;
use clap::Parser;
use owo_colors::OwoColorize;
use tabled::{Table, Tabled};

use cli::{Cli, Command, FindingAction, ReconAction, ReportAction, ScopeAction};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::New { slug, client } => {
            let root = engagement::scaffold(&slug, &client)?;
            println!("{} engagement '{}' at {}", "Created".green().bold(), client, root.display());
        }
        Command::Scope { action } => handle_scope(action)?,
        Command::Recon { action } => handle_recon(action)?,
        Command::Finding { action } => handle_finding(action)?,
        Command::Report { action } => handle_report(action)?,
    }

    Ok(())
}

fn handle_scope(action: ScopeAction) -> Result<()> {
    let root = engagement::find_root()?;
    match action {
        ScopeAction::Add { target, exclude } => {
            scope::add(&root, &target, exclude)?;
            let kind = if exclude { "exclusion" } else { "inclusion" };
            println!("{} {} as {kind}", "Added".green().bold(), target);
        }
        ScopeAction::List => {
            let s = scope::load(&root)?;

            #[derive(Tabled)]
            struct Row {
                #[tabled(rename = "Rule")]
                target: String,
                #[tabled(rename = "Type")]
                kind: &'static str,
            }

            let mut rows: Vec<Row> = s
                .include
                .iter()
                .map(|t| Row { target: t.clone(), kind: "include" })
                .collect();
            rows.extend(
                s.exclude
                    .iter()
                    .map(|t| Row { target: t.clone(), kind: "exclude" }),
            );

            if rows.is_empty() {
                println!("No scope entries yet. Add one with `harness scope add <target>`.");
            } else {
                println!("{}", Table::new(rows));
            }
        }
        ScopeAction::Check { target } => {
            let s = scope::load(&root)?;
            if scope::is_in_scope(&s, &target) {
                println!("{} '{}' is in scope", "IN SCOPE:".green().bold(), target);
            } else {
                println!("{} '{}' is NOT in scope", "OUT OF SCOPE:".red().bold(), target);
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

fn handle_recon(action: ReconAction) -> Result<()> {
    match action {
        ReconAction::Profiles => {
            let profiles = config::list_profiles()?;

            #[derive(Tabled)]
            struct Row {
                #[tabled(rename = "Name")]
                name: String,
                #[tabled(rename = "Description")]
                description: String,
                #[tabled(rename = "Source")]
                source: &'static str,
            }

            let rows: Vec<Row> = profiles
                .into_iter()
                .map(|p| Row { name: p.name, description: p.description, source: p.source })
                .collect();
            println!("{}", Table::new(rows));
        }
        ReconAction::Run { profile, target, force } => {
            let root = engagement::find_root()?;
            let profile = config::load_profile(&profile)?;
            recon::run(&root, &profile, &target, force)?;
        }
    }
    Ok(())
}

fn handle_finding(action: FindingAction) -> Result<()> {
    let root = engagement::find_root()?;
    match action {
        FindingAction::New {
            title,
            severity,
            cvss,
            affected,
            description,
            impact,
            remediation,
        } => {
            let f = finding::new(
                &root,
                &title,
                severity,
                cvss,
                affected,
                description,
                impact,
                remediation,
            )?;
            println!("{} {} — {}", "Recorded".green().bold(), f.id, f.title);
        }
        FindingAction::List { severity } => {
            let mut findings = finding::list(&root)?;
            if let Some(sev) = severity {
                findings.retain(|f| f.severity == sev);
            }

            #[derive(Tabled)]
            struct Row {
                #[tabled(rename = "ID")]
                id: String,
                #[tabled(rename = "Title")]
                title: String,
                #[tabled(rename = "Severity")]
                severity: String,
                #[tabled(rename = "CVSS")]
                cvss: String,
            }

            let rows: Vec<Row> = findings
                .iter()
                .map(|f| Row {
                    id: f.id.clone(),
                    title: f.title.clone(),
                    severity: f.severity.to_string(),
                    cvss: f.cvss.map(|c| c.to_string()).unwrap_or_else(|| "-".to_string()),
                })
                .collect();

            if rows.is_empty() {
                println!("No findings yet. Add one with `harness finding new`.");
            } else {
                println!("{}", Table::new(rows));
            }
        }
    }
    Ok(())
}

fn handle_report(action: ReportAction) -> Result<()> {
    let root = engagement::find_root()?;
    let eng = engagement::load(&root)?;
    match action {
        ReportAction::Generate { out } => {
            let path = report::generate(&root, &eng, out)?;
            println!("{} {}", "Wrote report to".green().bold(), path.display());
        }
    }
    Ok(())
}
