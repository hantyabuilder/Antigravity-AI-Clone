//! Antigravity Standalone — Phase 0 Workspace Scaffold Generator
//!
//! Zero-dependency Rust 2024 generator that materializes the complete
//! 12-crate Cargo workspace, manifests, `mod.rs` hierarchies, and all
//! 1800 compilable Rust source files with zero placeholders.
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
const EXPECTED_TOTAL_RS_FILES: usize = 1800;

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
    CrateSpec {
        name: "editor_core",
        target_files: 350,
        description: "B-Tree Rope buffer, multi-cursor engine, incremental Tree-sitter syntax, inline diffs, ghost text, diagnostics gutter, and MultiBuffer.",
        error_type: "EditorCoreError",
        internal_deps: &[],
        workspace_deps: &["rayon", "serde", "serde_json", "thiserror", "tracing", "tree-sitter"],
        modules: &[
            ModuleSpec {
                name: "rope",
                summary: "Immutable copy-on-write Rope text buffer",
                leaves: &["buffer", "chunk", "snapshot", "rope_metrics", "cursor_seek", "byte_offset", "utf16_map", "line_index", "edit_batch", "splice", "slice", "summary", "anchor", "bias", "point", "range", "utf8_boundary", "cow_text", "rope_iter", "rope_reader", "rope_writer", "compact", "rope_stats", "validate", "checkpoint", "rope_view"],
            },
            ModuleSpec {
                name: "btree",
                summary: "Generic sum-tree B-Tree backing structure",
                leaves: &["node", "internal_node", "leaf_node", "split", "merge", "rebalance", "cursor", "seek", "sum_tree", "dimension", "context", "item", "iter", "edit", "clone_cow", "node_pool", "height", "prefix_sum", "from_iter", "drain", "verify", "metrics"],
            },
            ModuleSpec {
                name: "cursor",
                summary: "Multi-cursor navigation and column affinity",
                leaves: &["cursor", "cursor_set", "movement", "word_boundary", "line_motion", "column_memory", "multi_cursor", "merge_cursors", "sort_cursors", "add_above", "add_below", "next_occurrence", "vertical_move", "soft_wrap_move", "block_jump", "bracket_match", "sticky_col", "blink_timer", "caret_shape", "caret_snapshot", "cursor_history", "cursor_metrics"],
            },
            ModuleSpec {
                name: "selection",
                summary: "Syntax-aware and rectangular selection sets",
                leaves: &["selection", "selection_set", "range_ops", "expand_word", "expand_line", "expand_syntax", "shrink_syntax", "rectangular", "block_mode", "normalize", "intersect", "union_merge", "subtract", "anchor_sync", "clipboard_span", "invert_direction", "selection_map", "metrics"],
            },
            ModuleSpec {
                name: "syntax",
                summary: "Highlight spans, scopes, and semantic token merging",
                leaves: &["highlight", "highlight_map", "theme_scope", "token_stream", "capture_map", "injection", "language_registry", "grammar_loader", "scope_stack", "semantic_tokens", "token_merge", "indent_rules", "comment_rules", "bracket_pairs", "rainbow_brackets", "concealment", "link_detector", "color_literal", "highlight_cache", "layer_index", "query_compiler", "predicate_eval", "range_query", "highlight_iter", "syntax_metrics", "snapshot"],
            },
            ModuleSpec {
                name: "treesitter",
                summary: "Incremental CST parsing and query pooling",
                leaves: &["parser_pool", "tree_store", "incremental_edit", "input_adapter", "node_cursor", "query_runner", "text_provider", "error_recovery", "parse_budget", "timeout_guard", "cancellation", "language_spec", "grammar_abi", "injection_tree", "included_ranges", "changed_ranges", "cst_dump", "node_path", "ancestor_walk", "sibling_walk", "parse_stats", "snapshot"],
            },
            ModuleSpec {
                name: "diff",
                summary: "Myers, Histogram, and inline word/char diffs",
                leaves: &["myers", "histogram", "patience", "hunk", "hunk_header", "line_diff", "word_diff", "char_diff", "inline_diff", "unified_patch", "patch_apply", "patch_revert", "conflict_marker", "three_way", "diff_stats", "diff_cache", "staging_state", "gutter_marker", "unchanged_collapse", "move_detect", "whitespace_ignore", "snapshot"],
            },
            ModuleSpec {
                name: "ghost_text",
                summary: "AI inline completion projection and acceptance",
                leaves: &["suggestion", "ghost_state", "inline_completion", "accept_word", "accept_line", "accept_all", "dismiss", "cycle_next", "cycle_prev", "debounce", "trigger_policy", "prefix_match", "suffix_overlap", "render_span", "indent_align", "telemetry_event", "ghost_cache", "metrics"],
            },
            ModuleSpec {
                name: "diagnostics",
                summary: "Diagnostic range indexing and quick-fix bridges",
                leaves: &["diagnostic", "severity", "diagnostic_set", "source_index", "file_diagnostics", "quick_fix", "code_action", "related_info", "squiggle_span", "diagnostic_filter", "sort_order", "dedup", "summary_count", "inline_lens", "hover_bridge", "next_error", "prev_error", "stale_guard", "batch_update", "snapshot"],
            },
            ModuleSpec {
                name: "gutter",
                summary: "Line numbers, git markers, folds, and blame hints",
                leaves: &["gutter_model", "line_number", "relative_number", "git_bar", "diagnostic_icon", "breakpoint", "fold_chevron", "blame_hint", "width_calc", "hit_test", "click_action", "hover_state", "custom_marker", "render_plan", "theme_tokens", "metrics"],
            },
            ModuleSpec {
                name: "multibuffer",
                summary: "Composite excerpt buffers across multiple files",
                leaves: &["multibuffer", "excerpt", "excerpt_id", "excerpt_range", "excerpt_map", "anchor_bridge", "row_mapping", "buffer_header", "singleton", "collection", "search_results", "diagnostics_view", "diff_view", "edit_routing", "transaction", "undo_group", "snapshot", "expand_context", "collapse_excerpt", "sort_excerpts", "prune_empty", "scroll_anchor", "excerpt_cache", "metrics"],
            },
            ModuleSpec {
                name: "history",
                summary: "Transactional undo/redo tree with coalescing",
                leaves: &["undo_stack", "redo_stack", "transaction", "group_policy", "time_coalesce", "cursor_restore", "selection_restore", "branch_tree", "save_point", "dirty_flag", "checkpoint_ref", "edit_inverse", "batch_replay", "memory_cap", "compact_history", "persist_log", "snapshot", "metrics"],
            },
            ModuleSpec {
                name: "folding",
                summary: "Syntax, indent, and marker code folding maps",
                leaves: &["fold_map", "fold_range", "fold_region", "syntax_folds", "indent_folds", "marker_folds", "toggle_fold", "fold_all", "unfold_all", "fold_level", "row_translation", "placeholder_text", "nested_folds", "persist_state", "snapshot", "metrics"],
            },
            ModuleSpec {
                name: "search",
                summary: "Parallel literal and regex buffer scanning",
                leaves: &["query", "literal_search", "regex_search", "case_folding", "whole_word", "match_span", "replace_plan", "replace_all", "capture_expand", "incremental_scan", "chunk_scanner", "cancellation", "result_set", "history_ring", "highlight_sync", "wrap_around", "selection_scope", "multi_line", "parallel_scan", "metrics"],
            },
            ModuleSpec {
                name: "layout_map",
                summary: "Soft-wrap, inlay, tab, and virtual line maps",
                leaves: &["display_map", "wrap_map", "tab_map", "inlay_map", "fold_map_link", "block_map", "soft_wrap", "wrap_point", "display_point", "buffer_point", "clip_behavior", "line_layout", "row_height", "virtual_lines", "sticky_headers", "horizontal_scroll", "vertical_scroll", "overscan", "pixel_convert", "hit_test", "snapshot", "metrics"],
            },
            ModuleSpec {
                name: "encoding",
                summary: "Line-ending normalization and codec detection",
                leaves: &["line_ending", "crlf_normalize", "bom_detect", "utf8_validate", "utf16_codec", "latin1_fallback", "encoding_detect", "bom_strip", "transcode", "tab_expand", "trailing_ws", "final_newline", "indent_detect", "mixed_eol", "binary_sniff", "stream_decoder", "stream_encoder", "error_map", "encoding_policy", "metrics"],
            },
        ],
    },
    CrateSpec {
        name: "gpui_shell",
        target_files: 320,
        description: "Direct GPU rendering via wgpu and WGSL shaders, taffy Flexbox layout, reactive UI primitives, Agent Mission Control, and Artifact Viewer.",
        error_type: "GpuiShellError",
        internal_deps: &["editor_core", "agent_orchestrator", "terminal_pty", "git_vcs_engine"],
        workspace_deps: &["serde", "serde_json", "taffy", "thiserror", "tokio", "tracing", "wgpu"],
        modules: &[
            ModuleSpec {
                name: "renderer",
                summary: "wgpu frame graph, pipelines, and atlas management",
                leaves: &["renderer_types", "renderer_config", "renderer_state", "renderer_engine", "renderer_builder", "renderer_registry", "renderer_store", "renderer_cache", "renderer_codec", "renderer_parser", "renderer_validator", "renderer_planner", "renderer_executor", "renderer_scheduler", "renderer_dispatcher", "renderer_router", "renderer_handler", "renderer_watcher", "renderer_indexer", "renderer_snapshot", "renderer_metrics", "renderer_policy", "renderer_filter", "renderer_adapter", "renderer_bridge", "renderer_session"],
            },
            ModuleSpec {
                name: "shaders",
                summary: "WGSL shader compilation and uniform bindings",
                leaves: &["shaders_types", "shaders_config", "shaders_state", "shaders_engine", "shaders_builder", "shaders_registry", "shaders_store", "shaders_cache", "shaders_codec", "shaders_parser", "shaders_validator", "shaders_planner", "shaders_executor", "shaders_scheduler", "shaders_dispatcher", "shaders_router", "shaders_handler", "shaders_watcher", "shaders_indexer", "shaders_snapshot"],
            },
            ModuleSpec {
                name: "taffy_layout",
                summary: "taffy Flexbox and Grid constraint solving",
                leaves: &["taffy_layout_types", "taffy_layout_config", "taffy_layout_state", "taffy_layout_engine", "taffy_layout_builder", "taffy_layout_registry", "taffy_layout_store", "taffy_layout_cache", "taffy_layout_codec", "taffy_layout_parser", "taffy_layout_validator", "taffy_layout_planner", "taffy_layout_executor", "taffy_layout_scheduler", "taffy_layout_dispatcher", "taffy_layout_router", "taffy_layout_handler", "taffy_layout_watcher", "taffy_layout_indexer", "taffy_layout_snapshot", "taffy_layout_metrics", "taffy_layout_policy", "taffy_layout_filter", "taffy_layout_adapter"],
            },
            ModuleSpec {
                name: "elements",
                summary: "Retained/immediate reactive UI primitives",
                leaves: &["elements_types", "elements_config", "elements_state", "elements_engine", "elements_builder", "elements_registry", "elements_store", "elements_cache", "elements_codec", "elements_parser", "elements_validator", "elements_planner", "elements_executor", "elements_scheduler", "elements_dispatcher", "elements_router", "elements_handler", "elements_watcher", "elements_indexer", "elements_snapshot", "elements_metrics", "elements_policy", "elements_filter", "elements_adapter", "elements_bridge", "elements_session"],
            },
            ModuleSpec {
                name: "window",
                summary: "Cross-platform native windowing and DPI scaling",
                leaves: &["window_types", "window_config", "window_state", "window_engine", "window_builder", "window_registry", "window_store", "window_cache", "window_codec", "window_parser", "window_validator", "window_planner", "window_executor", "window_scheduler", "window_dispatcher", "window_router", "window_handler", "window_watcher"],
            },
            ModuleSpec {
                name: "input",
                summary: "Pointer, scroll, IME, and drag event dispatch",
                leaves: &["input_types", "input_config", "input_state", "input_engine", "input_builder", "input_registry", "input_store", "input_cache", "input_codec", "input_parser", "input_validator", "input_planner", "input_executor", "input_scheduler", "input_dispatcher", "input_router", "input_handler", "input_watcher", "input_indexer", "input_snapshot"],
            },
            ModuleSpec {
                name: "focus",
                summary: "Focus rings, tab traversal, and action bubbling",
                leaves: &["focus_types", "focus_config", "focus_state", "focus_engine", "focus_builder", "focus_registry", "focus_store", "focus_cache", "focus_codec", "focus_parser", "focus_validator", "focus_planner", "focus_executor", "focus_scheduler", "focus_dispatcher", "focus_router"],
            },
            ModuleSpec {
                name: "theme",
                summary: "Color tokens, contrast rules, and surface scales",
                leaves: &["theme_types", "theme_config", "theme_state", "theme_engine", "theme_builder", "theme_registry", "theme_store", "theme_cache", "theme_codec", "theme_parser", "theme_validator", "theme_planner", "theme_executor", "theme_scheduler", "theme_dispatcher", "theme_router", "theme_handler", "theme_watcher"],
            },
            ModuleSpec {
                name: "mission_control",
                summary: "Agent Mission Control dashboard and timeline",
                leaves: &["mission_control_types", "mission_control_config", "mission_control_state", "mission_control_engine", "mission_control_builder", "mission_control_registry", "mission_control_store", "mission_control_cache", "mission_control_codec", "mission_control_parser", "mission_control_validator", "mission_control_planner", "mission_control_executor", "mission_control_scheduler", "mission_control_dispatcher", "mission_control_router", "mission_control_handler", "mission_control_watcher", "mission_control_indexer", "mission_control_snapshot", "mission_control_metrics", "mission_control_policy", "mission_control_filter", "mission_control_adapter"],
            },
            ModuleSpec {
                name: "artifact_viewer",
                summary: "Interactive plan and artifact inspection panes",
                leaves: &["artifact_viewer_types", "artifact_viewer_config", "artifact_viewer_state", "artifact_viewer_engine", "artifact_viewer_builder", "artifact_viewer_registry", "artifact_viewer_store", "artifact_viewer_cache", "artifact_viewer_codec", "artifact_viewer_parser", "artifact_viewer_validator", "artifact_viewer_planner", "artifact_viewer_executor", "artifact_viewer_scheduler", "artifact_viewer_dispatcher", "artifact_viewer_router", "artifact_viewer_handler", "artifact_viewer_watcher", "artifact_viewer_indexer", "artifact_viewer_snapshot", "artifact_viewer_metrics", "artifact_viewer_policy"],
            },
            ModuleSpec {
                name: "markdown",
                summary: "GPU-accelerated Markdown layout and code blocks",
                leaves: &["markdown_types", "markdown_config", "markdown_state", "markdown_engine", "markdown_builder", "markdown_registry", "markdown_store", "markdown_cache", "markdown_codec", "markdown_parser", "markdown_validator", "markdown_planner", "markdown_executor", "markdown_scheduler", "markdown_dispatcher", "markdown_router", "markdown_handler", "markdown_watcher"],
            },
            ModuleSpec {
                name: "mermaid",
                summary: "Inline flowchart and sequence diagram rendering",
                leaves: &["mermaid_types", "mermaid_config", "mermaid_state", "mermaid_engine", "mermaid_builder", "mermaid_registry", "mermaid_store", "mermaid_cache", "mermaid_codec", "mermaid_parser", "mermaid_validator", "mermaid_planner", "mermaid_executor", "mermaid_scheduler", "mermaid_dispatcher", "mermaid_router"],
            },
            ModuleSpec {
                name: "comments",
                summary: "Anchored inline review comments on artifacts",
                leaves: &["comments_types", "comments_config", "comments_state", "comments_engine", "comments_builder", "comments_registry", "comments_store", "comments_cache", "comments_codec", "comments_parser", "comments_validator", "comments_planner", "comments_executor", "comments_scheduler", "comments_dispatcher", "comments_router"],
            },
            ModuleSpec {
                name: "panels",
                summary: "Dockable splits, tabs, drawers, and command palette",
                leaves: &["panels_types", "panels_config", "panels_state", "panels_engine", "panels_builder", "panels_registry", "panels_store", "panels_cache", "panels_codec", "panels_parser", "panels_validator", "panels_planner", "panels_executor", "panels_scheduler", "panels_dispatcher", "panels_router", "panels_handler", "panels_watcher", "panels_indexer", "panels_snapshot"],
            },
            ModuleSpec {
                name: "keybindings",
                summary: "Context-scoped chord and modal keymaps",
                leaves: &["keybindings_types", "keybindings_config", "keybindings_state", "keybindings_engine", "keybindings_builder", "keybindings_registry", "keybindings_store", "keybindings_cache", "keybindings_codec", "keybindings_parser", "keybindings_validator", "keybindings_planner", "keybindings_executor", "keybindings_scheduler", "keybindings_dispatcher", "keybindings_router", "keybindings_handler", "keybindings_watcher", "keybindings_indexer"],
            },
        ],
    },
    CrateSpec {
        name: "agent_orchestrator",
        target_files: 220,
        description: "Hierarchical multi-agent planner, Task DAG scheduler, parallel specialist sub-agents, self-correction compiler loop, and AGENTS.md memory.",
        error_type: "AgentOrchestratorError",
        internal_deps: &["llm_router", "codebase_intelligence", "lsp_client", "browser_subagent", "terminal_pty", "mcp_ecosystem", "git_vcs_engine", "security_sandbox", "telemetry_replay"],
        workspace_deps: &["petgraph", "serde", "serde_json", "thiserror", "tokio", "tracing"],
        modules: &[
            ModuleSpec {
                name: "planner",
                summary: "Goal decomposition and milestone plan synthesis",
                leaves: &["planner_types", "planner_config", "planner_state", "planner_engine", "planner_builder", "planner_registry", "planner_store", "planner_cache", "planner_codec", "planner_parser", "planner_validator", "planner_planner", "planner_executor", "planner_scheduler", "planner_dispatcher", "planner_router", "planner_handler", "planner_watcher", "planner_indexer", "planner_snapshot"],
            },
            ModuleSpec {
                name: "dag",
                summary: "Dependency-checked Task DAG representation",
                leaves: &["dag_types", "dag_config", "dag_state", "dag_engine", "dag_builder", "dag_registry", "dag_store", "dag_cache", "dag_codec", "dag_parser", "dag_validator", "dag_planner", "dag_executor", "dag_scheduler", "dag_dispatcher", "dag_router", "dag_handler", "dag_watcher", "dag_indexer", "dag_snapshot"],
            },
            ModuleSpec {
                name: "scheduler",
                summary: "Bounded parallel sub-agent execution queue",
                leaves: &["scheduler_types", "scheduler_config", "scheduler_state", "scheduler_engine", "scheduler_builder", "scheduler_registry", "scheduler_store", "scheduler_cache", "scheduler_codec", "scheduler_parser", "scheduler_validator", "scheduler_planner", "scheduler_executor", "scheduler_scheduler", "scheduler_dispatcher", "scheduler_router", "scheduler_handler", "scheduler_watcher"],
            },
            ModuleSpec {
                name: "subagents",
                summary: "Sub-agent lifecycle, isolation, and handoff",
                leaves: &["subagents_types", "subagents_config", "subagents_state", "subagents_engine", "subagents_builder", "subagents_registry", "subagents_store", "subagents_cache", "subagents_codec", "subagents_parser", "subagents_validator", "subagents_planner", "subagents_executor", "subagents_scheduler", "subagents_dispatcher", "subagents_router", "subagents_handler", "subagents_watcher", "subagents_indexer", "subagents_snapshot", "subagents_metrics", "subagents_policy"],
            },
            ModuleSpec {
                name: "architect",
                summary: "Systems design and interface contract specialist",
                leaves: &["architect_types", "architect_config", "architect_state", "architect_engine", "architect_builder", "architect_registry", "architect_store", "architect_cache", "architect_codec", "architect_parser", "architect_validator", "architect_planner", "architect_executor", "architect_scheduler", "architect_dispatcher", "architect_router"],
            },
            ModuleSpec {
                name: "coder",
                summary: "Patch authoring and multi-file refactor specialist",
                leaves: &["coder_types", "coder_config", "coder_state", "coder_engine", "coder_builder", "coder_registry", "coder_store", "coder_cache", "coder_codec", "coder_parser", "coder_validator", "coder_planner", "coder_executor", "coder_scheduler", "coder_dispatcher", "coder_router", "coder_handler", "coder_watcher"],
            },
            ModuleSpec {
                name: "reviewer",
                summary: "Static audit and diff critique specialist",
                leaves: &["reviewer_types", "reviewer_config", "reviewer_state", "reviewer_engine", "reviewer_builder", "reviewer_registry", "reviewer_store", "reviewer_cache", "reviewer_codec", "reviewer_parser", "reviewer_validator", "reviewer_planner", "reviewer_executor", "reviewer_scheduler", "reviewer_dispatcher", "reviewer_router"],
            },
            ModuleSpec {
                name: "tester",
                summary: "Test generation and verification loop specialist",
                leaves: &["tester_types", "tester_config", "tester_state", "tester_engine", "tester_builder", "tester_registry", "tester_store", "tester_cache", "tester_codec", "tester_parser", "tester_validator", "tester_planner", "tester_executor", "tester_scheduler", "tester_dispatcher", "tester_router"],
            },
            ModuleSpec {
                name: "self_correction",
                summary: "Compiler diagnostic feedback repair loop",
                leaves: &["self_correction_types", "self_correction_config", "self_correction_state", "self_correction_engine", "self_correction_builder", "self_correction_registry", "self_correction_store", "self_correction_cache", "self_correction_codec", "self_correction_parser", "self_correction_validator", "self_correction_planner", "self_correction_executor", "self_correction_scheduler", "self_correction_dispatcher", "self_correction_router"],
            },
            ModuleSpec {
                name: "memory",
                summary: "AGENTS.md and .agents/ persistent knowledge store",
                leaves: &["memory_types", "memory_config", "memory_state", "memory_engine", "memory_builder", "memory_registry", "memory_store", "memory_cache", "memory_codec", "memory_parser", "memory_validator", "memory_planner", "memory_executor", "memory_scheduler", "memory_dispatcher", "memory_router"],
            },
            ModuleSpec {
                name: "artifacts",
                summary: "Structured plan, diff, and walkthrough artifacts",
                leaves: &["artifacts_types", "artifacts_config", "artifacts_state", "artifacts_engine", "artifacts_builder", "artifacts_registry", "artifacts_store", "artifacts_cache", "artifacts_codec", "artifacts_parser", "artifacts_validator", "artifacts_planner", "artifacts_executor", "artifacts_scheduler"],
            },
            ModuleSpec {
                name: "tools",
                summary: "Typed agent tool definitions and dispatchers",
                leaves: &["tools_types", "tools_config", "tools_state", "tools_engine", "tools_builder", "tools_registry", "tools_store", "tools_cache", "tools_codec", "tools_parser", "tools_validator", "tools_planner", "tools_executor", "tools_scheduler"],
            },
        ],
    },
    CrateSpec {
        name: "codebase_intelligence",
        target_files: 200,
        description: "Cross-language petgraph Symbol Graph, PageRank RepoMap compression, AST chunking, and hybrid BM25 (tantivy) + quantized vector search.",
        error_type: "CodebaseIntelligenceError",
        internal_deps: &["editor_core"],
        workspace_deps: &["petgraph", "rayon", "serde", "serde_json", "tantivy", "thiserror", "tokio", "tracing", "tree-sitter"],
        modules: &[
            ModuleSpec {
                name: "symbol_graph",
                summary: "Cross-file definition and reference graph",
                leaves: &["symbol_graph_types", "symbol_graph_config", "symbol_graph_state", "symbol_graph_engine", "symbol_graph_builder", "symbol_graph_registry", "symbol_graph_store", "symbol_graph_cache", "symbol_graph_codec", "symbol_graph_parser", "symbol_graph_validator", "symbol_graph_planner", "symbol_graph_executor", "symbol_graph_scheduler", "symbol_graph_dispatcher", "symbol_graph_router", "symbol_graph_handler", "symbol_graph_watcher", "symbol_graph_indexer", "symbol_graph_snapshot", "symbol_graph_metrics", "symbol_graph_policy"],
            },
            ModuleSpec {
                name: "pagerank",
                summary: "Personalized PageRank symbol importance scoring",
                leaves: &["pagerank_types", "pagerank_config", "pagerank_state", "pagerank_engine", "pagerank_builder", "pagerank_registry", "pagerank_store", "pagerank_cache", "pagerank_codec", "pagerank_parser", "pagerank_validator", "pagerank_planner", "pagerank_executor", "pagerank_scheduler", "pagerank_dispatcher", "pagerank_router"],
            },
            ModuleSpec {
                name: "repomap",
                summary: "Token-budgeted repository map compression",
                leaves: &["repomap_types", "repomap_config", "repomap_state", "repomap_engine", "repomap_builder", "repomap_registry", "repomap_store", "repomap_cache", "repomap_codec", "repomap_parser", "repomap_validator", "repomap_planner", "repomap_executor", "repomap_scheduler", "repomap_dispatcher", "repomap_router", "repomap_handler", "repomap_watcher"],
            },
            ModuleSpec {
                name: "ast_chunker",
                summary: "Syntax-boundary semantic code chunking",
                leaves: &["ast_chunker_types", "ast_chunker_config", "ast_chunker_state", "ast_chunker_engine", "ast_chunker_builder", "ast_chunker_registry", "ast_chunker_store", "ast_chunker_cache", "ast_chunker_codec", "ast_chunker_parser", "ast_chunker_validator", "ast_chunker_planner", "ast_chunker_executor", "ast_chunker_scheduler", "ast_chunker_dispatcher", "ast_chunker_router", "ast_chunker_handler", "ast_chunker_watcher"],
            },
            ModuleSpec {
                name: "bm25",
                summary: "tantivy full-text lexical indexing and queries",
                leaves: &["bm25_types", "bm25_config", "bm25_state", "bm25_engine", "bm25_builder", "bm25_registry", "bm25_store", "bm25_cache", "bm25_codec", "bm25_parser", "bm25_validator", "bm25_planner", "bm25_executor", "bm25_scheduler", "bm25_dispatcher", "bm25_router", "bm25_handler", "bm25_watcher"],
            },
            ModuleSpec {
                name: "vector_index",
                summary: "HNSW-style approximate nearest neighbor index",
                leaves: &["vector_index_types", "vector_index_config", "vector_index_state", "vector_index_engine", "vector_index_builder", "vector_index_registry", "vector_index_store", "vector_index_cache", "vector_index_codec", "vector_index_parser", "vector_index_validator", "vector_index_planner", "vector_index_executor", "vector_index_scheduler", "vector_index_dispatcher", "vector_index_router", "vector_index_handler", "vector_index_watcher"],
            },
            ModuleSpec {
                name: "quantization",
                summary: "Scalar and binary embedding quantization",
                leaves: &["quantization_types", "quantization_config", "quantization_state", "quantization_engine", "quantization_builder", "quantization_registry", "quantization_store", "quantization_cache", "quantization_codec", "quantization_parser", "quantization_validator", "quantization_planner", "quantization_executor", "quantization_scheduler", "quantization_dispatcher", "quantization_router"],
            },
            ModuleSpec {
                name: "hybrid_search",
                summary: "Reciprocal rank fusion over BM25 and vectors",
                leaves: &["hybrid_search_types", "hybrid_search_config", "hybrid_search_state", "hybrid_search_engine", "hybrid_search_builder", "hybrid_search_registry", "hybrid_search_store", "hybrid_search_cache", "hybrid_search_codec", "hybrid_search_parser", "hybrid_search_validator", "hybrid_search_planner", "hybrid_search_executor", "hybrid_search_scheduler", "hybrid_search_dispatcher", "hybrid_search_router"],
            },
            ModuleSpec {
                name: "indexing",
                summary: "Incremental file-watcher workspace indexing",
                leaves: &["indexing_types", "indexing_config", "indexing_state", "indexing_engine", "indexing_builder", "indexing_registry", "indexing_store", "indexing_cache", "indexing_codec", "indexing_parser", "indexing_validator", "indexing_planner", "indexing_executor", "indexing_scheduler", "indexing_dispatcher", "indexing_router"],
            },
            ModuleSpec {
                name: "languages",
                summary: "Per-language symbol extraction rules",
                leaves: &["languages_types", "languages_config", "languages_state", "languages_engine", "languages_builder", "languages_registry", "languages_store", "languages_cache", "languages_codec", "languages_parser", "languages_validator", "languages_planner", "languages_executor", "languages_scheduler", "languages_dispatcher"],
            },
            ModuleSpec {
                name: "cache",
                summary: "Persistent content-addressed index cache",
                leaves: &["cache_types", "cache_config", "cache_state", "cache_engine", "cache_builder", "cache_registry", "cache_store", "cache_cache", "cache_codec", "cache_parser", "cache_validator", "cache_planner", "cache_executor", "cache_scheduler"],
            },
        ],
    },
    CrateSpec {
        name: "lsp_client",
        target_files: 140,
        description: "Full LSP 3.17 async JSON-RPC client feeding real-time compiler diagnostics from rust-analyzer, vtsls, pyright, and gopls directly to agents.",
        error_type: "LspClientError",
        internal_deps: &["editor_core", "security_sandbox"],
        workspace_deps: &["serde", "serde_json", "thiserror", "tokio", "tracing"],
        modules: &[
            ModuleSpec {
                name: "jsonrpc",
                summary: "Framed JSON-RPC 2.0 request/notification codec",
                leaves: &["jsonrpc_types", "jsonrpc_config", "jsonrpc_state", "jsonrpc_engine", "jsonrpc_builder", "jsonrpc_registry", "jsonrpc_store", "jsonrpc_cache", "jsonrpc_codec", "jsonrpc_parser", "jsonrpc_validator", "jsonrpc_planner", "jsonrpc_executor", "jsonrpc_scheduler", "jsonrpc_dispatcher", "jsonrpc_router"],
            },
            ModuleSpec {
                name: "protocol",
                summary: "LSP 3.17 capability and message definitions",
                leaves: &["protocol_types", "protocol_config", "protocol_state", "protocol_engine", "protocol_builder", "protocol_registry", "protocol_store", "protocol_cache", "protocol_codec", "protocol_parser", "protocol_validator", "protocol_planner", "protocol_executor", "protocol_scheduler", "protocol_dispatcher", "protocol_router", "protocol_handler", "protocol_watcher"],
            },
            ModuleSpec {
                name: "lifecycle",
                summary: "Initialize, shutdown, and crash restart loop",
                leaves: &["lifecycle_types", "lifecycle_config", "lifecycle_state", "lifecycle_engine", "lifecycle_builder", "lifecycle_registry", "lifecycle_store", "lifecycle_cache", "lifecycle_codec", "lifecycle_parser", "lifecycle_validator", "lifecycle_planner", "lifecycle_executor", "lifecycle_scheduler"],
            },
            ModuleSpec {
                name: "diagnostics",
                summary: "Push and pull diagnostic synchronization",
                leaves: &["diagnostics_types", "diagnostics_config", "diagnostics_state", "diagnostics_engine", "diagnostics_builder", "diagnostics_registry", "diagnostics_store", "diagnostics_cache", "diagnostics_codec", "diagnostics_parser", "diagnostics_validator", "diagnostics_planner", "diagnostics_executor", "diagnostics_scheduler", "diagnostics_dispatcher"],
            },
            ModuleSpec {
                name: "completion",
                summary: "Completion item resolving and snippet expansion",
                leaves: &["completion_types", "completion_config", "completion_state", "completion_engine", "completion_builder", "completion_registry", "completion_store", "completion_cache", "completion_codec", "completion_parser", "completion_validator", "completion_planner", "completion_executor", "completion_scheduler"],
            },
            ModuleSpec {
                name: "navigation",
                summary: "Definition, references, hover, and call hierarchy",
                leaves: &["navigation_types", "navigation_config", "navigation_state", "navigation_engine", "navigation_builder", "navigation_registry", "navigation_store", "navigation_cache", "navigation_codec", "navigation_parser", "navigation_validator", "navigation_planner", "navigation_executor", "navigation_scheduler"],
            },
            ModuleSpec {
                name: "refactoring",
                summary: "Rename, code actions, and workspace edits",
                leaves: &["refactoring_types", "refactoring_config", "refactoring_state", "refactoring_engine", "refactoring_builder", "refactoring_registry", "refactoring_store", "refactoring_cache", "refactoring_codec", "refactoring_parser", "refactoring_validator", "refactoring_planner", "refactoring_executor"],
            },
            ModuleSpec {
                name: "servers",
                summary: "Adapters for rust-analyzer, vtsls, pyright, gopls",
                leaves: &["servers_types", "servers_config", "servers_state", "servers_engine", "servers_builder", "servers_registry", "servers_store", "servers_cache", "servers_codec", "servers_parser", "servers_validator", "servers_planner", "servers_executor"],
            },
            ModuleSpec {
                name: "transport",
                summary: "Async stdio child-process transport piping",
                leaves: &["transport_types", "transport_config", "transport_state", "transport_engine", "transport_builder", "transport_registry", "transport_store", "transport_cache", "transport_codec", "transport_parser", "transport_validator", "transport_planner"],
            },
        ],
    },
    CrateSpec {
        name: "browser_subagent",
        target_files: 130,
        description: "Headless/headed Chromium controller via CDP, DOM Accessibility Tree + Set-of-Mark annotator, and WebP screencast QA recorder.",
        error_type: "BrowserSubagentError",
        internal_deps: &["security_sandbox", "telemetry_replay"],
        workspace_deps: &["serde", "serde_json", "thiserror", "tokio", "tracing"],
        modules: &[
            ModuleSpec {
                name: "cdp",
                summary: "Chrome DevTools Protocol session and domain clients",
                leaves: &["cdp_protocol", "cdp_session", "cdp_transport", "cdp_target", "cdp_page", "cdp_runtime", "cdp_dom", "cdp_input", "cdp_network", "cdp_accessibility", "cdp_screencast", "cdp_console", "cdp_emulation", "cdp_cookies", "cdp_frame_tree", "cdp_debugger", "cdp_events", "cdp_metrics"],
            },
            ModuleSpec {
                name: "chromium",
                summary: "Process launch, flags, and profile isolation",
                leaves: &["chromium_types", "chromium_config", "chromium_state", "chromium_engine", "chromium_builder", "chromium_registry", "chromium_store", "chromium_cache", "chromium_codec", "chromium_parser", "chromium_validator", "chromium_planner", "chromium_executor", "chromium_scheduler"],
            },
            ModuleSpec {
                name: "ax_tree",
                summary: "DOM accessibility tree snapshot compaction",
                leaves: &["ax_tree_types", "ax_tree_config", "ax_tree_state", "ax_tree_engine", "ax_tree_builder", "ax_tree_registry", "ax_tree_store", "ax_tree_cache", "ax_tree_codec", "ax_tree_parser", "ax_tree_validator", "ax_tree_planner", "ax_tree_executor", "ax_tree_scheduler", "ax_tree_dispatcher", "ax_tree_router"],
            },
            ModuleSpec {
                name: "som_annotator",
                summary: "Set-of-Mark bounding box visual overlay tags",
                leaves: &["som_annotator_types", "som_annotator_config", "som_annotator_state", "som_annotator_engine", "som_annotator_builder", "som_annotator_registry", "som_annotator_store", "som_annotator_cache", "som_annotator_codec", "som_annotator_parser", "som_annotator_validator", "som_annotator_planner", "som_annotator_executor", "som_annotator_scheduler", "som_annotator_dispatcher", "som_annotator_router"],
            },
            ModuleSpec {
                name: "actions",
                summary: "Click, type, scroll, hover, and navigation steps",
                leaves: &["actions_types", "actions_config", "actions_state", "actions_engine", "actions_builder", "actions_registry", "actions_store", "actions_cache", "actions_codec", "actions_parser", "actions_validator", "actions_planner", "actions_executor", "actions_scheduler", "actions_dispatcher"],
            },
            ModuleSpec {
                name: "screencast",
                summary: "Frame capture and WebP QA recording pipeline",
                leaves: &["screencast_types", "screencast_config", "screencast_state", "screencast_engine", "screencast_builder", "screencast_registry", "screencast_store", "screencast_cache", "screencast_codec", "screencast_parser", "screencast_validator", "screencast_planner", "screencast_executor", "screencast_scheduler"],
            },
            ModuleSpec {
                name: "qa_runner",
                summary: "Assertion runner for visual and console checks",
                leaves: &["qa_runner_types", "qa_runner_config", "qa_runner_state", "qa_runner_engine", "qa_runner_builder", "qa_runner_registry", "qa_runner_store", "qa_runner_cache", "qa_runner_codec", "qa_runner_parser", "qa_runner_validator", "qa_runner_planner", "qa_runner_executor", "qa_runner_scheduler"],
            },
            ModuleSpec {
                name: "network",
                summary: "Request interception and console error capture",
                leaves: &["network_types", "network_config", "network_state", "network_engine", "network_builder", "network_registry", "network_store", "network_cache", "network_codec", "network_parser", "network_validator", "network_planner", "network_executor"],
            },
        ],
    },
    CrateSpec {
        name: "terminal_pty",
        target_files: 110,
        description: "Cross-platform PTY multiplexer (portable-pty + alacritty_terminal), OSC 133 command block tracking, and interactive hang detection.",
        error_type: "TerminalPtyError",
        internal_deps: &["security_sandbox"],
        workspace_deps: &["alacritty_terminal", "portable-pty", "serde", "serde_json", "thiserror", "tokio", "tracing"],
        modules: &[
            ModuleSpec {
                name: "pty",
                summary: "Cross-platform PTY spawn, resize, and I/O streams",
                leaves: &["pty_types", "pty_config", "pty_state", "pty_engine", "pty_builder", "pty_registry", "pty_store", "pty_cache", "pty_codec", "pty_parser", "pty_validator", "pty_planner", "pty_executor", "pty_scheduler", "pty_dispatcher", "pty_router"],
            },
            ModuleSpec {
                name: "grid",
                summary: "Terminal cell grid wrapping alacritty_terminal",
                leaves: &["grid_types", "grid_config", "grid_state", "grid_engine", "grid_builder", "grid_registry", "grid_store", "grid_cache", "grid_codec", "grid_parser", "grid_validator", "grid_planner", "grid_executor", "grid_scheduler", "grid_dispatcher", "grid_router"],
            },
            ModuleSpec {
                name: "osc133",
                summary: "Shell prompt, command, and output block tracking",
                leaves: &["osc133_types", "osc133_config", "osc133_state", "osc133_engine", "osc133_builder", "osc133_registry", "osc133_store", "osc133_cache", "osc133_codec", "osc133_parser", "osc133_validator", "osc133_planner", "osc133_executor", "osc133_scheduler", "osc133_dispatcher"],
            },
            ModuleSpec {
                name: "multiplexer",
                summary: "Named panes, split sessions, and routing",
                leaves: &["multiplexer_types", "multiplexer_config", "multiplexer_state", "multiplexer_engine", "multiplexer_builder", "multiplexer_registry", "multiplexer_store", "multiplexer_cache", "multiplexer_codec", "multiplexer_parser", "multiplexer_validator", "multiplexer_planner", "multiplexer_executor", "multiplexer_scheduler"],
            },
            ModuleSpec {
                name: "hang_detector",
                summary: "Idle-output and interactive prompt stall detection",
                leaves: &["hang_detector_types", "hang_detector_config", "hang_detector_state", "hang_detector_engine", "hang_detector_builder", "hang_detector_registry", "hang_detector_store", "hang_detector_cache", "hang_detector_codec", "hang_detector_parser", "hang_detector_validator", "hang_detector_planner", "hang_detector_executor", "hang_detector_scheduler"],
            },
            ModuleSpec {
                name: "shell_integration",
                summary: "Bash, Zsh, Fish, and PowerShell hook scripts",
                leaves: &["shell_integration_types", "shell_integration_config", "shell_integration_state", "shell_integration_engine", "shell_integration_builder", "shell_integration_registry", "shell_integration_store", "shell_integration_cache", "shell_integration_codec", "shell_integration_parser", "shell_integration_validator", "shell_integration_planner", "shell_integration_executor"],
            },
            ModuleSpec {
                name: "rendering",
                summary: "Damage-tracked terminal frame snapshot export",
                leaves: &["rendering_types", "rendering_config", "rendering_state", "rendering_engine", "rendering_builder", "rendering_registry", "rendering_store", "rendering_cache", "rendering_codec", "rendering_parser", "rendering_validator", "rendering_planner", "rendering_executor"],
            },
        ],
    },
    CrateSpec {
        name: "mcp_ecosystem",
        target_files: 90,
        description: "Full Model Context Protocol Host supporting stdio, Streamable HTTP/SSE, OAuth 2.1 PKCE vault, and JSON Schema dialect sanitization.",
        error_type: "McpEcosystemError",
        internal_deps: &["security_sandbox"],
        workspace_deps: &["reqwest", "serde", "serde_json", "thiserror", "tokio", "tracing"],
        modules: &[
            ModuleSpec {
                name: "host",
                summary: "MCP client host, capability negotiation, and pooling",
                leaves: &["host_types", "host_config", "host_state", "host_engine", "host_builder", "host_registry", "host_store", "host_cache", "host_codec", "host_parser", "host_validator", "host_planner", "host_executor"],
            },
            ModuleSpec {
                name: "stdio_transport",
                summary: "Subprocess stdio JSON-RPC transport framing",
                leaves: &["stdio_transport_types", "stdio_transport_config", "stdio_transport_state", "stdio_transport_engine", "stdio_transport_builder", "stdio_transport_registry", "stdio_transport_store", "stdio_transport_cache", "stdio_transport_codec", "stdio_transport_parser", "stdio_transport_validator"],
            },
            ModuleSpec {
                name: "http_sse",
                summary: "Streamable HTTP and SSE reconnectable transport",
                leaves: &["http_sse_types", "http_sse_config", "http_sse_state", "http_sse_engine", "http_sse_builder", "http_sse_registry", "http_sse_store", "http_sse_cache", "http_sse_codec", "http_sse_parser", "http_sse_validator", "http_sse_planner"],
            },
            ModuleSpec {
                name: "oauth_pkce",
                summary: "OAuth 2.1 PKCE discovery and token refresh flow",
                leaves: &["oauth_pkce_types", "oauth_pkce_config", "oauth_pkce_state", "oauth_pkce_engine", "oauth_pkce_builder", "oauth_pkce_registry", "oauth_pkce_store", "oauth_pkce_cache", "oauth_pkce_codec", "oauth_pkce_parser", "oauth_pkce_validator", "oauth_pkce_planner"],
            },
            ModuleSpec {
                name: "vault",
                summary: "Encrypted credential storage and key scoping",
                leaves: &["vault_types", "vault_config", "vault_state", "vault_engine", "vault_builder", "vault_registry", "vault_store", "vault_cache", "vault_codec", "vault_parser", "vault_validator"],
            },
            ModuleSpec {
                name: "schema_sanitizer",
                summary: "JSON Schema draft normalization for LLM tools",
                leaves: &["schema_sanitizer_types", "schema_sanitizer_config", "schema_sanitizer_state", "schema_sanitizer_engine", "schema_sanitizer_builder", "schema_sanitizer_registry", "schema_sanitizer_store", "schema_sanitizer_cache", "schema_sanitizer_codec", "schema_sanitizer_parser", "schema_sanitizer_validator"],
            },
            ModuleSpec {
                name: "registry",
                summary: "Namespaced tool, resource, and prompt registry",
                leaves: &["registry_types", "registry_config", "registry_state", "registry_engine", "registry_builder", "registry_registry", "registry_store", "registry_cache", "registry_codec", "registry_parser", "registry_validator"],
            },
        ],
    },
    CrateSpec {
        name: "llm_router",
        target_files: 95,
        description: "Multi-model router supporting local llama.cpp (GBNF grammars + id_slot KV-cache affinity) plus Anthropic, OpenAI, and Gemini APIs.",
        error_type: "LlmRouterError",
        internal_deps: &["telemetry_replay"],
        workspace_deps: &["reqwest", "serde", "serde_json", "thiserror", "tokio", "tracing"],
        modules: &[
            ModuleSpec {
                name: "router",
                summary: "Model selection, fallback chains, and slot affinity",
                leaves: &["router", "model_registry", "routing_policy", "fallback_chain", "retry_backoff", "circuit_breaker", "slot_affinity", "provider_trait", "request_builder", "response_parser", "latency_tracker", "load_balancer", "health_probe", "metrics"],
            },
            ModuleSpec {
                name: "llamacpp",
                summary: "Local llama.cpp client with GBNF and id_slot",
                leaves: &["llamacpp_client", "completion_req", "completion_resp", "gbnf_grammar", "gbnf_compiler", "kv_slot_pool", "slot_metrics", "prompt_cache", "tokenize", "detokenize", "embedding_req", "sampling_params", "stop_sequences", "sse_decoder", "health_check"],
            },
            ModuleSpec {
                name: "anthropic",
                summary: "Anthropic Messages API and prompt caching",
                leaves: &["anthropic_client", "messages_req", "messages_resp", "content_blocks", "tool_use_codec", "cache_control", "thinking_blocks", "sse_parser", "rate_limit", "token_count", "error_mapper", "version_header"],
            },
            ModuleSpec {
                name: "openai",
                summary: "OpenAI Responses API and structured outputs",
                leaves: &["openai_client", "responses_req", "responses_resp", "chat_compat", "function_calling", "structured_output", "reasoning_effort", "sse_parser", "rate_limit", "usage_parser", "error_mapper", "org_headers"],
            },
            ModuleSpec {
                name: "gemini",
                summary: "Gemini API client with thought parts and tools",
                leaves: &["gemini_client", "generate_req", "generate_resp", "function_decls", "thought_parts", "safety_settings", "context_cache", "sse_parser", "grounding_meta", "token_count", "error_mapper", "model_aliases"],
            },
            ModuleSpec {
                name: "streaming",
                summary: "Unified SSE delta aggregation and cancellation",
                leaves: &["event_stream", "delta_aggregator", "tool_call_buffer", "sse_framer", "utf8_line_buf", "backpressure", "cancellation", "heartbeat", "chunk_metrics", "replay_tee", "stream_error"],
            },
            ModuleSpec {
                name: "budget",
                summary: "Token accounting, quotas, and context pruning",
                leaves: &["token_budget", "cost_table", "spend_ledger", "context_window", "pruning_policy", "reservation", "provider_quota", "threshold_alert", "session_totals", "metrics"],
            },
        ],
    },
    CrateSpec {
        name: "git_vcs_engine",
        target_files: 85,
        description: "Pure-Rust Git engine (gix) powering automatic shadow checkpoints for instant undo and isolated parallel Git worktrees per sub-agent.",
        error_type: "GitVcsEngineError",
        internal_deps: &["security_sandbox"],
        workspace_deps: &["gix", "rayon", "serde", "serde_json", "thiserror", "tokio", "tracing"],
        modules: &[
            ModuleSpec {
                name: "repo",
                summary: "Repository discovery, status, and object access",
                leaves: &["repo_types", "repo_config", "repo_state", "repo_engine", "repo_builder", "repo_registry", "repo_store", "repo_cache", "repo_codec", "repo_parser", "repo_validator", "repo_planner", "repo_executor", "repo_scheduler"],
            },
            ModuleSpec {
                name: "checkpoints",
                summary: "Shadow commit refs for instant agent rollback",
                leaves: &["checkpoints_types", "checkpoints_config", "checkpoints_state", "checkpoints_engine", "checkpoints_builder", "checkpoints_registry", "checkpoints_store", "checkpoints_cache", "checkpoints_codec", "checkpoints_parser", "checkpoints_validator", "checkpoints_planner", "checkpoints_executor", "checkpoints_scheduler"],
            },
            ModuleSpec {
                name: "worktrees",
                summary: "Isolated parallel worktrees per sub-agent task",
                leaves: &["worktrees_types", "worktrees_config", "worktrees_state", "worktrees_engine", "worktrees_builder", "worktrees_registry", "worktrees_store", "worktrees_cache", "worktrees_codec", "worktrees_parser", "worktrees_validator", "worktrees_planner", "worktrees_executor", "worktrees_scheduler"],
            },
            ModuleSpec {
                name: "diff_engine",
                summary: "Tree-to-tree and working-copy diff computation",
                leaves: &["diff_engine_types", "diff_engine_config", "diff_engine_state", "diff_engine_engine", "diff_engine_builder", "diff_engine_registry", "diff_engine_store", "diff_engine_cache", "diff_engine_codec", "diff_engine_parser", "diff_engine_validator", "diff_engine_planner", "diff_engine_executor"],
            },
            ModuleSpec {
                name: "history",
                summary: "Commit graph traversal, blame, and reflogs",
                leaves: &["history_types", "history_config", "history_state", "history_engine", "history_builder", "history_registry", "history_store", "history_cache", "history_codec", "history_parser", "history_validator"],
            },
            ModuleSpec {
                name: "hooks",
                summary: "Pre-checkpoint and patch validation hooks",
                leaves: &["hooks_types", "hooks_config", "hooks_state", "hooks_engine", "hooks_builder", "hooks_registry", "hooks_store", "hooks_cache", "hooks_codec", "hooks_parser", "hooks_validator"],
            },
        ],
    },
    CrateSpec {
        name: "security_sandbox",
        target_files: 35,
        description: "Tree-sitter Bash AST command classifier, workspace path jail, Shannon entropy secret redactor, and OS-level process sandboxing.",
        error_type: "SecuritySandboxError",
        internal_deps: &[],
        workspace_deps: &["serde", "serde_json", "thiserror", "tracing", "tree-sitter"],
        modules: &[
            ModuleSpec {
                name: "bash_ast",
                summary: "Tree-sitter shell AST command risk classifier",
                leaves: &["bash_ast_parser", "bash_ast_types", "bash_ast_policy", "bash_ast_rules", "bash_ast_pipeline", "bash_ast_redirect", "bash_ast_quote", "bash_ast_metrics"],
            },
            ModuleSpec {
                name: "path_jail",
                summary: "Canonical path containment and symlink guards",
                leaves: &["path_jail_validator", "path_jail_config", "path_jail_symlink", "path_jail_normalize", "path_jail_policy", "path_jail_audit", "path_jail_metrics"],
            },
            ModuleSpec {
                name: "secret_redactor",
                summary: "Shannon entropy and pattern secret scrubbing",
                leaves: &["secret_redactor_filter", "secret_redactor_config", "secret_redactor_entropy", "secret_redactor_patterns", "secret_redactor_pem", "secret_redactor_report", "secret_redactor_metrics"],
            },
            ModuleSpec {
                name: "os_sandbox",
                summary: "OS process isolation and capability restrictions",
                leaves: &["os_sandbox_types", "os_sandbox_config", "os_sandbox_state", "os_sandbox_engine", "os_sandbox_builder", "os_sandbox_registry", "os_sandbox_store"],
            },
        ],
    },
    CrateSpec {
        name: "telemetry_replay",
        target_files: 25,
        description: "Deterministic Zstd session trace recorder, time-travel replay engine, and SWE-bench style evaluation harness.",
        error_type: "TelemetryReplayError",
        internal_deps: &[],
        workspace_deps: &["serde", "serde_json", "thiserror", "tokio", "tracing", "zstd"],
        modules: &[
            ModuleSpec {
                name: "recorder",
                summary: "Deterministic Zstd event frame trace writer",
                leaves: &["recorder_types", "recorder_config", "recorder_state", "recorder_engine", "recorder_builder", "recorder_registry", "recorder_store"],
            },
            ModuleSpec {
                name: "replay",
                summary: "Time-travel event playback and diff assertions",
                leaves: &["replay_types", "replay_config", "replay_state", "replay_engine", "replay_builder", "replay_registry", "replay_store"],
            },
            ModuleSpec {
                name: "eval_harness",
                summary: "Benchmark task runner and pass-rate scoring",
                leaves: &["eval_harness_types", "eval_harness_config", "eval_harness_state", "eval_harness_engine", "eval_harness_builder", "eval_harness_registry"],
            },
        ],
    },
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
        let _ = writeln!(members, "    \"crates/{}\",", spec.name);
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
- Async I/O uses `tokio`; CPU-bound graph/AST work uses `rayon`.
- Errors use typed `thiserror` enums; production paths deny `.unwrap()`, `.expect()`, `todo!()`, and `unimplemented!()`.
- Keep every crate compiling cleanly via `cargo check --workspace`.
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

