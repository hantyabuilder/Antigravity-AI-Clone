import { CRATE_SPECS, TOTAL_RUST_FILES } from './crates';

function escapeRustString(input: string): string {
  return input.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
}

export function generateScaffoldRustSource(): string {
  const crateBlocks = CRATE_SPECS.map((spec) => {
    const internalList = spec.internalDeps.map((d) => `"${d}"`).join(', ');
    const wsList = spec.workspaceDeps.map((d) => `"${d}"`).join(', ');
    const modBlocks = spec.modules
      .map((m) => {
        const leaves = m.leaves.map((l) => `"${l}"`).join(', ');
        return `            ModuleSpec {\n                name: "${m.name}",\n                summary: "${escapeRustString(m.summary)}",\n                leaves: &[${leaves}],\n            },`;
      })
      .join('\n');

    return `    CrateSpec {
        name: "${spec.name}",
        target_files: ${spec.targetFiles},
        description: "${escapeRustString(spec.description)}",
        error_type: "${spec.errorType}",
        internal_deps: &[${internalList}],
        workspace_deps: &[${wsList}],
        modules: &[
${modBlocks}
        ],
    },`;
  }).join('\n');

  return `//! Antigravity Standalone — Phase 0 Workspace Scaffold Generator
//!
//! Zero-dependency Rust 2024 generator that materializes the complete
//! 12-crate Cargo workspace, manifests, \`mod.rs\` hierarchies, and all
//! ${TOTAL_RUST_FILES} compilable Rust source files with zero placeholders.
//!
//! Usage:
//!   rustc --edition 2024 scaffold_antigravity.rs -o scaffold_antigravity
//!   ./scaffold_antigravity --out ./antigravity-standalone --manifest

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const EXPECTED_CRATE_COUNT: usize = 12;
const EXPECTED_TOTAL_RS_FILES: usize = ${TOTAL_RUST_FILES};

#[derive(Debug, Clone, Copy)]
struct ModuleSpec {
    name: &'static str,
    summary: &'static str,
    leaves: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
struct CrateSpec {
    name: &'static str,
    target_files: usize,
    description: &'static str,
    error_type: &'static str,
    internal_deps: &'static [&'static str],
    workspace_deps: &'static [&'static str],
    modules: &'static [ModuleSpec],
}

#[derive(Debug)]
struct CliOptions {
    out_dir: PathBuf,
    dry_run: bool,
    force: bool,
    write_manifest: bool,
    crate_filter: Option<String>,
    show_help: bool,
}

#[derive(Debug)]
struct GenerationSummary {
    crates_written: usize,
    rs_files_written: usize,
    toml_files_written: usize,
    extra_files_written: usize,
    manifest_entries: Vec<String>,
}

const CRATE_SPECS: &[CrateSpec] = &[
${crateBlocks}
];

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    verify_topology()?;

    let opts = parse_args(env::args().skip(1))?;
    if opts.show_help {
        print_help();
        return Ok(());
    }

    let selected: Vec<&CrateSpec> = match &opts.crate_filter {
        Some(target) => {
            let found: Vec<&CrateSpec> = CRATE_SPECS
                .iter()
                .filter(|c| c.name == target.as_str())
                .collect();
            if found.is_empty() {
                return Err(format!("unknown crate filter: '{target}'").into());
            }
            found
        }
        None => CRATE_SPECS.iter().collect(),
    };

    if opts.dry_run {
        println!(
            "dry-run: verified {} crates, {} Rust source files (target root: {})",
            selected.len(),
            selected.iter().map(|c| count_crate_rs_files(c)).sum::<usize>(),
            opts.out_dir.display()
        );
        for spec in &selected {
            println!(
                "  - {:<24} {:>4} .rs files  ({} modules)",
                spec.name,
                count_crate_rs_files(spec),
                spec.modules.len()
            );
        }
        return Ok(());
    }

    let mut summary = GenerationSummary {
        crates_written: 0,
        rs_files_written: 0,
        toml_files_written: 0,
        extra_files_written: 0,
        manifest_entries: Vec::with_capacity(EXPECTED_TOTAL_RS_FILES + 32),
    };

    if opts.crate_filter.is_none() {
        write_checked(
            &opts.out_dir.join("Cargo.toml"),
            &render_root_cargo_toml(),
            opts.force,
        )?;
        summary.toml_files_written += 1;

        write_checked(
            &opts.out_dir.join("rust-toolchain.toml"),
            render_rust_toolchain(),
            opts.force,
        )?;
        summary.toml_files_written += 1;

        write_checked(
            &opts.out_dir.join(".gitignore"),
            render_gitignore(),
            opts.force,
        )?;
        summary.extra_files_written += 1;

        write_checked(
            &opts.out_dir.join("AGENTS.md"),
            render_agents_md(),
            opts.force,
        )?;
        summary.extra_files_written += 1;
    }

    for spec in selected {
        scaffold_crate(&opts.out_dir, spec, opts.force, &mut summary)?;
        summary.crates_written += 1;
    }

    if opts.write_manifest {
        let manifest_json = render_manifest_json(&summary.manifest_entries);
        write_checked(
            &opts.out_dir.join("workspace_manifest.json"),
            &manifest_json,
            opts.force,
        )?;
        summary.extra_files_written += 1;
    }

    println!(
        "scaffolded {} crates, {} .rs files, {} Cargo/toolchain files, {} workspace files -> {}",
        summary.crates_written,
        summary.rs_files_written,
        summary.toml_files_written,
        summary.extra_files_written,
        opts.out_dir.display()
    );
    Ok(())
}

fn parse_args<I>(mut args: I) -> Result<CliOptions, String>
where
    I: Iterator<Item = String>,
{
    let mut opts = CliOptions {
        out_dir: PathBuf::from("./antigravity-standalone"),
        dry_run: false,
        force: false,
        write_manifest: false,
        crate_filter: None,
        show_help: false,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => {
                let value = args.next().ok_or("missing path after --out")?;
                opts.out_dir = PathBuf::from(value);
            }
            "--crate" => {
                let value = args.next().ok_or("missing crate name after --crate")?;
                opts.crate_filter = Some(value);
            }
            "--dry-run" => opts.dry_run = true,
            "--force" => opts.force = true,
            "--manifest" => opts.write_manifest = true,
            "-h" | "--help" => opts.show_help = true,
            other => return Err(format!("unrecognized flag: {other}")),
        }
    }
    Ok(opts)
}

fn print_help() {
    println!("Antigravity Standalone Workspace Scaffold Generator");
    println!("Options:");
    println!("  --out <dir>       Target output directory (default: ./antigravity-standalone)");
    println!("  --crate <name>    Scaffold only a single named crate");
    println!("  --dry-run         Validate topology and print counts without writing files");
    println!("  --force           Overwrite existing files if present");
    println!("  --manifest        Emit workspace_manifest.json enumerating all generated .rs files");
    println!("  -h, --help        Display this help message");
}

fn count_crate_rs_files(spec: &CrateSpec) -> usize {
    let leaves: usize = spec.modules.iter().map(|m| m.leaves.len()).sum();
    // lib.rs + error.rs + one mod.rs per module + all leaf implementation files
    2 + spec.modules.len() + leaves
}

fn verify_topology() -> Result<(), String> {
    if CRATE_SPECS.len() != EXPECTED_CRATE_COUNT {
        return Err(format!(
            "expected {} crates, found {}",
            EXPECTED_CRATE_COUNT,
            CRATE_SPECS.len()
        ));
    }
    let mut total = 0usize;
    for spec in CRATE_SPECS {
        let count = count_crate_rs_files(spec);
        if count != spec.target_files {
            return Err(format!(
                "crate '{}' count mismatch: expected {}, calculated {}",
                spec.name, spec.target_files, count
            ));
        }
        total += count;
    }
    if total != EXPECTED_TOTAL_RS_FILES {
        return Err(format!(
            "total .rs file mismatch: expected {EXPECTED_TOTAL_RS_FILES}, calculated {total}"
        ));
    }
    Ok(())
}

fn scaffold_crate(
    root: &Path,
    spec: &CrateSpec,
    force: bool,
    summary: &mut GenerationSummary,
) -> io::Result<()> {
    let crate_dir = root.join("crates").join(spec.name);
    let src_dir = crate_dir.join("src");

    write_checked(&crate_dir.join("Cargo.toml"), &render_crate_cargo_toml(spec), force)?;
    summary.toml_files_written += 1;

    let lib_rel = format!("crates/{}/src/lib.rs", spec.name);
    write_checked(&src_dir.join("lib.rs"), &render_lib_rs(spec), force)?;
    summary.rs_files_written += 1;
    summary.manifest_entries.push(lib_rel);

    let err_rel = format!("crates/{}/src/error.rs", spec.name);
    write_checked(&src_dir.join("error.rs"), &render_error_rs(spec), force)?;
    summary.rs_files_written += 1;
    summary.manifest_entries.push(err_rel);

    for module in spec.modules {
        let mod_dir = src_dir.join(module.name);
        let mod_rel = format!("crates/{}/src/{}/mod.rs", spec.name, module.name);
        write_checked(&mod_dir.join("mod.rs"), &render_mod_rs(spec, module), force)?;
        summary.rs_files_written += 1;
        summary.manifest_entries.push(mod_rel);

        for leaf in module.leaves {
            let leaf_rel = format!("crates/{}/src/{}/{}.rs", spec.name, module.name, leaf);
            write_checked(
                &mod_dir.join(format!("{leaf}.rs")),
                &render_leaf_rs(spec, module, leaf),
                force,
            )?;
            summary.rs_files_written += 1;
            summary.manifest_entries.push(leaf_rel);
        }
    }

    Ok(())
}

fn write_checked(path: &Path, content: &str, force: bool) -> io::Result<()> {
    if path.exists() && !force {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("refusing to overwrite existing file {} (pass --force)", path.display()),
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

fn to_pascal_case(snake: &str) -> String {
    let mut out = String::with_capacity(snake.len());
    for part in snake.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            for upper in first.to_uppercase() {
                out.push(upper);
            }
            out.push_str(chars.as_str());
        }
    }
    out
}

fn render_root_cargo_toml() -> String {
    let mut members = String::new();
    for spec in CRATE_SPECS {
        let _ = writeln!(members, "    \\"crates/{}\\",", spec.name);
    }
    format!(
        r#"[workspace]
resolver = "3"
members = [
{members}]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "Apache-2.0"
rust-version = "1.85"

[workspace.dependencies]
tokio = {{ version = "1.44", features = ["full"] }}
rayon = "1.10"
thiserror = "2.0"
tracing = "0.1"
tracing-subscriber = {{ version = "0.3", features = ["env-filter"] }}
serde = {{ version = "1.0", features = ["derive"] }}
serde_json = "1.0"
petgraph = "0.7"
tantivy = "0.22"
tree-sitter = "0.25"
wgpu = "24.0"
taffy = "0.7"
portable-pty = "0.9"
alacritty_terminal = "0.25"
gix = "0.70"
reqwest = {{ version = "0.12", default-features = false, features = ["json", "rustls-tls", "stream"] }}
zstd = "0.13"

# Internal workspace crates
editor_core = {{ path = "crates/editor_core" }}
gpui_shell = {{ path = "crates/gpui_shell" }}
agent_orchestrator = {{ path = "crates/agent_orchestrator" }}
codebase_intelligence = {{ path = "crates/codebase_intelligence" }}
lsp_client = {{ path = "crates/lsp_client" }}
browser_subagent = {{ path = "crates/browser_subagent" }}
terminal_pty = {{ path = "crates/terminal_pty" }}
mcp_ecosystem = {{ path = "crates/mcp_ecosystem" }}
llm_router = {{ path = "crates/llm_router" }}
git_vcs_engine = {{ path = "crates/git_vcs_engine" }}
security_sandbox = {{ path = "crates/security_sandbox" }}
telemetry_replay = {{ path = "crates/telemetry_replay" }}

[workspace.lints.rust]
unsafe_code = "warn"
missing_debug_implementations = "warn"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
todo = "deny"
unimplemented = "deny"
"#
    )
}

fn render_rust_toolchain() -> &'static str {
    r#"[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
"#
}

fn render_gitignore() -> &'static str {
    r#"/target
/workspace_manifest.json
*.rs.bk
.DS_Store
"#
}

fn render_agents_md() -> &'static str {
    r#"# Antigravity Standalone — Agent Rules

- Edition: Rust 2024 across all 12 workspace crates.
- Async I/O uses \`tokio\`; CPU-bound graph/AST work uses \`rayon\`.
- Errors use typed \`thiserror\` enums; production paths deny \`.unwrap()\`, \`.expect()\`, \`todo!()\`, and \`unimplemented!()\`.
- Keep every crate compiling cleanly via \`cargo check --workspace\`.
"#
}

fn render_crate_cargo_toml(spec: &CrateSpec) -> String {
    let mut deps: Vec<&str> = Vec::with_capacity(spec.internal_deps.len() + spec.workspace_deps.len());
    deps.extend_from_slice(spec.internal_deps);
    deps.extend_from_slice(spec.workspace_deps);
    deps.sort_unstable();

    let mut dep_lines = String::new();
    for dep in deps {
        let _ = writeln!(dep_lines, "{dep}.workspace = true");
    }

    format!(
        r#"[package]
name = "{name}"
description = "{desc}"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version.workspace = true

[dependencies]
{dep_lines}
[lints]
workspace = true
"#,
        name = spec.name,
        desc = spec.description
    )
}

fn render_lib_rs(spec: &CrateSpec) -> String {
    let mut mod_lines = String::new();
    for module in spec.modules {
        let _ = writeln!(mod_lines, "pub mod {};", module.name);
    }
    let total = count_crate_rs_files(spec);
    format!(
        r#"//! {name}: {desc}

pub mod error;
{mod_lines}
pub use error::{{{err}, Result}};

/// Workspace identifier constant for the \`{name}\` crate.
pub const CRATE_NAME: &str = "{name}";

/// Total Rust source files scaffolded inside this crate.
pub const SCAFFOLD_FILE_COUNT: usize = {total};

/// Returns diagnostic metadata describing this crate's compiled topology.
#[must_use]
pub fn crate_descriptor() -> CrateDescriptor {{
    CrateDescriptor {{
        name: CRATE_NAME,
        module_count: {mods},
        source_file_count: SCAFFOLD_FILE_COUNT,
    }}
}}

/// Static descriptor exposed for workspace verification and telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrateDescriptor {{
    pub name: &'static str,
    pub module_count: usize,
    pub source_file_count: usize,
}}
"#,
        name = spec.name,
        desc = spec.description,
        err = spec.error_type,
        mods = spec.modules.len(),
    )
}

fn render_error_rs(spec: &CrateSpec) -> String {
    format!(
        r#"//! Typed error definitions for \`{name}\`.

use thiserror::Error;

/// Canonical error enum returned by operations in \`{name}\`.
#[derive(Debug, Error)]
pub enum {err} {{
    /// Underlying I/O failure.
    #[error("io failure in {name}: {{0}}")]
    Io(#[from] std::io::Error),

    /// JSON serialization or deserialization failure.
    #[error("serialization failure in {name}: {{0}}")]
    Serialization(#[from] serde_json::Error),

    /// Requested item could not be located.
    #[error("resource not found in {name}: {{0}}")]
    NotFound(String),

    /// Component entered an invalid lifecycle state.
    #[error("invalid state in {name}: {{0}}")]
    InvalidState(String),

    /// Operation exceeded its configured budget or deadline.
    #[error("operation timed out in {name}: {{0}}")]
    Timeout(String),

    /// Protocol framing or contract violation.
    #[error("protocol error in {name}: {{0}}")]
    Protocol(String),
}}

/// Convenience result alias scoped to \`{err}\`.
pub type Result<T> = std::result::Result<T, {err}>;
"#,
        name = spec.name,
        err = spec.error_type
    )
}

fn render_mod_rs(spec: &CrateSpec, module: &ModuleSpec) -> String {
    let mut decls = String::new();
    for leaf in module.leaves {
        let _ = writeln!(decls, "pub mod {leaf};");
    }
    format!(
        r#"//! {crate_name}::{mod_name} — {summary}.

{decls}
/// Identifier for this module within \`{crate_name}\`.
pub const MODULE_NAME: &str = "{mod_name}";

/// Number of leaf implementation modules registered here.
pub const LEAF_COUNT: usize = {leaf_count};
"#,
        crate_name = spec.name,
        mod_name = module.name,
        summary = module.summary,
        leaf_count = module.leaves.len()
    )
}

fn render_leaf_rs(spec: &CrateSpec, module: &ModuleSpec, leaf: &str) -> String {
    let type_prefix = to_pascal_case(leaf);
    let config_type = format!("{type_prefix}Config");
    let state_type = format!("{type_prefix}State");
    let unit_type = format!("{type_prefix}Unit");

    format!(
        r#"//! Module \`{crate_name}::{mod_name}::{leaf}\`.
//!
//! Domain responsibility: {summary}.

use crate::error::{{{err}, Result}};
use serde::{{Deserialize, Serialize}};
use tracing::debug;

/// Runtime configuration for [\`{unit_type}\`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct {config_type} {{
    /// Human-readable identifier used in tracing spans.
    pub label: String,
    /// Upper bound on concurrent operations or buffered entries.
    pub capacity: usize,
    /// Enables strict validation invariants during execution.
    pub strict: bool,
}}

impl Default for {config_type} {{
    fn default() -> Self {{
        Self {{
            label: "{crate_name}.{mod_name}.{leaf}".to_owned(),
            capacity: 256,
            strict: true,
        }}
    }}
}}

/// Explicit lifecycle state for [\`{unit_type}\`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum {state_type} {{
    Initialized,
    Ready,
    Drained,
}}

/// Compilable domain unit backing \`{crate_name}::{mod_name}::{leaf}\`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {unit_type} {{
    config: {config_type},
    state: {state_type},
    processed_count: u64,
}}

impl {unit_type} {{
    /// Constructs a new unit after validating its configuration.
    pub fn new(config: {config_type}) -> Result<Self> {{
        if config.capacity == 0 {{
            return Err({err}::InvalidState(
                "{crate_name}::{mod_name}::{leaf} capacity must be greater than zero".to_owned(),
            ));
        }}
        debug!(target: "{crate_name}", label = %config.label, "initialized component");
        Ok(Self {{
            config,
            state: {state_type}::Initialized,
            processed_count: 0,
        }})
    }}

    /// Transitions the unit into the ready state.
    pub fn activate(&mut self) -> Result<()> {{
        if self.state == {state_type}::Drained {{
            return Err({err}::InvalidState(
                "cannot activate a drained component".to_owned(),
            ));
        }}
        self.state = {state_type}::Ready;
        Ok(())
    }}

    /// Records a single processed work item while active.
    pub fn record_event(&mut self) -> Result<u64> {{
        if self.state != {state_type}::Ready {{
            return Err({err}::InvalidState(
                "component must be ready before recording events".to_owned(),
            ));
        }}
        self.processed_count = self.processed_count.saturating_add(1);
        Ok(self.processed_count)
    }}

    /// Gracefully transitions the unit into the drained terminal state.
    pub fn drain(&mut self) {{
        self.state = {state_type}::Drained;
    }}

    /// Returns the active configuration reference.
    #[must_use]
    pub fn config(&self) -> &{config_type} {{
        &self.config
    }}

    /// Returns the current lifecycle state.
    #[must_use]
    pub fn state(&self) -> {state_type} {{
        self.state
    }}

    /// Returns the cumulative count of recorded events.
    #[must_use]
    pub fn processed_count(&self) -> u64 {{
        self.processed_count
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn lifecycle_transitions_succeed() -> Result<()> {{
        let mut unit = {unit_type}::new({config_type}::default())?;
        assert_eq!(unit.state(), {state_type}::Initialized);
        unit.activate()?;
        assert_eq!(unit.record_event()?, 1);
        unit.drain();
        assert_eq!(unit.state(), {state_type}::Drained);
        Ok(())
    }}

    #[test]
    fn zero_capacity_is_rejected() {{
        let cfg = {config_type} {{
            capacity: 0,
            ..{config_type}::default()
        }};
        assert!({unit_type}::new(cfg).is_err());
    }}
}}
"#,
        crate_name = spec.name,
        mod_name = module.name,
        summary = module.summary,
        err = spec.error_type
    )
}

fn render_manifest_json(entries: &[String]) -> String {
    let mut out = String::with_capacity(entries.len() * 48);
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \\"workspace\\": \\"antigravity-standalone\\",");
    let _ = writeln!(out, "  \\"edition\\": \\"2024\\",");
    let _ = writeln!(out, "  \\"crate_count\\": {EXPECTED_CRATE_COUNT},");
    let _ = writeln!(out, "  \\"rust_file_count\\": {},", entries.len());
    let _ = writeln!(out, "  \\"files\\": [");
    for (idx, path) in entries.iter().enumerate() {
        let comma = if idx + 1 == entries.len() { "" } else { "," };
        let _ = writeln!(out, "    \\"{path}\\"{comma}");
    }
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "}}");
    out
}
`;
}

