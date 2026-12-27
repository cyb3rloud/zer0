# pentest-harness

A personal CLI tool for automating recon workflows and engagement bookkeeping
during pentest/VAPT work: scaffold a consistent per-client folder structure,
track in/out-of-scope targets so recon tooling never touches something it
shouldn't, run chained recon tool pipelines with a logged audit trail, and turn
recorded findings into a Markdown report.

> **Status:** Right now this is a recon automation and engagement-management
> CLI, **not yet a full pentest harness**. The agent loop and model integration
> needed to drive it as a harness are planned for later.

Engagement data (client folders) is **not** meant to live inside this repo —
run `harness new` from wherever you keep client work. This repo is just the
tool.

## Build

```
cargo build --release
# binary at target/release/harness
```

## Usage

```
harness new <slug> --client "<name>"        # scaffold a new engagement in ./<slug>
cd <slug>

harness scope add <target> [--exclude]      # target: IP, CIDR, or domain
harness scope list
harness scope check <target>

harness recon profiles                      # list built-in + custom profiles
harness recon run <profile> --target <t> [--force]

harness finding new --title <t> --severity <critical|high|medium|low|info> \
  [--cvss <f>] [--asset <a>]... [--description <..>] [--impact <..>] [--remediation <..>]
harness finding list [--severity <s>]

harness report generate [--out <path>]
```

Commands work from any subdirectory of an engagement — `harness` walks up
looking for `engagement.toml`, the same way `git` looks for `.git`.

### Scope enforcement

`recon run` checks the target against `scope.toml` before running anything.
Out-of-scope targets are refused; `--force` overrides but the override is
written to `.harness/manifest.jsonl` so there's a record of it. Every recon
step that does run (tool, args, target, output path, exit code, duration) is
also logged there.

### Recon profiles

Built-in profiles: `web` (subfinder → httpx → nuclei), `network` (nmap),
`subdomain` (subfinder only). Add or override profiles by dropping a TOML
file at `~/.config/harness/profiles/<name>.toml`:

```toml
name = "my-profile"
description = "..."

[[steps]]
tool = "subfinder"
args = ["-d", "{target}", "-silent"]
output = "subfinder.txt"

[[steps]]
tool = "httpx"
args = ["-l", "{prev_output}", "-silent"]   # {prev_output} = previous step's output file
output = "httpx.txt"
requires_prev = true
```

If a step's tool isn't found on `PATH`, that step is skipped (with a warning)
rather than aborting the whole pipeline.

### Findings and reports

`finding new` takes structured fields as flags. If `--description`,
`--impact`, and `--remediation` are all left empty and you're at an
interactive terminal, it opens `$EDITOR` on the finding's TOML file instead
of forcing multi-line writeups through CLI flags.

`report generate` reads every finding under `findings/`, sorts
Critical → Info, and writes a Markdown report under `report/`. Pipe the
result through `pandoc` if you need docx/pdf.

## Roadmap

- Add an execution loop and model integration on top of the existing scope
  checks, recon pipelines, and manifest logging to evolve this into a full
  pentest harness.

## Not in v1

Encrypted loot storage, a TUI, custom report templates/themes, PDF export,
multi-user sync. Single-user local CLI for now.