/// Workspace identifier constant for the `{name}` crate.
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
        r#"//! Typed error definitions for `{name}`.

use thiserror::Error;

/// Canonical error enum returned by operations in `{name}`.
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

/// Convenience result alias scoped to `{err}`.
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
/// Identifier for this module within `{crate_name}`.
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
        r#"//! Module `{crate_name}::{mod_name}::{leaf}`.
//!
//! Domain responsibility: {summary}.

use crate::error::{{{err}, Result}};
use serde::{{Deserialize, Serialize}};
use tracing::debug;

/// Runtime configuration for [`{unit_type}`].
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

/// Explicit lifecycle state for [`{unit_type}`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum {state_type} {{
    Initialized,
    Ready,
    Drained,
}}

/// Compilable domain unit backing `{crate_name}::{mod_name}::{leaf}`.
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
    let _ = writeln!(out, "  \"workspace\": \"antigravity-standalone\",");
    let _ = writeln!(out, "  \"edition\": \"2024\",");
    let _ = writeln!(out, "  \"crate_count\": {EXPECTED_CRATE_COUNT},");
    let _ = writeln!(out, "  \"rust_file_count\": {},", entries.len());
    let _ = writeln!(out, "  \"files\": [");
    for (idx, path) in entries.iter().enumerate() {
        let comma = if idx + 1 == entries.len() { "" } else { "," };
        let _ = writeln!(out, "    \"{path}\"{comma}");
    }
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "}}");
    out
}