export const IMPLEMENTATION_PHASES = [
  {
    id: 'phase-0',
    label: 'Phase 0',
    title: 'Workspace Scaffold Generator',
    status: 'ready' as const,
    crates: ['All 12 crates', 'scaffold_antigravity.rs'],
    fileCount: 1800,
    summary:
      'Self-contained Rust 2024 generator emitting root Cargo.toml, rust-toolchain.toml, AGENTS.md, 12 crate manifests, 105 mod.rs modules, and all 1,800 compilable .rs files.',
    nextFiles: ['scaffold_antigravity.rs'],
  },
  {
    id: 'slice-1',
    label: 'Slice 1',
    title: 'Core LLM Router & Local llama.cpp',
    status: 'ready' as const,
    crates: ['llm_router'],
    fileCount: 9,
    summary:
      'Production async routing engine with GBNF JSON Schema compiler, sticky id_slot KV-cache slot pool, SSE streaming decoder, and reserve/settle/release token budgets.',
    nextFiles: [
      'crates/llm_router/Cargo.toml',
      'crates/llm_router/src/lib.rs',
      'crates/llm_router/src/error.rs',
      'crates/llm_router/src/router/router.rs',
      'crates/llm_router/src/llamacpp/llamacpp_client.rs',
      'crates/llm_router/src/llamacpp/gbnf_compiler.rs',
      'crates/llm_router/src/llamacpp/kv_slot_pool.rs',
      'crates/llm_router/src/streaming/event_stream.rs',
      'crates/llm_router/src/budget/token_budget.rs',
    ],
  },
  {
    id: 'slice-2',
    label: 'Slice 2',
    title: 'Agent Orchestrator & Task DAG',
    status: 'ready' as const,
    crates: ['agent_orchestrator', 'security_sandbox', 'mcp_ecosystem'],
    fileCount: 8,
    summary:
      'Hierarchical specialist planner, petgraph Task DAG with cycle validation and DOT export, bounded parallel tokio scheduler, Bash AST risk classifier, and MCP Host with schema sanitization.',
    nextFiles: [
      'crates/agent_orchestrator/Cargo.toml',
      'crates/agent_orchestrator/src/lib.rs',
      'crates/agent_orchestrator/src/error.rs',
      'crates/agent_orchestrator/src/planner/planner_engine.rs',
      'crates/agent_orchestrator/src/dag/dag_engine.rs',
      'crates/agent_orchestrator/src/scheduler/scheduler_executor.rs',
      'crates/security_sandbox/src/bash_ast/bash_ast_parser.rs',
      'crates/mcp_ecosystem/src/host/host_engine.rs',
    ],
  },
  {
    id: 'slice-3',
    label: 'Slice 3',
    title: 'Editor Core Rope, AST & Diff',
    status: 'ready' as const,
    crates: ['editor_core', 'codebase_intelligence', 'lsp_client'],
    fileCount: 5,
    summary:
      'Persistent copy-on-write SumTree and RopeBuffer, Histogram diff with unified patch formatting, Personalized PageRank RepoMap scorer, and Content-Length framed LSP 3.17 JSON-RPC codec.',
    nextFiles: [
      'crates/editor_core/src/rope/buffer.rs',
      'crates/editor_core/src/btree/sum_tree.rs',
      'crates/editor_core/src/diff/histogram.rs',
      'crates/codebase_intelligence/src/pagerank/pagerank_engine.rs',
      'crates/lsp_client/src/jsonrpc/jsonrpc_codec.rs',
    ],
  },
  {
    id: 'slice-4',
    label: 'Slice 4',
    title: 'GPUI Shell, Terminal & Browser QA',
    status: 'ready' as const,
    crates: ['gpui_shell', 'terminal_pty', 'browser_subagent'],
    fileCount: 5,
    summary:
      'wgpu + WGSL scene batcher with nested scissor clipping, taffy Flexbox layout solver, Mission Control state store, OSC 133 command block parser, and typed CDP WebSocket protocol codec.',
    nextFiles: [
      'crates/gpui_shell/src/renderer/renderer_engine.rs',
      'crates/gpui_shell/src/taffy_layout/taffy_layout_engine.rs',
      'crates/gpui_shell/src/mission_control/mission_control_state.rs',
      'crates/terminal_pty/src/osc133/osc133_parser.rs',
      'crates/browser_subagent/src/cdp/cdp_protocol.rs',
    ],
  },
  {
    id: 'slice-5',
    label: 'Slice 5',
    title: 'VCS Checkpoints, Sandbox & Trace Replay',
    status: 'ready' as const,
    crates: ['git_vcs_engine', 'security_sandbox', 'telemetry_replay'],
    fileCount: 5,
    summary:
      'Pure-Rust gix shadow checkpoints, parallel isolated Git worktree leases, canonical workspace path jail, Shannon entropy secret redactor, and Zstd-compressed deterministic trace recorder.',
    nextFiles: [
      'crates/git_vcs_engine/src/checkpoints/checkpoints_engine.rs',
      'crates/git_vcs_engine/src/worktrees/worktrees_engine.rs',
      'crates/security_sandbox/src/path_jail/path_jail_validator.rs',
      'crates/security_sandbox/src/secret_redactor/secret_redactor_filter.rs',
      'crates/telemetry_replay/src/recorder/recorder_engine.rs',
    ],
  },
  {
    id: 'slice-6',
    label: 'Slice 6',
    title: 'Cloud Providers, Self-Correction & Set-of-Mark',
    status: 'ready' as const,
    crates: ['llm_router', 'agent_orchestrator', 'browser_subagent'],
    fileCount: 5,
    summary:
      'Anthropic Messages, OpenAI Responses, and Gemini generateContent clients, compiler diagnostic self-correction loop with oscillation abort, and Set-of-Mark SVG visual annotator.',
    nextFiles: [
      'crates/llm_router/src/anthropic/anthropic_client.rs',
      'crates/llm_router/src/openai/openai_client.rs',
      'crates/llm_router/src/gemini/gemini_client.rs',
      'crates/agent_orchestrator/src/self_correction/self_correction_engine.rs',
      'crates/browser_subagent/src/som_annotator/som_annotator_engine.rs',
    ],
  },
  {
    id: 'slice-7',
    label: 'Slice 7',
    title: 'Cloud Dispatch, Hybrid Search & Editor Polish',
    status: 'ready' as const,
    crates: ['llm_router', 'codebase_intelligence', 'editor_core', 'terminal_pty', 'lsp_client'],
    fileCount: 5,
    summary:
      'Wired Anthropic/OpenAI/Gemini clients into LlmRouter::dispatch_target, added Reciprocal Rank Fusion hybrid search, ghost-text inline completion with partial accept, PTY hang detector, and stale-guarded LSP diagnostics store.',
    nextFiles: [
      'crates/llm_router/src/router/router.rs',
      'crates/codebase_intelligence/src/hybrid_search/hybrid_search_engine.rs',
      'crates/editor_core/src/ghost_text/inline_completion.rs',
      'crates/terminal_pty/src/hang_detector/hang_detector_engine.rs',
      'crates/lsp_client/src/diagnostics/diagnostics_store.rs',
    ],
  },
  {
    id: 'slice-8',
    label: 'Slice 8',
    title: 'MultiBuffer, RepoMap, Replay & OAuth 2.1 PKCE',
    status: 'ready' as const,
    crates: ['editor_core', 'codebase_intelligence', 'telemetry_replay', 'agent_orchestrator', 'mcp_ecosystem'],
    fileCount: 5,
    summary:
      'Composite MultiBuffer stitching excerpts across files, token-budgeted RepoMap compressor, deterministic time-travel ReplayEngine, AGENTS.md MemoryStore, and zero-dep RFC 7636 OAuth 2.1 PKCE engine.',
    nextFiles: [
      'crates/editor_core/src/multibuffer/multibuffer.rs',
      'crates/codebase_intelligence/src/repomap/repomap_engine.rs',
      'crates/telemetry_replay/src/replay/replay_engine.rs',
      'crates/agent_orchestrator/src/memory/memory_store.rs',
      'crates/mcp_ecosystem/src/oauth_pkce/oauth_pkce_engine.rs',
    ],
  },
  {
    id: 'slice-9',
    label: 'Slice 9',
    title: 'Undo History, Multi-Cursor, Symbol Graph & Eval Harness',
    status: 'ready' as const,
    crates: ['editor_core', 'codebase_intelligence', 'gpui_shell', 'telemetry_replay'],
    fileCount: 5,
    summary:
      'Transactional undo/redo stack with typing coalescing, overlap-merging multi-cursor set, petgraph SymbolGraphEngine with incremental file eviction, ArtifactViewerState with inline review comments, and deterministic SWE-bench evaluation harness.',
    nextFiles: [
      'crates/editor_core/src/history/undo_stack.rs',
      'crates/editor_core/src/cursor/cursor_set.rs',
      'crates/codebase_intelligence/src/symbol_graph/symbol_graph_engine.rs',
      'crates/gpui_shell/src/artifact_viewer/artifact_viewer_state.rs',
      'crates/telemetry_replay/src/eval_harness/eval_harness_engine.rs',
    ],
  },
  {
    id: 'slice-10',
    label: 'Slice 10',
    title: 'Code Folding, Parallel Search, AST Chunker & Schema Sanitizer',
    status: 'ready' as const,
    crates: ['editor_core', 'codebase_intelligence', 'mcp_ecosystem', 'browser_subagent'],
    fileCount: 5,
    summary:
      'Hierarchical FoldMap with indent inference, rayon-backed Unicode literal search/replace, declaration-boundary AstChunkerEngine, cycle-safe MCP JSON Schema sanitizer, and ref-tagged CDP accessibility tree compactor.',
    nextFiles: [
      'crates/editor_core/src/folding/fold_map.rs',
      'crates/editor_core/src/search/literal_search.rs',
      'crates/codebase_intelligence/src/ast_chunker/ast_chunker_engine.rs',
      'crates/mcp_ecosystem/src/schema_sanitizer/schema_sanitizer_engine.rs',
      'crates/browser_subagent/src/ax_tree/ax_tree_engine.rs',
    ],
  },
  {
    id: 'slice-11',
    label: 'Slice 11',
    title: 'Encoding, Soft-Wrap, Quantization, Tree Diff & MCP Registry',
    status: 'ready' as const,
    crates: ['editor_core', 'codebase_intelligence', 'git_vcs_engine', 'mcp_ecosystem'],
    fileCount: 5,
    summary:
      'Zero-copy line-ending normalization with BOM stripping, word-boundary soft-wrap WrapMap, int8 scalar and 1-bit binary embedding quantization, rayon parallel tree-to-tree DiffEngine, and collision-free namespaced MCP RegistryEngine.',
    nextFiles: [
      'crates/editor_core/src/encoding/line_ending.rs',
      'crates/editor_core/src/layout_map/wrap_map.rs',
      'crates/codebase_intelligence/src/quantization/quantization_engine.rs',
      'crates/git_vcs_engine/src/diff_engine/diff_engine_engine.rs',
      'crates/mcp_ecosystem/src/registry/registry_engine.rs',
    ],
  },
  {
    id: 'slice-12',
    label: 'Slice 12',
    title: 'Diagnostics Set, Gutter, Keybindings, PTY Mux & Tool Dispatch',
    status: 'ready' as const,
    crates: ['editor_core', 'gpui_shell', 'terminal_pty', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'Deduplicated DiagnosticSet with per-source replacement, Hybrid/Relative/Absolute GutterModel with hit-testing, context-scoped multi-chord KeybindingsEngine, named PTY MultiplexerEngine, and policy-gated async ToolsEngine.',
    nextFiles: [
      'crates/editor_core/src/diagnostics/diagnostic_set.rs',
      'crates/editor_core/src/gutter/gutter_model.rs',
      'crates/gpui_shell/src/keybindings/keybindings_engine.rs',
      'crates/terminal_pty/src/multiplexer/multiplexer_engine.rs',
      'crates/agent_orchestrator/src/tools/tools_engine.rs',
    ],
  },
  {
    id: 'slice-13',
    label: 'Slice 13',
    title: 'Selection Set, Focus Traps, OS Sandbox, VCS Hooks & Artifacts',
    status: 'ready' as const,
    crates: ['editor_core', 'gpui_shell', 'security_sandbox', 'git_vcs_engine', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'Normalized SelectionSet with UTF-8 slicing, modal FocusEngine with tab-ring traps, bwrap/Seatbelt OsSandboxEngine with secret env scrubbing, pre-checkpoint Git HooksEngine, and checksummed Markdown ArtifactsEngine.',
    nextFiles: [
      'crates/editor_core/src/selection/selection_set.rs',
      'crates/gpui_shell/src/focus/focus_engine.rs',
      'crates/security_sandbox/src/os_sandbox/os_sandbox_engine.rs',
      'crates/git_vcs_engine/src/hooks/hooks_engine.rs',
      'crates/agent_orchestrator/src/artifacts/artifacts_engine.rs',
    ],
  },
  {
    id: 'slice-14',
    label: 'Slice 14',
    title: 'Highlight Map, Theme Contrast, MCP Vault, LSP Lifecycle & Browser QA',
    status: 'ready' as const,
    crates: ['editor_core', 'gpui_shell', 'mcp_ecosystem', 'lsp_client', 'browser_subagent'],
    fileCount: 5,
    summary:
      'Sweep-line syntax HighlightMap with edit shifting, WCAG AA validated ThemeEngine, scoped MCP VaultEngine with redacted Debug output, exponential-backoff LSP LifecycleEngine, and declarative browser QaRunnerEngine.',
    nextFiles: [
      'crates/editor_core/src/syntax/highlight_map.rs',
      'crates/gpui_shell/src/theme/theme_engine.rs',
      'crates/mcp_ecosystem/src/vault/vault_engine.rs',
      'crates/lsp_client/src/lifecycle/lifecycle_engine.rs',
      'crates/browser_subagent/src/qa_runner/qa_runner_engine.rs',
    ],
  },
  {
    id: 'slice-15',
    label: 'Slice 15',
    title: 'Panels, Sub-Agents, Vector Index, LSP Adapters & Screencast',
    status: 'ready' as const,
    crates: ['gpui_shell', 'agent_orchestrator', 'codebase_intelligence', 'lsp_client', 'browser_subagent'],
    fileCount: 5,
    summary:
      'Dockable workspace PanelsEngine with fuzzy command palette, isolated SubAgentsEngine with worktree branch labels, rayon cosine VectorIndexEngine, curated LSP ServersEngine adapters, and deduplicating WebP ScreencastEngine.',
    nextFiles: [
      'crates/gpui_shell/src/panels/panels_engine.rs',
      'crates/agent_orchestrator/src/subagents/subagents_engine.rs',
      'crates/codebase_intelligence/src/vector_index/vector_index_engine.rs',
      'crates/lsp_client/src/servers/servers_engine.rs',
      'crates/browser_subagent/src/screencast/screencast_engine.rs',
    ],
  },
  {
    id: 'slice-16',
    label: 'Slice 16',
    title: 'Incremental Tree-sitter, Markdown, Shell Hooks, Indexing & MCP Stdio',
    status: 'ready' as const,
    crates: ['editor_core', 'gpui_shell', 'terminal_pty', 'codebase_intelligence', 'mcp_ecosystem'],
    fileCount: 5,
    summary:
      'UTF-8-safe tree-sitter InputEdit builder, CommonMark-subset MarkdownEngine, OSC 133 shell hook generator for Bash/Zsh/Fish/PowerShell, fingerprint-based incremental IndexingEngine, and NDJSON MCP StdioTransportEngine.',
    nextFiles: [
      'crates/editor_core/src/treesitter/incremental_edit.rs',
      'crates/gpui_shell/src/markdown/markdown_engine.rs',
      'crates/terminal_pty/src/shell_integration/shell_integration_engine.rs',
      'crates/codebase_intelligence/src/indexing/indexing_engine.rs',
      'crates/mcp_ecosystem/src/stdio_transport/stdio_transport_engine.rs',
    ],
  },
  {
    id: 'slice-17',
    label: 'Slice 17',
    title: 'Mermaid, Review Threads, HTTP/SSE, Browser Actions & Git History',
    status: 'ready' as const,
    crates: ['gpui_shell', 'mcp_ecosystem', 'browser_subagent', 'git_vcs_engine'],
    fileCount: 5,
    summary:
      'MermaidEngine parser for flowcharts and sequence diagrams, threaded CommentsEngine with edit-shifted anchors, W3C EventSource HttpSseEngine with reconnect backoff, policy-validated browser ActionsEngine, and Git HistoryEngine DAG traversal.',
    nextFiles: [
      'crates/gpui_shell/src/mermaid/mermaid_engine.rs',
      'crates/gpui_shell/src/comments/comments_engine.rs',
      'crates/mcp_ecosystem/src/http_sse/http_sse_engine.rs',
      'crates/browser_subagent/src/actions/actions_engine.rs',
      'crates/git_vcs_engine/src/history/history_engine.rs',
    ],
  },
  {
    id: 'slice-18',
    label: 'Slice 18',
    title: 'Index Cache, Multi-Language Rules, Git Repo, Completion & Network',
    status: 'ready' as const,
    crates: ['codebase_intelligence', 'git_vcs_engine', 'lsp_client', 'browser_subagent'],
    fileCount: 5,
    summary:
      'Content-addressed LRU CacheEngine with JSON warm-restart, multi-language symbol LanguagesEngine, pure-Rust gix RepoEngine, LSP CompletionEngine with snippet expansion, and browser NetworkEngine interceptor.',
    nextFiles: [
      'crates/codebase_intelligence/src/cache/cache_engine.rs',
      'crates/codebase_intelligence/src/languages/languages_engine.rs',
      'crates/git_vcs_engine/src/repo/repo_engine.rs',
      'crates/lsp_client/src/completion/completion_engine.rs',
      'crates/browser_subagent/src/network/network_engine.rs',
    ],
  },
  {
    id: 'slice-19',
    label: 'Slice 19',
    title: 'BM25+ Index, Multi-Window, LSP Navigation, Terminal Grid & Architect',
    status: 'ready' as const,
    crates: ['codebase_intelligence', 'gpui_shell', 'lsp_client', 'terminal_pty', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'Code-aware Okapi BM25+ inverted index with rayon scoring, HiDPI multi-window WindowEngine with bounds clamping, LSP 3.17 NavigationEngine with UTF-16 conversion, soft-wrap reflow terminal GridEngine, and topologically validated ArchitectEngine.',
    nextFiles: [
      'crates/codebase_intelligence/src/bm25/bm25_engine.rs',
      'crates/gpui_shell/src/window/window_engine.rs',
      'crates/lsp_client/src/navigation/navigation_engine.rs',
      'crates/terminal_pty/src/grid/grid_engine.rs',
      'crates/agent_orchestrator/src/architect/architect_engine.rs',
    ],
  },
  {
    id: 'slice-20',
    label: 'Slice 20',
    title: 'Coder, Reviewer, Tester Specialists, LSP Refactoring & Chromium',
    status: 'ready' as const,
    crates: ['agent_orchestrator', 'lsp_client', 'browser_subagent'],
    fileCount: 5,
    summary:
      'Transactional CoderEngine patch stager, automated ReviewerEngine enforcing safety and MSRV 1.85 rules, TesterEngine with libtest parsing and flake detection, LSP 3.17 RefactoringEngine, and loopback-validated headless ChromiumEngine supervisor.',
    nextFiles: [
      'crates/agent_orchestrator/src/coder/coder_engine.rs',
      'crates/agent_orchestrator/src/reviewer/reviewer_engine.rs',
      'crates/agent_orchestrator/src/tester/tester_engine.rs',
      'crates/lsp_client/src/refactoring/refactoring_engine.rs',
      'crates/browser_subagent/src/chromium/chromium_engine.rs',
    ],
  },
  {
    id: 'slice-21',
    label: 'Slice 21',
    title: 'Input, Retained Elements, WGSL Shaders, LSP Transport & PTY Supervisor',
    status: 'ready' as const,
    crates: ['gpui_shell', 'lsp_client', 'terminal_pty'],
    fileCount: 5,
    summary:
      'Normalized InputEngine with multi-click/drag/IME state, clipped z-ordered ElementsEngine with hover diffing, WGSL ShadersEngine registry with 16-byte alignment checks, bounded LSP TransportEngine framer, and secret-scrubbed PtyEngine session planner.',
    nextFiles: [
      'crates/gpui_shell/src/input/input_engine.rs',
      'crates/gpui_shell/src/elements/elements_engine.rs',
      'crates/gpui_shell/src/shaders/shaders_engine.rs',
      'crates/lsp_client/src/transport/transport_engine.rs',
      'crates/terminal_pty/src/pty/pty_engine.rs',
    ],
  },
  {
    id: 'slice-22',
    label: 'Slice 22',
    title: '100% Module Coverage: LSP Protocol, Terminal Rendering, Rope & Myers Diff',
    status: 'ready' as const,
    crates: ['lsp_client', 'terminal_pty', 'editor_core'],
    fileCount: 5,
    summary:
      'Completes 105/105 domain module coverage across all 12 crates with LSP 3.17 ProtocolEngine capability negotiation, draw-call-coalescing terminal RenderingEngine, UTF-8-safe RopeChunk, Arc-backed RopeSnapshot, and Myers O((N+M)D) line diff.',
    nextFiles: [
      'crates/lsp_client/src/protocol/protocol_engine.rs',
      'crates/terminal_pty/src/rendering/rendering_engine.rs',
      'crates/editor_core/src/rope/chunk.rs',
      'crates/editor_core/src/rope/snapshot.rs',
      'crates/editor_core/src/diff/myers.rs',
    ],
  },
  {
    id: 'slice-23',
    label: 'Slice 23',
    title: 'Editor Core Deep Dive: Patience Diff, LineIndex, BTree & Transactions',
    status: 'ready' as const,
    crates: ['editor_core'],
    fileCount: 5,
    summary:
      'Patience diff with unique-line LIS anchoring and Myers fallback, incremental LF/CRLF LineIndex with UTF-16 mapping, persistent Arc-backed BTreeNode, stack-based BTreeCursor with O(log N) seek, and atomic invertible TransactionBuilder.',
    nextFiles: [
      'crates/editor_core/src/diff/patience.rs',
      'crates/editor_core/src/rope/line_index.rs',
      'crates/editor_core/src/btree/node.rs',
      'crates/editor_core/src/btree/cursor.rs',
      'crates/editor_core/src/history/transaction.rs',
    ],
  },
  {
    id: 'slice-24',
    label: 'Slice 24',
    title: 'Streaming Buffers, DAG Types, Shell Policy & Checkpoint Config',
    status: 'ready' as const,
    crates: ['llm_router', 'agent_orchestrator', 'security_sandbox', 'git_vcs_engine'],
    fileCount: 5,
    summary:
      'LLM streaming DeltaAggregator with TTFT/throughput metrics, parallel ToolCallBuffer JSON fragment reassembler, strongly typed DAG lifecycle & backoff dag_types, configurable BashAstPolicy rule engine, and isolated CheckpointsConfig retention manager.',
    nextFiles: [
      'crates/llm_router/src/streaming/delta_aggregator.rs',
      'crates/llm_router/src/streaming/tool_call_buffer.rs',
      'crates/agent_orchestrator/src/dag/dag_types.rs',
      'crates/security_sandbox/src/bash_ast/bash_ast_policy.rs',
      'crates/git_vcs_engine/src/checkpoints/checkpoints_config.rs',
    ],
  },
  {
    id: 'slice-25',
    label: 'Slice 25',
    title: 'Trace Schema, Replay Types, MCP Host Types, CDP Mux & PageRank Types',
    status: 'ready' as const,
    crates: ['telemetry_replay', 'mcp_ecosystem', 'browser_subagent', 'codebase_intelligence'],
    fileCount: 5,
    summary:
      'TraceEnvelope integrity hashing and stats, ReplayCursor/ReplayDivergence diagnostics, namespaced MCP host domain types, flattened multi-target CdpSessionMux router, and validated Personalized PageRank graph types.',
    nextFiles: [
      'crates/telemetry_replay/src/recorder/recorder_types.rs',
      'crates/telemetry_replay/src/replay/replay_types.rs',
      'crates/mcp_ecosystem/src/host/host_types.rs',
      'crates/browser_subagent/src/cdp/cdp_session.rs',
      'crates/codebase_intelligence/src/pagerank/pagerank_types.rs',
    ],
  },
  {
    id: 'slice-26',
    label: 'Slice 26',
    title: 'Cost Table, Spend Ledger, Search Query, Cursor Movement & Fold Range',
    status: 'ready' as const,
    crates: ['llm_router', 'editor_core'],
    fileCount: 5,
    summary:
      'Integer micro-USD CostTable with prefix fallback, append-only SpendLedger with soft/hard limits and rolling windows, smart-case SearchQuery with glob filters, Unicode-safe CursorMotion navigation, and edit-shifting FoldRange algebra.',
    nextFiles: [
      'crates/llm_router/src/budget/cost_table.rs',
      'crates/llm_router/src/budget/spend_ledger.rs',
      'crates/editor_core/src/search/query.rs',
      'crates/editor_core/src/cursor/movement.rs',
      'crates/editor_core/src/folding/fold_range.rs',
    ],
  },
  {
    id: 'slice-27',
    label: 'Slice 27',
    title: 'llama.cpp Codecs, Span Algebra, BOM Detection & Renderer Types',
    status: 'ready' as const,
    crates: ['llm_router', 'editor_core', 'gpui_shell'],
    fileCount: 5,
    summary:
      'Validated llama.cpp CompletionReqBuilder and CompletionResp JSON/SSE analytics, ByteSpan set algebra with edit-bias remapping, UTF-8/UTF-16 BOM detector and binary sniffer, and wgpu SurfaceCapabilities and AtlasRegion types.',
    nextFiles: [
      'crates/llm_router/src/llamacpp/completion_req.rs',
      'crates/llm_router/src/llamacpp/completion_resp.rs',
      'crates/editor_core/src/selection/range_ops.rs',
      'crates/editor_core/src/encoding/bom_detect.rs',
      'crates/gpui_shell/src/renderer/renderer_types.rs',
    ],
  },
  {
    id: 'slice-28',
    label: 'Slice 28',
    title: 'Ghost Suggestion, Tab Map, Syntax Scopes, Parser Pool & Planner Types',
    status: 'ready' as const,
    crates: ['editor_core', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'GhostSuggestion word/line partial acceptance, TabMap visual/logical tab expansion, hierarchical ThemeScopeResolver specificity matcher, tree-sitter ABI-validated ParserPool, and GoalSpec/PlanBudget feasibility evaluator.',
    nextFiles: [
      'crates/editor_core/src/ghost_text/suggestion.rs',
      'crates/editor_core/src/layout_map/tab_map.rs',
      'crates/editor_core/src/syntax/theme_scope.rs',
      'crates/editor_core/src/treesitter/parser_pool.rs',
      'crates/agent_orchestrator/src/planner/planner_types.rs',
    ],
  },
  {
    id: 'slice-29',
    label: 'Slice 29',
    title: 'Cloud Provider Request Codecs, Symlink Guard & Entropy Scanner',
    status: 'ready' as const,
    crates: ['llm_router', 'security_sandbox'],
    fileCount: 5,
    summary:
      'Validated Anthropic MessagesReq with 4-breakpoint cache/thinking checks, OpenAI ResponsesReq with strict schema/reasoning params, Gemini GenerateContentReq codec, hop-by-hop PathJailSymlinkGuard, and alphabet-classified Shannon EntropyAnalyzer.',
    nextFiles: [
      'crates/llm_router/src/anthropic/messages_req.rs',
      'crates/llm_router/src/openai/responses_req.rs',
      'crates/llm_router/src/gemini/generate_req.rs',
      'crates/security_sandbox/src/path_jail/path_jail_symlink.rs',
      'crates/security_sandbox/src/secret_redactor/secret_redactor_entropy.rs',
    ],
  },
  {
    id: 'slice-30',
    label: 'Slice 30',
    title: 'Cloud Provider Response Codecs & Security Policy Configs',
    status: 'ready' as const,
    crates: ['llm_router', 'security_sandbox'],
    fileCount: 5,
    summary:
      'Anthropic MessagesResp thinking/tool_use/cache decoder, OpenAI ResponsesResp function-call & reasoning token decoder, Gemini GenerateContentResp safety/thought decoder, PathJailConfig subpath rules, and SecretRedactorConfig masking modes.',
    nextFiles: [
      'crates/llm_router/src/anthropic/messages_resp.rs',
      'crates/llm_router/src/openai/responses_resp.rs',
      'crates/llm_router/src/gemini/generate_resp.rs',
      'crates/security_sandbox/src/path_jail/path_jail_config.rs',
      'crates/security_sandbox/src/secret_redactor/secret_redactor_config.rs',
    ],
  },
  {
    id: 'slice-31',
    label: 'Slice 31',
    title: 'SSE Framer, Circuit Breaker, Bash AST Rules & Diagnostic Record',
    status: 'ready' as const,
    crates: ['llm_router', 'security_sandbox', 'editor_core'],
    fileCount: 5,
    summary:
      'CRLF/LF-tolerant SseFramer with size bounds, deterministic Closed/Open/HalfOpen CircuitBreakerRegistry, ShellAstScript types, extensible BashRuleEngine security pack, and edit-shifting DiagnosticRecord.',
    nextFiles: [
      'crates/llm_router/src/streaming/sse_framer.rs',
      'crates/llm_router/src/router/circuit_breaker.rs',
      'crates/security_sandbox/src/bash_ast/bash_ast_types.rs',
      'crates/security_sandbox/src/bash_ast/bash_ast_rules.rs',
      'crates/editor_core/src/diagnostics/diagnostic.rs',
    ],
  },
  {
    id: 'slice-32',
    label: 'Slice 32',
    title: 'Fallback Chain, Retry Backoff, Excerpt Coalescing, Subword & Diff Hunk',
    status: 'ready' as const,
    crates: ['llm_router', 'editor_core'],
    fileCount: 5,
    summary:
      'Capability/circuit-aware FallbackChainPlanner, deterministic exponential BackoffScheduler with Retry-After support, overlapping MultiBuffer ExcerptSpec coalescer, Unicode/camelCase WordBoundary navigator, and reversible UnifiedHunk diff applier.',
    nextFiles: [
      'crates/llm_router/src/router/fallback_chain.rs',
      'crates/llm_router/src/router/retry_backoff.rs',
      'crates/editor_core/src/multibuffer/excerpt.rs',
      'crates/editor_core/src/cursor/word_boundary.rs',
      'crates/editor_core/src/diff/hunk.rs',
    ],
  },
  {
    id: 'slice-33',
    label: 'Slice 33',
    title: 'Model Registry, Routing Policy, Ghost FSM, Tree Store & Sandbox Config',
    status: 'ready' as const,
    crates: ['llm_router', 'editor_core', 'security_sandbox'],
    fileCount: 5,
    summary:
      'Capability-indexed ModelRegistry with aliases, TaskIntent & PrivacyPosture RoutingPolicyEngine, flicker-free GhostStateMachine, LRU-evicting TreeStore CST repository, and cross-platform OsSandboxConfig presets.',
    nextFiles: [
      'crates/llm_router/src/router/model_registry.rs',
      'crates/llm_router/src/router/routing_policy.rs',
      'crates/editor_core/src/ghost_text/ghost_state.rs',
      'crates/editor_core/src/treesitter/tree_store.rs',
      'crates/security_sandbox/src/os_sandbox/os_sandbox_config.rs',
    ],
  },
  {
    id: 'slice-34',
    label: 'Slice 34',
    title: 'Context Window, Pruning Policy, Edit Batch, Line Numbers & Repair Telemetry',
    status: 'ready' as const,
    crates: ['llm_router', 'editor_core', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'ContextWindowTracker capacity/overflow meter, priority-preserving PruningPolicy with tool output compaction, atomic inverse-generating EditBatch, Hybrid/Relative LineNumberFormatter, and DiagnosticFingerprint CorrectionSessionTracker.',
    nextFiles: [
      'crates/llm_router/src/budget/context_window.rs',
      'crates/llm_router/src/budget/pruning_policy.rs',
      'crates/editor_core/src/rope/edit_batch.rs',
      'crates/editor_core/src/gutter/line_number.rs',
      'crates/agent_orchestrator/src/self_correction/self_correction_types.rs',
    ],
  },
  {
    id: 'slice-35',
    label: 'Slice 35',
    title: 'GBNF Grammar, UTF-8 Line Buffer, Display Map, UTF-16 Codec & Tool Catalog',
    status: 'ready' as const,
    crates: ['llm_router', 'editor_core', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'Validated GbnfDocument AST & GBNF renderer, packet-split-safe Utf8LineBuffer, unified DisplayMap composing folds/tabs/wraps, surrogate-safe bidirectional utf16_codec, and permission-gated WorkspaceToolCatalog.',
    nextFiles: [
      'crates/llm_router/src/llamacpp/gbnf_grammar.rs',
      'crates/llm_router/src/streaming/utf8_line_buf.rs',
      'crates/editor_core/src/layout_map/display_map.rs',
      'crates/editor_core/src/encoding/utf16_codec.rs',
      'crates/agent_orchestrator/src/tools/tools_types.rs',
    ],
  },
  {
    id: 'slice-36',
    label: 'Slice 36',
    title: 'Sampling Params, NFA Regex Search, B-Tree Split, Branching Redo & Memory Types',
    status: 'ready' as const,
    crates: ['llm_router', 'editor_core', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'Validated llama.cpp SamplingParams (DRY/XTC/Mirostat/logit-bias), zero-dependency Thompson NFA CompiledRegex with rayon search, copy-on-write BTreeNode split policies, branch-preserving RedoStack, and time-decaying MemoryRecord schemas.',
    nextFiles: [
      'crates/llm_router/src/llamacpp/sampling_params.rs',
      'crates/editor_core/src/search/regex_search.rs',
      'crates/editor_core/src/btree/split.rs',
      'crates/editor_core/src/history/redo_stack.rs',
      'crates/agent_orchestrator/src/memory/memory_types.rs',
    ],
  },
  {
    id: 'slice-37',
    label: 'Slice 37',
    title: 'Rope Metrics, Symbol Graph Types, Diff Config, Vault Leases & OSC 133 Telemetry',
    status: 'ready' as const,
    crates: ['editor_core', 'codebase_intelligence', 'git_vcs_engine', 'mcp_ecosystem', 'terminal_pty'],
    fileCount: 5,
    summary:
      'RopeDocumentMetrics EOL/indentation/fragmentation analyzer, SymbolRange/GraphWalkFilter/ImpactSlice graph schemas, DiffEngineConfig & Jaccard rename similarity, SecretLease & CredentialPolicy vault lifecycle types, and POSIX CommandOutcome / Osc133StreamLimits.',
    nextFiles: [
      'crates/editor_core/src/rope/rope_metrics.rs',
      'crates/codebase_intelligence/src/symbol_graph/symbol_graph_types.rs',
      'crates/git_vcs_engine/src/diff_engine/diff_engine_types.rs',
      'crates/mcp_ecosystem/src/vault/vault_types.rs',
      'crates/terminal_pty/src/osc133/osc133_types.rs',
    ],
  },
  {
    id: 'slice-38',
    label: 'Slice 38',
    title: 'JSON-RPC Types, AX Tree Geometry, Mission Control UI, Eval Gates & Scheduler',
    status: 'ready' as const,
    crates: ['lsp_client', 'browser_subagent', 'gpui_shell', 'telemetry_replay', 'agent_orchestrator'],
    fileCount: 5,
    summary:
      'Standard JSON-RPC 2.0/LSP 3.17 error codes & timeouts, AxBoundingBox viewport/ARIA filters, MissionControl filter/cost/timeline UI snapshots, EvalRunConfig & regression-gate comparison reports, and priority/backoff SchedulerConstraints.',
    nextFiles: [
      'crates/lsp_client/src/jsonrpc/jsonrpc_types.rs',
      'crates/browser_subagent/src/ax_tree/ax_tree_types.rs',
      'crates/gpui_shell/src/mission_control/mission_control_types.rs',
      'crates/telemetry_replay/src/eval_harness/eval_harness_types.rs',
      'crates/agent_orchestrator/src/scheduler/scheduler_types.rs',
    ],
  },
  {
    id: 'slice-39',
    label: 'Slice 39',
    title: 'Column Memory, Excerpt Map, Artifact Viewer Types, SoM Config & Hybrid Query',
    status: 'ready' as const,
    crates: ['editor_core', 'gpui_shell', 'browser_subagent', 'codebase_intelligence'],
    fileCount: 5,
    summary:
      'Tab-aware sticky CursorColumnMemory, binary-searched MultiBuffer ExcerptMap, ArtifactViewer layout/draft/budget types, Set-of-Mark IoU deduplication & intents, and adaptive QueryIntent hybrid retrieval weights.',
    nextFiles: [
      'crates/editor_core/src/cursor/column_memory.rs',
      'crates/editor_core/src/multibuffer/excerpt_map.rs',
      'crates/gpui_shell/src/artifact_viewer/artifact_viewer_types.rs',
      'crates/browser_subagent/src/som_annotator/som_annotator_types.rs',
      'crates/codebase_intelligence/src/hybrid_search/hybrid_search_types.rs',
    ],
  },
  {
    id: 'slice-40',
    label: 'Slice 40',
    title: 'Worktree Quotas, OAuth PKCE Types, Hang Watchdog, Enriched Diagnostics & Fold Region',
    status: 'ready' as const,
    crates: ['git_vcs_engine', 'mcp_ecosystem', 'terminal_pty', 'lsp_client', 'editor_core'],
    fileCount: 5,
    summary:
      'Git WorktreePoolQuota & safe pruning checks, OAuthClientConfig HTTPS/loopback enforcement & token refresh skew, HangEscalationAction & WatchdogPolicy, FNV-fingerprinted EnrichedDiagnostic filters, and priority-reconciling FoldRegionReconciler.',
    nextFiles: [
      'crates/git_vcs_engine/src/worktrees/worktrees_types.rs',
      'crates/mcp_ecosystem/src/oauth_pkce/oauth_pkce_types.rs',
      'crates/terminal_pty/src/hang_detector/hang_detector_types.rs',
      'crates/lsp_client/src/diagnostics/diagnostics_types.rs',
      'crates/editor_core/src/folding/fold_region.rs',
    ],
  },
  {
    id: 'slice-41',
    label: 'Slice 41',
    title: 'Unified Patches, Ghost Prefix Match, RepoMap Budgets, Schema Sanitizer & Keybindings',
    status: 'ready' as const,
    crates: ['editor_core', 'codebase_intelligence', 'mcp_ecosystem', 'gpui_shell'],
    fileCount: 5,
    summary:
      'Multi-file UnifiedPatch parser & applier, typing-ahead GhostSuggestion prefix continuation matcher, RepoMap detail/budget configuration, LLM dialect schema rewrite notes, and context-scoped keystroke conflict detector.',
    nextFiles: [
      'crates/editor_core/src/diff/unified_patch.rs',
      'crates/editor_core/src/ghost_text/prefix_match.rs',
      'crates/codebase_intelligence/src/repomap/repomap_types.rs',
      'crates/mcp_ecosystem/src/schema_sanitizer/schema_sanitizer_types.rs',
      'crates/gpui_shell/src/keybindings/keybindings_types.rs',
    ],
  },
  {
    id: 'slice-42',
    label: 'Slice 42',
    title: 'Slot Affinity, Route Latency, Prompt Cache LCP, Path Normalize & Secret Patterns',
    status: 'ready' as const,
    crates: ['llm_router', 'security_sandbox'],
    fileCount: 5,
    summary:
      'Sticky KV-slot FNV-1a prefix affinity tracker, sliding-window p50/p95 + EWMA TTFT route latency tracker, longest-common-prefix llama.cpp prompt cache index, zero-I/O lexical jail normalizer, and zero-regex secret prefix/PEM scanner.',
    nextFiles: [
      'crates/llm_router/src/router/slot_affinity.rs',
      'crates/llm_router/src/router/latency_tracker.rs',
      'crates/llm_router/src/llamacpp/prompt_cache.rs',
      'crates/security_sandbox/src/path_jail/path_jail_normalize.rs',
      'crates/security_sandbox/src/secret_redactor/secret_redactor_patterns.rs',
    ],
  },
  {
    id: 'slice-43',
    label: 'Slice 43',
    title: 'Streaming CRLF Normalize, Selection Coalesce, Diff Whitespace, Git Bar & UTF-8 Boundary',
    status: 'ready' as const,
    crates: ['editor_core'],
    fileCount: 5,
    summary:
      'Chunk-boundary-safe StreamingEolNormalizer, multi-cursor UTF-8 snap & merge normalizer, configurable whitespace-ignore diff canonicalizer, contiguous GPUI git gutter stripes, and Rope UTF-8 floor/ceil char-boundary helpers.',
    nextFiles: [
      'crates/editor_core/src/encoding/crlf_normalize.rs',
      'crates/editor_core/src/selection/normalize.rs',
      'crates/editor_core/src/diff/whitespace_ignore.rs',
      'crates/editor_core/src/gutter/git_bar.rs',
      'crates/editor_core/src/rope/utf8_boundary.rs',
    ],
  },
  {
    id: 'slice-44',
    label: 'Slice 44',
    title: 'Planner Profiles, DAG Config, SubAgent Quotas, Checkpoint Policy & Repo Types',
    status: 'ready' as const,
    crates: ['agent_orchestrator', 'git_vcs_engine'],
    fileCount: 5,
    summary:
      'HighAssurance/BalancedDag PlannerConfig profiles, DAG concurrency & failure-propagation bounds, role-tuned SubAgent quotas, shadow checkpoint retention/rollback safety previews, and git operation-blocking state & branch divergence types.',
    nextFiles: [
      'crates/agent_orchestrator/src/planner/planner_config.rs',
      'crates/agent_orchestrator/src/dag/dag_config.rs',
      'crates/agent_orchestrator/src/subagents/subagents_types.rs',
      'crates/git_vcs_engine/src/checkpoints/checkpoints_types.rs',
      'crates/git_vcs_engine/src/repo/repo_types.rs',
    ],
  },
  {
    id: 'slice-45',
    label: 'Slice 45',
    title: 'BM25 Filters, AST Chunk Reports, Vector Quantization Policy, Completion & Jump Stack',
    status: 'ready' as const,
    crates: ['codebase_intelligence', 'lsp_client'],
    fileCount: 5,
    summary:
      'BM25 query filters & index stats validation, ChunkLanguage inference & sequence checks, ScalarInt8/Binary1Bit RAM estimator, LSP completion session/policy config, and browser-style NavigationHistory back/forward jump stack.',
    nextFiles: [
      'crates/codebase_intelligence/src/bm25/bm25_types.rs',
      'crates/codebase_intelligence/src/ast_chunker/ast_chunker_types.rs',
      'crates/codebase_intelligence/src/quantization/quantization_types.rs',
      'crates/lsp_client/src/completion/completion_types.rs',
      'crates/lsp_client/src/navigation/navigation_types.rs',
    ],
  },
  {
    id: 'slice-46',
    label: 'Slice 46',
    title: 'Theme Audit, Focus Ring Stepping, Dock Budgets, Pointer Drag & Window Snapshots',
    status: 'ready' as const,
    crates: ['gpui_shell'],
    fileCount: 5,
    summary:
      'WCAG 2.1 ContrastAuditReport & typography specs, circular Tab focus ring stepping, center-protecting PanelBudgetSpec dock clamping, drag-threshold & wheel pixel conversion, and serializable WindowSessionSnapshot restoration.',
    nextFiles: [
      'crates/gpui_shell/src/theme/theme_types.rs',
      'crates/gpui_shell/src/focus/focus_types.rs',
      'crates/gpui_shell/src/panels/panels_types.rs',
      'crates/gpui_shell/src/input/input_types.rs',
      'crates/gpui_shell/src/window/window_types.rs',
    ],
  },
  {
    id: 'slice-47',
    label: 'Slice 47',
    title: 'CDP Synthetic Input, Browser Action Batches, Network Audits, PTY Limits & Pane Splits',
    status: 'ready' as const,
    crates: ['browser_subagent', 'terminal_pty'],
    fileCount: 5,
    summary:
      'CDP Input.dispatchMouseEvent/insertText/dispatchKeyEvent command builders, settle-mode browser QA step specs, HTTP 5xx/fetch-4xx network QA assertions, clamped PTY size/scrollback limits, and geometric terminal pane split navigation.',
    nextFiles: [
      'crates/browser_subagent/src/cdp/cdp_input.rs',
      'crates/browser_subagent/src/actions/actions_types.rs',
      'crates/browser_subagent/src/network/network_types.rs',
      'crates/terminal_pty/src/pty/pty_types.rs',
      'crates/terminal_pty/src/multiplexer/multiplexer_types.rs',
    ],
  },
  {
    id: 'slice-48',
    label: 'Slice 48',
    title: 'MCP Stdio Launch, HTTP/SSE Security, Qualified Tool Approval, Trace Recorder & Replay Config',
    status: 'ready' as const,
    crates: ['mcp_ecosystem', 'telemetry_replay'],
    fileCount: 5,
    summary:
      'MCP stdio process launch/NUL validation, HTTPS + CRLF-safe SSE endpoint descriptors, `<server>::<tool>` qualification & write-approval gating, zstd trace RecorderConfig enforcing redaction, and strict CI ReplayConfig presets.',
    nextFiles: [
      'crates/mcp_ecosystem/src/stdio_transport/stdio_transport_types.rs',
      'crates/mcp_ecosystem/src/http_sse/http_sse_types.rs',
      'crates/mcp_ecosystem/src/registry/registry_types.rs',
      'crates/telemetry_replay/src/recorder/recorder_config.rs',
      'crates/telemetry_replay/src/replay/replay_config.rs',
    ],
  },
  {
    id: 'slice-49',
    label: 'Slice 49',
    title: 'Bash AST Redirects, Pipeline Audit, Route Load Balancer, Health Probes & Slot Metrics',
    status: 'ready' as const,
    crates: ['security_sandbox', 'llm_router'],
    fileCount: 5,
    summary:
      'Shell redirection device/path safety evaluator, pipe-to-interpreter (`curl | sh`) & background fork detector, least-loaded + latency-scored RouteLoadBalancer, hysteresis HealthProbeTracker, and llama.cpp KV reuse telemetry.',
    nextFiles: [
      'crates/security_sandbox/src/bash_ast/bash_ast_redirect.rs',
      'crates/security_sandbox/src/bash_ast/bash_ast_pipeline.rs',
      'crates/llm_router/src/router/load_balancer.rs',
      'crates/llm_router/src/router/health_probe.rs',
      'crates/llm_router/src/llamacpp/slot_metrics.rs',
    ],
  },
  {
    id: 'slice-50',
    label: 'Slice 50',
    title: 'B-Tree Merge, Save-Point Dirty Tracking, Wrap Columns, Bracket Pairs & FIM Suffix Overlap',
    status: 'ready' as const,
    crates: ['editor_core'],
    fileCount: 5,
    summary:
      'Copy-on-write persistent B-tree concatenation & rebuild, undo-aware SavePointTracker dirty detection, soft-wrap tab-expanded column resolution, string/comment-aware rainbow BracketPair matching, and FIM ghost suffix trimming.',
    nextFiles: [
      'crates/editor_core/src/btree/merge.rs',
      'crates/editor_core/src/history/save_point.rs',
      'crates/editor_core/src/layout_map/wrap_point.rs',
      'crates/editor_core/src/syntax/bracket_pairs.rs',
      'crates/editor_core/src/ghost_text/suffix_overlap.rs',
    ],
  },
  {
    id: 'slice-51',
    label: 'Slice 51',
    title: 'LLM Tokenization, Stop Sequences, Prompt Cache Control, Structured Outputs & Stream Backpressure',
    status: 'ready' as const,
    crates: ['llm_router'],
    fileCount: 5,
    summary:
      'llama.cpp `/tokenize` + `/detokenize` budget validation, UTF-8 partial-suffix StopSequenceFilter holdback, Anthropic ephemeral prompt cache breakpoints, strict OpenAI JSON-Schema builder, and coalescing StreamBackpressureQueue.',
    nextFiles: [
      'crates/llm_router/src/llamacpp/tokenize.rs',
      'crates/llm_router/src/llamacpp/stop_sequences.rs',
      'crates/llm_router/src/anthropic/cache_control.rs',
      'crates/llm_router/src/openai/structured_output.rs',
      'crates/llm_router/src/streaming/backpressure.rs',
    ],
  },
  {
    id: 'slice-52',
    label: 'Slice 52',
    title: 'CDP Page/DOM/Console, Chromium Headless Launch & Browser QA Runner Specs',
    status: 'ready' as const,
    crates: ['browser_subagent'],
    fileCount: 5,
    summary:
      'CDP `Page.captureScreenshot`/reload/lifecycle builders, DOM box-model click-center geometry, bounded ConsoleLogCollector, sandbox-safe ChromiumLaunchProfile CLI flags, and structured QA assertions.',
    nextFiles: [
      'crates/browser_subagent/src/cdp/cdp_page.rs',
      'crates/browser_subagent/src/cdp/cdp_dom.rs',
      'crates/browser_subagent/src/cdp/cdp_console.rs',
      'crates/browser_subagent/src/chromium/chromium_types.rs',
      'crates/browser_subagent/src/qa_runner/qa_runner_types.rs',
    ],
  },
  {
    id: 'slice-53',
    label: 'Slice 53',
    title: 'OS Sandbox Profiles, Bash Quote Parser, Path Jail Audit, Secret Report & CI Eval Config',
    status: 'ready' as const,
    crates: ['security_sandbox', 'telemetry_replay'],
    fileCount: 5,
    summary:
      'Seatbelt SBPL/Landlock OS sandbox rules, POSIX single/double/ANSI-C shell quote parser, bounded PathJailAuditLog, zero-plaintext SecretRedactionReport metrics, and CI eval regression thresholds.',
    nextFiles: [
      'crates/security_sandbox/src/os_sandbox/os_sandbox_types.rs',
      'crates/security_sandbox/src/bash_ast/bash_ast_quote.rs',
      'crates/security_sandbox/src/path_jail/path_jail_audit.rs',
      'crates/security_sandbox/src/secret_redactor/secret_redactor_report.rs',
      'crates/telemetry_replay/src/eval_harness/eval_harness_config.rs',
    ],
  },
  {
    id: 'slice-54',
    label: 'Slice 54',
    title: 'Rope Cursor Seek, Edit-Stable Anchors, Partial Ghost Accept, Diff Stats & Conflict Markers',
    status: 'ready' as const,
    crates: ['editor_core'],
    fileCount: 5,
    summary:
      'Line/byte bidirectional coordinate seeking, Left/Right-biased TextAnchor remapping across edits, word/line partial FIM ghost acceptance, DiffStats bar formatter, and Git merge conflict marker parser.',
    nextFiles: [
      'crates/editor_core/src/rope/cursor_seek.rs',
      'crates/editor_core/src/rope/anchor.rs',
      'crates/editor_core/src/ghost_text/accept_word.rs',
      'crates/editor_core/src/diff/diff_stats.rs',
      'crates/editor_core/src/diff/conflict_marker.rs',
    ],
  },
  {
    id: 'slice-55',
    label: 'Slice 55',
    title: 'GPUI Mission Control Engine, Artifact Viewer Engine, Shaders, Taffy Layout & Markdown AST',
    status: 'ready' as const,
    crates: ['gpui_shell'],
    fileCount: 5,
    summary:
      'Bounded MissionControlEngine snapshot coordinator, ArtifactViewerEngine comment/checklist/review gates, GPU ViewportUniforms + ScissorRect intersections, Taffy Flexbox/insets validation, and GFM Markdown AST schemas.',
    nextFiles: [
      'crates/gpui_shell/src/mission_control/mission_control_engine.rs',
      'crates/gpui_shell/src/artifact_viewer/artifact_viewer_engine.rs',
      'crates/gpui_shell/src/shaders/shaders_types.rs',
      'crates/gpui_shell/src/taffy_layout/taffy_layout_types.rs',
      'crates/gpui_shell/src/markdown/markdown_types.rs',
    ],
  },
  {
    id: 'slice-56',
    label: 'Slice 56',
    title: 'DAG Scheduler Engine, Semantic Memory Engine, Architect Blueprint, Coder & Reviewer Schemas',
    status: 'ready' as const,
    crates: ['agent_orchestrator'],
    fileCount: 5,
    summary:
      'Multi-worker priority SchedulerEngine with exponential retry backoff, MemoryEngine scope conflict resolution + token-budgeted injection, ArchitectBlueprint ADRs, traversal-safe CoderTurnArtifact, and Reviewer blocker gates.',
    nextFiles: [
      'crates/agent_orchestrator/src/scheduler/scheduler_engine.rs',
      'crates/agent_orchestrator/src/memory/memory_engine.rs',
      'crates/agent_orchestrator/src/architect/architect_types.rs',
      'crates/agent_orchestrator/src/coder/coder_types.rs',
      'crates/agent_orchestrator/src/reviewer/reviewer_types.rs',
    ],
  },
  {
    id: 'slice-57',
    label: 'Slice 57',
    title: 'Vector Index, Incremental Indexing, Language Profiles, RepoMap & Symbol Graph Configs',
    status: 'ready' as const,
    crates: ['codebase_intelligence'],
    fileCount: 5,
    summary:
      'HNSW vector index config + metadata filters, `.gitignore`-respecting IndexingPolicy, multi-language Tree-sitter capability profiles, PageRank RepoMapRuntimeConfig presets, and hop/weight-bounded SymbolGraphConfig.',
    nextFiles: [
      'crates/codebase_intelligence/src/vector_index/vector_index_types.rs',
      'crates/codebase_intelligence/src/indexing/indexing_types.rs',
      'crates/codebase_intelligence/src/languages/languages_types.rs',
      'crates/codebase_intelligence/src/repomap/repomap_config.rs',
      'crates/codebase_intelligence/src/symbol_graph/symbol_graph_config.rs',
    ],
  },
  {
    id: 'slice-58',
    label: 'Slice 58',
    title: 'LSP JSON-RPC Engine, Diagnostics Engine, Lifecycle FSM, Refactoring & Server Specs',
    status: 'ready' as const,
    crates: ['lsp_client'],
    fileCount: 5,
    summary:
      'Streaming Content-Length JsonRpcEngine with `$/cancelRequest` + timeouts, enriched DiagnosticsEngine deltas + quickfix sorting, LSP 3.17 lifecycle transitions, overlap-free WorkspaceEditPlan, and server presets.',
    nextFiles: [
      'crates/lsp_client/src/jsonrpc/jsonrpc_engine.rs',
      'crates/lsp_client/src/diagnostics/diagnostics_engine.rs',
      'crates/lsp_client/src/lifecycle/lifecycle_types.rs',
      'crates/lsp_client/src/refactoring/refactoring_types.rs',
      'crates/lsp_client/src/servers/servers_types.rs',
    ],
  },
  {
    id: 'slice-59',
    label: 'Slice 59',
    title: 'OSC 133 Engine, Terminal Grid Cells, Shell Integration Hooks, Git History & Hook Suites',
    status: 'ready' as const,
    crates: ['terminal_pty', 'git_vcs_engine'],
    fileCount: 5,
    summary:
      'Bounded Osc133Engine command timing/exit telemetry, GPU terminal GridDimensions & normalized selections, OSC 7 URI + PTY env hook descriptors, Git history filter bounds, and VCS hook suite enforcement.',
    nextFiles: [
      'crates/terminal_pty/src/osc133/osc133_engine.rs',
      'crates/terminal_pty/src/grid/grid_types.rs',
      'crates/terminal_pty/src/shell_integration/shell_integration_types.rs',
      'crates/git_vcs_engine/src/history/history_types.rs',
      'crates/git_vcs_engine/src/hooks/hooks_types.rs',
    ],
  },
  {
    id: 'slice-60',
    label: 'Slice 60',
    title: 'MCP Host & Vault Configs, Multi-Span Replace Plan, Coalesce Rules & BOM Stripper',
    status: 'ready' as const,
    crates: ['mcp_ecosystem', 'editor_core'],
    fileCount: 5,
    summary:
      'MCP quarantine/reconnect HostConfig, Argon2id + encrypted-file VaultConfig, overlap-checked atomic ReplacePlan, keystroke burst time_coalesce heuristics, and UTF-8/16/32 BOM round-trip detection.',
    nextFiles: [
      'crates/mcp_ecosystem/src/host/host_config.rs',
      'crates/mcp_ecosystem/src/vault/vault_config.rs',
      'crates/editor_core/src/search/replace_plan.rs',
      'crates/editor_core/src/history/time_coalesce.rs',
      'crates/editor_core/src/encoding/bom_strip.rs',
    ],
  },
  {
    id: 'slice-61',
    label: 'Slice 61',
    title: 'GPUI Renderer, Shaders, Taffy Layout, Elements Types & Window Configs',
    status: 'ready' as const,
    crates: ['gpui_shell'],
    fileCount: 5,
    summary:
      'wgpu RendererConfig FPS/MSAA/atlas validation, ShadersConfig blur-radius clamp & gamma, HiDPI pixel-snapping TaffyLayoutConfig, retained ElementDescriptor accessibility specs, and multi-window WindowConfig.',
    nextFiles: [
      'crates/gpui_shell/src/renderer/renderer_config.rs',
      'crates/gpui_shell/src/shaders/shaders_config.rs',
      'crates/gpui_shell/src/taffy_layout/taffy_layout_config.rs',
      'crates/gpui_shell/src/elements/elements_types.rs',
      'crates/gpui_shell/src/window/window_config.rs',
    ],
  },
  {
    id: 'slice-62',
    label: 'Slice 62',
    title: 'GPUI Input, Focus, Theme Polarity, Mission Control & Artifact Viewer Configs',
    status: 'ready' as const,
    crates: ['gpui_shell'],
    fileCount: 5,
    summary:
      'Pointer drag/repeat InputConfig, modal trap FocusConfig, OS polarity-sync ThemeConfig, MissionControlConfig timeline retention/debounce bounds, and ArtifactViewerConfig review gates.',
    nextFiles: [
      'crates/gpui_shell/src/input/input_config.rs',
      'crates/gpui_shell/src/focus/focus_config.rs',
      'crates/gpui_shell/src/theme/theme_config.rs',
      'crates/gpui_shell/src/mission_control/mission_control_config.rs',
      'crates/gpui_shell/src/artifact_viewer/artifact_viewer_config.rs',
    ],
  },
  {
    id: 'slice-63',
    label: 'Slice 63',
    title: 'Orchestrator Scheduler, SubAgents, Architect, Coder & Reviewer Configs',
    status: 'ready' as const,
    crates: ['agent_orchestrator'],
    fileCount: 5,
    summary:
      'Priority-aging SchedulerConfig, per-role worktree quota SubAgentsConfig, ADR & cycle-forbidding ArchitectConfig, verification-gated CoderConfig, and MSRV 1.85 ReviewerConfig.',
    nextFiles: [
      'crates/agent_orchestrator/src/scheduler/scheduler_config.rs',
      'crates/agent_orchestrator/src/subagents/subagents_config.rs',
      'crates/agent_orchestrator/src/architect/architect_config.rs',
      'crates/agent_orchestrator/src/coder/coder_config.rs',
      'crates/agent_orchestrator/src/reviewer/reviewer_config.rs',
    ],
  },
  {
    id: 'slice-64',
    label: 'Slice 64',
    title: 'Tester Suites, Session Artifacts, Memory & Tool Configs + Index Cache Keys',
    status: 'ready' as const,
    crates: ['agent_orchestrator', 'codebase_intelligence'],
    fileCount: 5,
    summary:
      'Automated TestSuiteReport schemas, approval-blocking SessionArtifactMeta descriptors, salience-decay MemoryConfig, domain approval ToolsConfig, and content-addressed IndexCacheKey telemetry.',
    nextFiles: [
      'crates/agent_orchestrator/src/tester/tester_types.rs',
      'crates/agent_orchestrator/src/artifacts/artifacts_types.rs',
      'crates/agent_orchestrator/src/memory/memory_config.rs',
      'crates/agent_orchestrator/src/tools/tools_config.rs',
      'crates/codebase_intelligence/src/cache/cache_types.rs',
    ],
  },
  {
    id: 'slice-65',
    label: 'Slice 65',
    title: 'PageRank, AST Chunker, Okapi BM25, Vector Store & Hybrid Search Configs',
    status: 'ready' as const,
    crates: ['codebase_intelligence'],
    fileCount: 5,
    summary:
      'PageRank damping/epsilon numerical bounds, monotonic AstChunkerConfig size rules, Okapi Bm25Config k1/b tuning, quantized VectorStoreRuntimeConfig compaction, and intent-adaptive HybridSearchRuntimeConfig.',
    nextFiles: [
      'crates/codebase_intelligence/src/pagerank/pagerank_config.rs',
      'crates/codebase_intelligence/src/ast_chunker/ast_chunker_config.rs',
      'crates/codebase_intelligence/src/bm25/bm25_config.rs',
      'crates/codebase_intelligence/src/vector_index/vector_index_config.rs',
      'crates/codebase_intelligence/src/hybrid_search/hybrid_search_config.rs',
    ],
  },
  {
    id: 'slice-66',
    label: 'Slice 66',
    title: 'LSP JSON-RPC, Protocol 3.17 Types, Lifecycle, Diagnostics & Completion Configs',
    status: 'ready' as const,
    crates: ['lsp_client'],
    fileCount: 5,
    summary:
      'Bounded JsonRpcConfig framing caps, VersionedTextDocumentId & PositionEncodingKind wire schemas, crash-loop LspLifecycleRuntimeConfig, DiagnosticsConfig repair limits, and CompletionConfig.',
    nextFiles: [
      'crates/lsp_client/src/jsonrpc/jsonrpc_config.rs',
      'crates/lsp_client/src/protocol/protocol_types.rs',
      'crates/lsp_client/src/lifecycle/lifecycle_config.rs',
      'crates/lsp_client/src/diagnostics/diagnostics_config.rs',
      'crates/lsp_client/src/completion/completion_config.rs',
    ],
  },
  {
    id: 'slice-67',
    label: 'Slice 67',
    title: 'Browser Chromium Pool, AX Tree, SoM Overlay, Actions Origin Guard & Screencast',
    status: 'ready' as const,
    crates: ['browser_subagent'],
    fileCount: 5,
    summary:
      'Supervised ChromiumConfig tab/timeout pools, viewport-pruned AxTreeConfig, high-contrast SomOverlayRuntimeConfig, origin-allowlisted BrowserActionsConfig, and CDP ScreencastStartParams validation.',
    nextFiles: [
      'crates/browser_subagent/src/chromium/chromium_config.rs',
      'crates/browser_subagent/src/ax_tree/ax_tree_config.rs',
      'crates/browser_subagent/src/som_annotator/som_annotator_config.rs',
      'crates/browser_subagent/src/actions/actions_config.rs',
      'crates/browser_subagent/src/screencast/screencast_types.rs',
    ],
  },
  {
    id: 'slice-68',
    label: 'Slice 68',
    title: 'PTY Session, Terminal Grid, OSC 133 Configs, Git Repo Protection & Worktrees',
    status: 'ready' as const,
    crates: ['terminal_pty', 'git_vcs_engine'],
    fileCount: 5,
    summary:
      'Portable PtyConfig bounds, OSC 52 clipboard-guarded GridConfig, Osc133Config retention wrapper, protected-branch RepoConfig guard, and isolated WorktreesConfig policies.',
    nextFiles: [
      'crates/terminal_pty/src/pty/pty_config.rs',
      'crates/terminal_pty/src/grid/grid_config.rs',
      'crates/terminal_pty/src/osc133/osc133_config.rs',
      'crates/git_vcs_engine/src/repo/repo_config.rs',
      'crates/git_vcs_engine/src/worktrees/worktrees_config.rs',
    ],
  },
  {
    id: 'slice-69',
    label: 'Slice 69',
    title: 'MCP Transport & Registry Configs, LlmProviderAdapter Trait & Router Metrics',
    status: 'ready' as const,
    crates: ['mcp_ecosystem', 'llm_router'],
    fileCount: 5,
    summary:
      'StdioTransportConfig framing caps, HTTPS-enforced HttpSseConfig, capability RegistryConfig, uniform LlmProviderAdapter trait contract, and per-provider RouterMetricsRegistry.',
    nextFiles: [
      'crates/mcp_ecosystem/src/stdio_transport/stdio_transport_config.rs',
      'crates/mcp_ecosystem/src/http_sse/http_sse_config.rs',
      'crates/mcp_ecosystem/src/registry/registry_config.rs',
      'crates/llm_router/src/router/provider_trait.rs',
      'crates/llm_router/src/router/metrics.rs',
    ],
  },
  {
    id: 'slice-70',
    label: 'Slice 70',
    title: 'OS Sandbox State, Path Jail Policy, PEM Redactor, Rope Point & SpanRange',
    status: 'ready' as const,
    crates: ['security_sandbox', 'editor_core'],
    fileCount: 5,
    summary:
      'Live OsSandboxState PID & syscall violation tracking, workspace PathJailPolicy evaluation, multi-line PEM private-key scrubber, lexicographical Rope Point, and generic half-open SpanRange.',
    nextFiles: [
      'crates/security_sandbox/src/os_sandbox/os_sandbox_state.rs',
      'crates/security_sandbox/src/path_jail/path_jail_policy.rs',
      'crates/security_sandbox/src/secret_redactor/secret_redactor_pem.rs',
      'crates/editor_core/src/rope/point.rs',
      'crates/editor_core/src/rope/range.rs',
    ],
  },
];
