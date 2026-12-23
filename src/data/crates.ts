export interface ModuleSpec {
  name: string;
  summary: string;
  leaves: string[];
}

export interface CrateSpec {
  name: string;
  layer: 'Foundation' | 'Intelligence' | 'Runtime' | 'Interface';
  targetFiles: number;
  description: string;
  errorType: string;
  workspaceDeps: string[];
  internalDeps: string[];
  modules: ModuleSpec[];
}

export interface VirtualFileEntry {
  path: string;
  crateName: string;
  moduleName: string | null;
  kind: 'root_manifest' | 'crate_manifest' | 'lib' | 'error' | 'mod' | 'source';
  fileName: string;
}

const SUFFIX_POOL = [
  'types',
  'config',
  'state',
  'engine',
  'builder',
  'registry',
  'store',
  'cache',
  'codec',
  'parser',
  'validator',
  'planner',
  'executor',
  'scheduler',
  'dispatcher',
  'router',
  'handler',
  'watcher',
  'indexer',
  'snapshot',
  'metrics',
  'policy',
  'filter',
  'adapter',
  'bridge',
  'session',
  'protocol',
  'context',
];

const CURATED_LEAVES: Record<string, string[]> = {
  'editor_core::rope': [
    'buffer', 'chunk', 'snapshot', 'rope_metrics', 'cursor_seek', 'byte_offset',
    'utf16_map', 'line_index', 'edit_batch', 'splice', 'slice', 'summary',
    'anchor', 'bias', 'point', 'range', 'utf8_boundary', 'cow_text',
    'rope_iter', 'rope_reader', 'rope_writer', 'compact', 'rope_stats', 'validate',
    'checkpoint', 'rope_view',
  ],
  'editor_core::btree': [
    'node', 'internal_node', 'leaf_node', 'split', 'merge', 'rebalance',
    'cursor', 'seek', 'sum_tree', 'dimension', 'context', 'item',
    'iter', 'edit', 'clone_cow', 'node_pool', 'height', 'prefix_sum',
    'from_iter', 'drain', 'verify', 'metrics',
  ],
  'editor_core::cursor': [
    'cursor', 'cursor_set', 'movement', 'word_boundary', 'line_motion', 'column_memory',
    'multi_cursor', 'merge_cursors', 'sort_cursors', 'add_above', 'add_below', 'next_occurrence',
    'vertical_move', 'soft_wrap_move', 'block_jump', 'bracket_match', 'sticky_col', 'blink_timer',
    'caret_shape', 'caret_snapshot', 'cursor_history', 'cursor_metrics',
  ],
  'editor_core::selection': [
    'selection', 'selection_set', 'range_ops', 'expand_word', 'expand_line', 'expand_syntax',
    'shrink_syntax', 'rectangular', 'block_mode', 'normalize', 'intersect', 'union_merge',
    'subtract', 'anchor_sync', 'clipboard_span', 'invert_direction', 'selection_map', 'metrics',
  ],
  'editor_core::syntax': [
    'highlight', 'highlight_map', 'theme_scope', 'token_stream', 'capture_map', 'injection',
    'language_registry', 'grammar_loader', 'scope_stack', 'semantic_tokens', 'token_merge', 'indent_rules',
    'comment_rules', 'bracket_pairs', 'rainbow_brackets', 'concealment', 'link_detector', 'color_literal',
    'highlight_cache', 'layer_index', 'query_compiler', 'predicate_eval', 'range_query', 'highlight_iter',
    'syntax_metrics', 'snapshot',
  ],
  'editor_core::treesitter': [
    'parser_pool', 'tree_store', 'incremental_edit', 'input_adapter', 'node_cursor', 'query_runner',
    'text_provider', 'error_recovery', 'parse_budget', 'timeout_guard', 'cancellation', 'language_spec',
    'grammar_abi', 'injection_tree', 'included_ranges', 'changed_ranges', 'cst_dump', 'node_path',
    'ancestor_walk', 'sibling_walk', 'parse_stats', 'snapshot',
  ],
  'editor_core::diff': [
    'myers', 'histogram', 'patience', 'hunk', 'hunk_header', 'line_diff',
    'word_diff', 'char_diff', 'inline_diff', 'unified_patch', 'patch_apply', 'patch_revert',
    'conflict_marker', 'three_way', 'diff_stats', 'diff_cache', 'staging_state', 'gutter_marker',
    'unchanged_collapse', 'move_detect', 'whitespace_ignore', 'snapshot',
  ],
  'editor_core::ghost_text': [
    'suggestion', 'ghost_state', 'inline_completion', 'accept_word', 'accept_line', 'accept_all',
    'dismiss', 'cycle_next', 'cycle_prev', 'debounce', 'trigger_policy', 'prefix_match',
    'suffix_overlap', 'render_span', 'indent_align', 'telemetry_event', 'ghost_cache', 'metrics',
  ],
  'editor_core::diagnostics': [
    'diagnostic', 'severity', 'diagnostic_set', 'source_index', 'file_diagnostics', 'quick_fix',
    'code_action', 'related_info', 'squiggle_span', 'diagnostic_filter', 'sort_order', 'dedup',
    'summary_count', 'inline_lens', 'hover_bridge', 'next_error', 'prev_error', 'stale_guard',
    'batch_update', 'snapshot',
  ],
  'editor_core::gutter': [
    'gutter_model', 'line_number', 'relative_number', 'git_bar', 'diagnostic_icon', 'breakpoint',
    'fold_chevron', 'blame_hint', 'width_calc', 'hit_test', 'click_action', 'hover_state',
    'custom_marker', 'render_plan', 'theme_tokens', 'metrics',
  ],
  'editor_core::multibuffer': [
    'multibuffer', 'excerpt', 'excerpt_id', 'excerpt_range', 'excerpt_map', 'anchor_bridge',
    'row_mapping', 'buffer_header', 'singleton', 'collection', 'search_results', 'diagnostics_view',
    'diff_view', 'edit_routing', 'transaction', 'undo_group', 'snapshot', 'expand_context',
    'collapse_excerpt', 'sort_excerpts', 'prune_empty', 'scroll_anchor', 'excerpt_cache', 'metrics',
  ],
  'editor_core::history': [
    'undo_stack', 'redo_stack', 'transaction', 'group_policy', 'time_coalesce', 'cursor_restore',
    'selection_restore', 'branch_tree', 'save_point', 'dirty_flag', 'checkpoint_ref', 'edit_inverse',
    'batch_replay', 'memory_cap', 'compact_history', 'persist_log', 'snapshot', 'metrics',
  ],
  'editor_core::folding': [
    'fold_map', 'fold_range', 'fold_region', 'syntax_folds', 'indent_folds', 'marker_folds',
    'toggle_fold', 'fold_all', 'unfold_all', 'fold_level', 'row_translation', 'placeholder_text',
    'nested_folds', 'persist_state', 'snapshot', 'metrics',
  ],
  'editor_core::search': [
    'query', 'literal_search', 'regex_search', 'case_folding', 'whole_word', 'match_span',
    'replace_plan', 'replace_all', 'capture_expand', 'incremental_scan', 'chunk_scanner', 'cancellation',
    'result_set', 'history_ring', 'highlight_sync', 'wrap_around', 'selection_scope', 'multi_line',
    'parallel_scan', 'metrics',
  ],
  'editor_core::layout_map': [
    'display_map', 'wrap_map', 'tab_map', 'inlay_map', 'fold_map_link', 'block_map',
    'soft_wrap', 'wrap_point', 'display_point', 'buffer_point', 'clip_behavior', 'line_layout',
    'row_height', 'virtual_lines', 'sticky_headers', 'horizontal_scroll', 'vertical_scroll', 'overscan',
    'pixel_convert', 'hit_test', 'snapshot', 'metrics',
  ],
  'editor_core::encoding': [
    'line_ending', 'crlf_normalize', 'bom_detect', 'utf8_validate', 'utf16_codec', 'latin1_fallback',
    'encoding_detect', 'bom_strip', 'transcode', 'tab_expand', 'trailing_ws', 'final_newline',
    'indent_detect', 'mixed_eol', 'binary_sniff', 'stream_decoder', 'stream_encoder', 'error_map',
    'encoding_policy', 'metrics',
  ],
  'llm_router::router': [
    'router', 'model_registry', 'routing_policy', 'fallback_chain', 'retry_backoff', 'circuit_breaker',
    'slot_affinity', 'provider_trait', 'request_builder', 'response_parser', 'latency_tracker', 'load_balancer',
    'health_probe', 'metrics',
  ],
  'llm_router::llamacpp': [
    'llamacpp_client', 'completion_req', 'completion_resp', 'gbnf_grammar', 'gbnf_compiler', 'kv_slot_pool',
    'slot_metrics', 'prompt_cache', 'tokenize', 'detokenize', 'embedding_req', 'sampling_params',
    'stop_sequences', 'sse_decoder', 'health_check',
  ],
  'llm_router::anthropic': [
    'anthropic_client', 'messages_req', 'messages_resp', 'content_blocks', 'tool_use_codec', 'cache_control',
    'thinking_blocks', 'sse_parser', 'rate_limit', 'token_count', 'error_mapper', 'version_header',
  ],
  'llm_router::openai': [
    'openai_client', 'responses_req', 'responses_resp', 'chat_compat', 'function_calling', 'structured_output',
    'reasoning_effort', 'sse_parser', 'rate_limit', 'usage_parser', 'error_mapper', 'org_headers',
  ],
  'llm_router::gemini': [
    'gemini_client', 'generate_req', 'generate_resp', 'function_decls', 'thought_parts', 'safety_settings',
    'context_cache', 'sse_parser', 'grounding_meta', 'token_count', 'error_mapper', 'model_aliases',
  ],
  'llm_router::streaming': [
    'event_stream', 'delta_aggregator', 'tool_call_buffer', 'sse_framer', 'utf8_line_buf', 'backpressure',
    'cancellation', 'heartbeat', 'chunk_metrics', 'replay_tee', 'stream_error',
  ],
  'llm_router::budget': [
    'token_budget', 'cost_table', 'spend_ledger', 'context_window', 'pruning_policy', 'reservation',
    'provider_quota', 'threshold_alert', 'session_totals', 'metrics',
  ],
  'browser_subagent::cdp': [
    'cdp_protocol', 'cdp_session', 'cdp_transport', 'cdp_target', 'cdp_page', 'cdp_runtime',
    'cdp_dom', 'cdp_input', 'cdp_network', 'cdp_accessibility', 'cdp_screencast', 'cdp_console',
    'cdp_emulation', 'cdp_cookies', 'cdp_frame_tree', 'cdp_debugger', 'cdp_events', 'cdp_metrics',
  ],
  'security_sandbox::bash_ast': [
    'bash_ast_parser', 'bash_ast_types', 'bash_ast_policy', 'bash_ast_rules',
    'bash_ast_pipeline', 'bash_ast_redirect', 'bash_ast_quote', 'bash_ast_metrics',
  ],
  'security_sandbox::path_jail': [
    'path_jail_validator', 'path_jail_config', 'path_jail_symlink', 'path_jail_normalize',
    'path_jail_policy', 'path_jail_audit', 'path_jail_metrics',
  ],
  'security_sandbox::secret_redactor': [
    'secret_redactor_filter', 'secret_redactor_config', 'secret_redactor_entropy', 'secret_redactor_patterns',
    'secret_redactor_pem', 'secret_redactor_report', 'secret_redactor_metrics',
  ],
};

function expandLeaves(crateName: string, modName: string, count: number): string[] {
  const key = `${crateName}::${modName}`;
  const curated = CURATED_LEAVES[key];
  if (curated) {
    if (curated.length !== count) {
      throw new Error(`Leaf count mismatch for ${key}: expected ${count}, got ${curated.length}`);
    }
    return curated;
  }
  const result: string[] = [];
  for (let i = 0; i < count; i++) {
    const suffix = SUFFIX_POOL[i % SUFFIX_POOL.length];
    const cycle = Math.floor(i / SUFFIX_POOL.length);
    result.push(cycle === 0 ? `${modName}_${suffix}` : `${modName}_${suffix}_${cycle + 1}`);
  }
  return result;
}

function modSpec(crateName: string, name: string, summary: string, leafCount: number): ModuleSpec {
  return {
    name,
    summary,
    leaves: expandLeaves(crateName, name, leafCount),
  };
}

export const CRATE_SPECS: CrateSpec[] = [
  {
    name: 'editor_core',
    layer: 'Foundation',
    targetFiles: 350,
    description: 'B-Tree Rope buffer, multi-cursor engine, incremental Tree-sitter syntax, inline diffs, ghost text, diagnostics gutter, and MultiBuffer.',
    errorType: 'EditorCoreError',
    workspaceDeps: ['rayon', 'serde', 'serde_json', 'thiserror', 'tracing', 'tree-sitter'],
    internalDeps: [],
    modules: [
      modSpec('editor_core', 'rope', 'Immutable copy-on-write Rope text buffer', 26),
      modSpec('editor_core', 'btree', 'Generic sum-tree B-Tree backing structure', 22),
      modSpec('editor_core', 'cursor', 'Multi-cursor navigation and column affinity', 22),
      modSpec('editor_core', 'selection', 'Syntax-aware and rectangular selection sets', 18),
      modSpec('editor_core', 'syntax', 'Highlight spans, scopes, and semantic token merging', 26),
      modSpec('editor_core', 'treesitter', 'Incremental CST parsing and query pooling', 22),
      modSpec('editor_core', 'diff', 'Myers, Histogram, and inline word/char diffs', 22),
      modSpec('editor_core', 'ghost_text', 'AI inline completion projection and acceptance', 18),
      modSpec('editor_core', 'diagnostics', 'Diagnostic range indexing and quick-fix bridges', 20),
      modSpec('editor_core', 'gutter', 'Line numbers, git markers, folds, and blame hints', 16),
      modSpec('editor_core', 'multibuffer', 'Composite excerpt buffers across multiple files', 24),
      modSpec('editor_core', 'history', 'Transactional undo/redo tree with coalescing', 18),
      modSpec('editor_core', 'folding', 'Syntax, indent, and marker code folding maps', 16),
      modSpec('editor_core', 'search', 'Parallel literal and regex buffer scanning', 20),
      modSpec('editor_core', 'layout_map', 'Soft-wrap, inlay, tab, and virtual line maps', 22),
      modSpec('editor_core', 'encoding', 'Line-ending normalization and codec detection', 20),
    ],
  },
  {
    name: 'gpui_shell',
    layer: 'Interface',
    targetFiles: 320,
    description: 'Direct GPU rendering via wgpu and WGSL shaders, taffy Flexbox layout, reactive UI primitives, Agent Mission Control, and Artifact Viewer.',
    errorType: 'GpuiShellError',
    workspaceDeps: ['serde', 'serde_json', 'taffy', 'thiserror', 'tokio', 'tracing', 'wgpu'],
    internalDeps: ['editor_core', 'agent_orchestrator', 'terminal_pty', 'git_vcs_engine'],
    modules: [
      modSpec('gpui_shell', 'renderer', 'wgpu frame graph, pipelines, and atlas management', 26),
      modSpec('gpui_shell', 'shaders', 'WGSL shader compilation and uniform bindings', 20),
      modSpec('gpui_shell', 'taffy_layout', 'taffy Flexbox and Grid constraint solving', 24),
      modSpec('gpui_shell', 'elements', 'Retained/immediate reactive UI primitives', 26),
      modSpec('gpui_shell', 'window', 'Cross-platform native windowing and DPI scaling', 18),
      modSpec('gpui_shell', 'input', 'Pointer, scroll, IME, and drag event dispatch', 20),
      modSpec('gpui_shell', 'focus', 'Focus rings, tab traversal, and action bubbling', 16),
      modSpec('gpui_shell', 'theme', 'Color tokens, contrast rules, and surface scales', 18),
      modSpec('gpui_shell', 'mission_control', 'Agent Mission Control dashboard and timeline', 24),
      modSpec('gpui_shell', 'artifact_viewer', 'Interactive plan and artifact inspection panes', 22),
      modSpec('gpui_shell', 'markdown', 'GPU-accelerated Markdown layout and code blocks', 18),
      modSpec('gpui_shell', 'mermaid', 'Inline flowchart and sequence diagram rendering', 16),
      modSpec('gpui_shell', 'comments', 'Anchored inline review comments on artifacts', 16),
      modSpec('gpui_shell', 'panels', 'Dockable splits, tabs, drawers, and command palette', 20),
      modSpec('gpui_shell', 'keybindings', 'Context-scoped chord and modal keymaps', 19),
    ],
  },
  {
    name: 'agent_orchestrator',
    layer: 'Runtime',
    targetFiles: 220,
    description: 'Hierarchical multi-agent planner, Task DAG scheduler, parallel specialist sub-agents, self-correction compiler loop, and AGENTS.md memory.',
    errorType: 'AgentOrchestratorError',
    workspaceDeps: ['petgraph', 'serde', 'serde_json', 'thiserror', 'tokio', 'tracing'],
    internalDeps: ['llm_router', 'codebase_intelligence', 'lsp_client', 'browser_subagent', 'terminal_pty', 'mcp_ecosystem', 'git_vcs_engine', 'security_sandbox', 'telemetry_replay'],
    modules: [
      modSpec('agent_orchestrator', 'planner', 'Goal decomposition and milestone plan synthesis', 20),
      modSpec('agent_orchestrator', 'dag', 'Dependency-checked Task DAG representation', 20),
      modSpec('agent_orchestrator', 'scheduler', 'Bounded parallel sub-agent execution queue', 18),
      modSpec('agent_orchestrator', 'subagents', 'Sub-agent lifecycle, isolation, and handoff', 22),
      modSpec('agent_orchestrator', 'architect', 'Systems design and interface contract specialist', 16),
      modSpec('agent_orchestrator', 'coder', 'Patch authoring and multi-file refactor specialist', 18),
      modSpec('agent_orchestrator', 'reviewer', 'Static audit and diff critique specialist', 16),
      modSpec('agent_orchestrator', 'tester', 'Test generation and verification loop specialist', 16),
      modSpec('agent_orchestrator', 'self_correction', 'Compiler diagnostic feedback repair loop', 16),
      modSpec('agent_orchestrator', 'memory', 'AGENTS.md and .agents/ persistent knowledge store', 16),
      modSpec('agent_orchestrator', 'artifacts', 'Structured plan, diff, and walkthrough artifacts', 14),
      modSpec('agent_orchestrator', 'tools', 'Typed agent tool definitions and dispatchers', 14),
    ],
  },
  {
    name: 'codebase_intelligence',
    layer: 'Intelligence',
    targetFiles: 200,
    description: 'Cross-language petgraph Symbol Graph, PageRank RepoMap compression, AST chunking, and hybrid BM25 (tantivy) + quantized vector search.',
    errorType: 'CodebaseIntelligenceError',
    workspaceDeps: ['petgraph', 'rayon', 'serde', 'serde_json', 'tantivy', 'thiserror', 'tokio', 'tracing', 'tree-sitter'],
    internalDeps: ['editor_core'],
    modules: [
      modSpec('codebase_intelligence', 'symbol_graph', 'Cross-file definition and reference graph', 22),
      modSpec('codebase_intelligence', 'pagerank', 'Personalized PageRank symbol importance scoring', 16),
      modSpec('codebase_intelligence', 'repomap', 'Token-budgeted repository map compression', 18),
      modSpec('codebase_intelligence', 'ast_chunker', 'Syntax-boundary semantic code chunking', 18),
      modSpec('codebase_intelligence', 'bm25', 'tantivy full-text lexical indexing and queries', 18),
      modSpec('codebase_intelligence', 'vector_index', 'HNSW-style approximate nearest neighbor index', 18),
      modSpec('codebase_intelligence', 'quantization', 'Scalar and binary embedding quantization', 16),
      modSpec('codebase_intelligence', 'hybrid_search', 'Reciprocal rank fusion over BM25 and vectors', 16),
      modSpec('codebase_intelligence', 'indexing', 'Incremental file-watcher workspace indexing', 16),
      modSpec('codebase_intelligence', 'languages', 'Per-language symbol extraction rules', 15),
      modSpec('codebase_intelligence', 'cache', 'Persistent content-addressed index cache', 14),
    ],
  },
  {
    name: 'lsp_client',
    layer: 'Intelligence',
    targetFiles: 140,
    description: 'Full LSP 3.17 async JSON-RPC client feeding real-time compiler diagnostics from rust-analyzer, vtsls, pyright, and gopls directly to agents.',
    errorType: 'LspClientError',
    workspaceDeps: ['serde', 'serde_json', 'thiserror', 'tokio', 'tracing'],
    internalDeps: ['editor_core', 'security_sandbox'],
    modules: [
      modSpec('lsp_client', 'jsonrpc', 'Framed JSON-RPC 2.0 request/notification codec', 16),
      modSpec('lsp_client', 'protocol', 'LSP 3.17 capability and message definitions', 18),
      modSpec('lsp_client', 'lifecycle', 'Initialize, shutdown, and crash restart loop', 14),
      modSpec('lsp_client', 'diagnostics', 'Push and pull diagnostic synchronization', 15),
      modSpec('lsp_client', 'completion', 'Completion item resolving and snippet expansion', 14),
      modSpec('lsp_client', 'navigation', 'Definition, references, hover, and call hierarchy', 14),
      modSpec('lsp_client', 'refactoring', 'Rename, code actions, and workspace edits', 13),
      modSpec('lsp_client', 'servers', 'Adapters for rust-analyzer, vtsls, pyright, gopls', 13),
      modSpec('lsp_client', 'transport', 'Async stdio child-process transport piping', 12),
    ],
  },
  {
    name: 'browser_subagent',
    layer: 'Runtime',
    targetFiles: 130,
    description: 'Headless/headed Chromium controller via CDP, DOM Accessibility Tree + Set-of-Mark annotator, and WebP screencast QA recorder.',
    errorType: 'BrowserSubagentError',
    workspaceDeps: ['serde', 'serde_json', 'thiserror', 'tokio', 'tracing'],
    internalDeps: ['security_sandbox', 'telemetry_replay'],
    modules: [
      modSpec('browser_subagent', 'cdp', 'Chrome DevTools Protocol session and domain clients', 18),
      modSpec('browser_subagent', 'chromium', 'Process launch, flags, and profile isolation', 14),
      modSpec('browser_subagent', 'ax_tree', 'DOM accessibility tree snapshot compaction', 16),
      modSpec('browser_subagent', 'som_annotator', 'Set-of-Mark bounding box visual overlay tags', 16),
      modSpec('browser_subagent', 'actions', 'Click, type, scroll, hover, and navigation steps', 15),
      modSpec('browser_subagent', 'screencast', 'Frame capture and WebP QA recording pipeline', 14),
      modSpec('browser_subagent', 'qa_runner', 'Assertion runner for visual and console checks', 14),
      modSpec('browser_subagent', 'network', 'Request interception and console error capture', 13),
    ],
  },
  {
    name: 'terminal_pty',
    layer: 'Runtime',
    targetFiles: 110,
    description: 'Cross-platform PTY multiplexer (portable-pty + alacritty_terminal), OSC 133 command block tracking, and interactive hang detection.',
    errorType: 'TerminalPtyError',
    workspaceDeps: ['alacritty_terminal', 'portable-pty', 'serde', 'serde_json', 'thiserror', 'tokio', 'tracing'],
    internalDeps: ['security_sandbox'],
    modules: [
      modSpec('terminal_pty', 'pty', 'Cross-platform PTY spawn, resize, and I/O streams', 16),
      modSpec('terminal_pty', 'grid', 'Terminal cell grid wrapping alacritty_terminal', 16),
      modSpec('terminal_pty', 'osc133', 'Shell prompt, command, and output block tracking', 15),
      modSpec('terminal_pty', 'multiplexer', 'Named panes, split sessions, and routing', 14),
      modSpec('terminal_pty', 'hang_detector', 'Idle-output and interactive prompt stall detection', 14),
      modSpec('terminal_pty', 'shell_integration', 'Bash, Zsh, Fish, and PowerShell hook scripts', 13),
      modSpec('terminal_pty', 'rendering', 'Damage-tracked terminal frame snapshot export', 13),
    ],
  },
  {
    name: 'mcp_ecosystem',
    layer: 'Intelligence',
    targetFiles: 90,
    description: 'Full Model Context Protocol Host supporting stdio, Streamable HTTP/SSE, OAuth 2.1 PKCE vault, and JSON Schema dialect sanitization.',
    errorType: 'McpEcosystemError',
    workspaceDeps: ['reqwest', 'serde', 'serde_json', 'thiserror', 'tokio', 'tracing'],
    internalDeps: ['security_sandbox'],
    modules: [
      modSpec('mcp_ecosystem', 'host', 'MCP client host, capability negotiation, and pooling', 13),
      modSpec('mcp_ecosystem', 'stdio_transport', 'Subprocess stdio JSON-RPC transport framing', 11),
      modSpec('mcp_ecosystem', 'http_sse', 'Streamable HTTP and SSE reconnectable transport', 12),
      modSpec('mcp_ecosystem', 'oauth_pkce', 'OAuth 2.1 PKCE discovery and token refresh flow', 12),
      modSpec('mcp_ecosystem', 'vault', 'Encrypted credential storage and key scoping', 11),
      modSpec('mcp_ecosystem', 'schema_sanitizer', 'JSON Schema draft normalization for LLM tools', 11),
      modSpec('mcp_ecosystem', 'registry', 'Namespaced tool, resource, and prompt registry', 11),
    ],
  },
  {
    name: 'llm_router',
    layer: 'Intelligence',
    targetFiles: 95,
    description: 'Multi-model router supporting local llama.cpp (GBNF grammars + id_slot KV-cache affinity) plus Anthropic, OpenAI, and Gemini APIs.',
    errorType: 'LlmRouterError',
    workspaceDeps: ['reqwest', 'serde', 'serde_json', 'thiserror', 'tokio', 'tracing'],
    internalDeps: ['telemetry_replay'],
    modules: [
      modSpec('llm_router', 'router', 'Model selection, fallback chains, and slot affinity', 14),
      modSpec('llm_router', 'llamacpp', 'Local llama.cpp client with GBNF and id_slot', 15),
      modSpec('llm_router', 'anthropic', 'Anthropic Messages API and prompt caching', 12),
      modSpec('llm_router', 'openai', 'OpenAI Responses API and structured outputs', 12),
      modSpec('llm_router', 'gemini', 'Gemini API client with thought parts and tools', 12),
      modSpec('llm_router', 'streaming', 'Unified SSE delta aggregation and cancellation', 11),
      modSpec('llm_router', 'budget', 'Token accounting, quotas, and context pruning', 10),
    ],
  },
  {
    name: 'git_vcs_engine',
    layer: 'Foundation',
    targetFiles: 85,
    description: 'Pure-Rust Git engine (gix) powering automatic shadow checkpoints for instant undo and isolated parallel Git worktrees per sub-agent.',
    errorType: 'GitVcsEngineError',
    workspaceDeps: ['gix', 'rayon', 'serde', 'serde_json', 'thiserror', 'tokio', 'tracing'],
    internalDeps: ['security_sandbox'],
    modules: [
      modSpec('git_vcs_engine', 'repo', 'Repository discovery, status, and object access', 14),
      modSpec('git_vcs_engine', 'checkpoints', 'Shadow commit refs for instant agent rollback', 14),
      modSpec('git_vcs_engine', 'worktrees', 'Isolated parallel worktrees per sub-agent task', 14),
      modSpec('git_vcs_engine', 'diff_engine', 'Tree-to-tree and working-copy diff computation', 13),
      modSpec('git_vcs_engine', 'history', 'Commit graph traversal, blame, and reflogs', 11),
      modSpec('git_vcs_engine', 'hooks', 'Pre-checkpoint and patch validation hooks', 11),
    ],
  },
  {
    name: 'security_sandbox',
    layer: 'Foundation',
    targetFiles: 35,
    description: 'Tree-sitter Bash AST command classifier, workspace path jail, Shannon entropy secret redactor, and OS-level process sandboxing.',
    errorType: 'SecuritySandboxError',
    workspaceDeps: ['serde', 'serde_json', 'thiserror', 'tracing', 'tree-sitter'],
    internalDeps: [],
    modules: [
      modSpec('security_sandbox', 'bash_ast', 'Tree-sitter shell AST command risk classifier', 8),
      modSpec('security_sandbox', 'path_jail', 'Canonical path containment and symlink guards', 7),
      modSpec('security_sandbox', 'secret_redactor', 'Shannon entropy and pattern secret scrubbing', 7),
      modSpec('security_sandbox', 'os_sandbox', 'OS process isolation and capability restrictions', 7),
    ],
  },
  {
    name: 'telemetry_replay',
    layer: 'Foundation',
    targetFiles: 25,
    description: 'Deterministic Zstd session trace recorder, time-travel replay engine, and SWE-bench style evaluation harness.',
    errorType: 'TelemetryReplayError',
    workspaceDeps: ['serde', 'serde_json', 'thiserror', 'tokio', 'tracing', 'zstd'],
    internalDeps: [],
    modules: [
      modSpec('telemetry_replay', 'recorder', 'Deterministic Zstd event frame trace writer', 7),
      modSpec('telemetry_replay', 'replay', 'Time-travel event playback and diff assertions', 7),
      modSpec('telemetry_replay', 'eval_harness', 'Benchmark task runner and pass-rate scoring', 6),
    ],
  },
];

export function countCrateFiles(spec: CrateSpec): number {
  const leafCount = spec.modules.reduce((acc, m) => acc + m.leaves.length, 0);
  return 2 + spec.modules.length + leafCount;
}

export const TOTAL_RUST_FILES = CRATE_SPECS.reduce((acc, c) => acc + countCrateFiles(c), 0);
export const TOTAL_MOD_FILES = CRATE_SPECS.reduce((acc, c) => acc + c.modules.length, 0);
export const TOTAL_LEAF_FILES = CRATE_SPECS.reduce(
  (acc, c) => acc + c.modules.reduce((mAcc, m) => mAcc + m.leaves.length, 0),
  0,
);

export function toPascalCase(snake: string): string {
  return snake
    .split('_')
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join('');
}

export function buildAllVirtualFiles(): VirtualFileEntry[] {
  const entries: VirtualFileEntry[] = [
    {
      path: 'Cargo.toml',
      crateName: 'workspace',
      moduleName: null,
      kind: 'root_manifest',
      fileName: 'Cargo.toml',
    },
  ];

  for (const spec of CRATE_SPECS) {
    entries.push({
      path: `crates/${spec.name}/Cargo.toml`,
      crateName: spec.name,
      moduleName: null,
      kind: 'crate_manifest',
      fileName: 'Cargo.toml',
    });
    entries.push({
      path: `crates/${spec.name}/src/lib.rs`,
      crateName: spec.name,
      moduleName: null,
      kind: 'lib',
      fileName: 'lib.rs',
    });
    entries.push({
      path: `crates/${spec.name}/src/error.rs`,
      crateName: spec.name,
      moduleName: null,
      kind: 'error',
      fileName: 'error.rs',
    });

    for (const mod of spec.modules) {
      entries.push({
        path: `crates/${spec.name}/src/${mod.name}/mod.rs`,
        crateName: spec.name,
        moduleName: mod.name,
        kind: 'mod',
        fileName: 'mod.rs',
      });
      for (const leaf of mod.leaves) {
        entries.push({
          path: `crates/${spec.name}/src/${mod.name}/${leaf}.rs`,
          crateName: spec.name,
          moduleName: mod.name,
          kind: 'source',
          fileName: `${leaf}.rs`,
        });
      }
    }
  }

  return entries;
}

export function renderRootCargoToml(): string {
  const members = CRATE_SPECS.map((c) => `    "crates/${c.name}",`).join('\n');
  return `[workspace]
resolver = "3"
members = [
${members}
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "Apache-2.0"
rust-version = "1.85"

[workspace.dependencies]
tokio = { version = "1.44", features = ["full"] }
rayon = "1.10"
thiserror = "2.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
petgraph = "0.7"
tantivy = "0.22"
tree-sitter = "0.25"
wgpu = "24.0"
taffy = "0.7"
portable-pty = "0.9"
alacritty_terminal = "0.25"
gix = "0.70"
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls", "stream"] }
zstd = "0.13"

# Internal workspace crates
editor_core = { path = "crates/editor_core" }
gpui_shell = { path = "crates/gpui_shell" }
agent_orchestrator = { path = "crates/agent_orchestrator" }
codebase_intelligence = { path = "crates/codebase_intelligence" }
lsp_client = { path = "crates/lsp_client" }
browser_subagent = { path = "crates/browser_subagent" }
terminal_pty = { path = "crates/terminal_pty" }
mcp_ecosystem = { path = "crates/mcp_ecosystem" }
llm_router = { path = "crates/llm_router" }
git_vcs_engine = { path = "crates/git_vcs_engine" }
security_sandbox = { path = "crates/security_sandbox" }
telemetry_replay = { path = "crates/telemetry_replay" }

[workspace.lints.rust]
unsafe_code = "warn"
missing_debug_implementations = "warn"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
todo = "deny"
unimplemented = "deny"
`;
}

export function renderCrateCargoToml(spec: CrateSpec): string {
  const deps = [...spec.internalDeps, ...spec.workspaceDeps].sort();
  const depLines = deps.map((d) => `${d}.workspace = true`).join('\n');
  return `[package]
name = "${spec.name}"
description = "${spec.description}"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version.workspace = true

[dependencies]
${depLines}

[lints]
workspace = true
`;
}

export function renderLibRs(spec: CrateSpec): string {
  const modLines = spec.modules.map((m) => `pub mod ${m.name};`).join('\n');
  return `//! ${spec.name}: ${spec.description}

pub mod error;
${modLines}

pub use error::{${spec.errorType}, Result};

/// Workspace identifier constant for the \`${spec.name}\` crate.
pub const CRATE_NAME: &str = "${spec.name}";

/// Total Rust source files scaffolded inside this crate.
pub const SCAFFOLD_FILE_COUNT: usize = ${countCrateFiles(spec)};

/// Returns diagnostic metadata describing this crate's compiled topology.
#[must_use]
pub fn crate_descriptor() -> CrateDescriptor {
    CrateDescriptor {
        name: CRATE_NAME,
        module_count: ${spec.modules.length},
        source_file_count: SCAFFOLD_FILE_COUNT,
    }
}

/// Static descriptor exposed for workspace verification and telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrateDescriptor {
    pub name: &'static str,
    pub module_count: usize,
    pub source_file_count: usize,
}
`;
}

export function renderErrorRs(spec: CrateSpec): string {
  return `//! Typed error definitions for \`${spec.name}\`.

use thiserror::Error;

/// Canonical error enum returned by operations in \`${spec.name}\`.
#[derive(Debug, Error)]
pub enum ${spec.errorType} {
    /// Underlying I/O failure.
    #[error("io failure in ${spec.name}: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization or deserialization failure.
    #[error("serialization failure in ${spec.name}: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Requested item could not be located.
    #[error("resource not found in ${spec.name}: {0}")]
    NotFound(String),

    /// Component entered an invalid lifecycle state.
    #[error("invalid state in ${spec.name}: {0}")]
    InvalidState(String),

    /// Operation exceeded its configured budget or deadline.
    #[error("operation timed out in ${spec.name}: {0}")]
    Timeout(String),

    /// Protocol framing or contract violation.
    #[error("protocol error in ${spec.name}: {0}")]
    Protocol(String),
}

/// Convenience result alias scoped to \`${spec.errorType}\`.
pub type Result<T> = std::result::Result<T, ${spec.errorType}>;
`;
}

export function renderModRs(spec: CrateSpec, mod: ModuleSpec): string {
  const decls = mod.leaves.map((leaf) => `pub mod ${leaf};`).join('\n');
  return `//! ${spec.name}::${mod.name} — ${mod.summary}.

${decls}

/// Identifier for this module within \`${spec.name}\`.
pub const MODULE_NAME: &str = "${mod.name}";

/// Number of leaf implementation modules registered here.
pub const LEAF_COUNT: usize = ${mod.leaves.length};
`;
}

export function renderLeafRs(spec: CrateSpec, mod: ModuleSpec, leaf: string): string {
  const typePrefix = toPascalCase(leaf);
  const configType = `${typePrefix}Config`;
  const stateType = `${typePrefix}State`;
  const componentType = `${typePrefix}Unit`;

  return `//! Module \`${spec.name}::${mod.name}::${leaf}\`.
//!
//! Domain responsibility: ${mod.summary}.

use crate::error::{${spec.errorType}, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Runtime configuration for [\`${componentType}\`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ${configType} {
    /// Human-readable identifier used in tracing spans.
    pub label: String,
    /// Upper bound on concurrent operations or buffered entries.
    pub capacity: usize,
    /// Enables strict validation invariants during execution.
    pub strict: bool,
}

impl Default for ${configType} {
    fn default() -> Self {
        Self {
            label: "${spec.name}.${mod.name}.${leaf}".to_owned(),
            capacity: 256,
            strict: true,
        }
    }
}

/// Explicit lifecycle state for [\`${componentType}\`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ${stateType} {
    Initialized,
    Ready,
    Drained,
}

/// Compilable domain unit backing \`${spec.name}::${mod.name}::${leaf}\`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ${componentType} {
    config: ${configType},
    state: ${stateType},
    processed_count: u64,
}

impl ${componentType} {
    /// Constructs a new unit after validating its configuration.
    pub fn new(config: ${configType}) -> Result<Self> {
        if config.capacity == 0 {
            return Err(${spec.errorType}::InvalidState(
                "${spec.name}::${mod.name}::${leaf} capacity must be greater than zero".to_owned(),
            ));
        }
        debug!(target: "${spec.name}", label = %config.label, "initialized component");
        Ok(Self {
            config,
            state: ${stateType}::Initialized,
            processed_count: 0,
        })
    }

    /// Transitions the unit into the ready state.
    pub fn activate(&mut self) -> Result<()> {
        if self.state == ${stateType}::Drained {
            return Err(${spec.errorType}::InvalidState(
                "cannot activate a drained component".to_owned(),
            ));
        }
        self.state = ${stateType}::Ready;
        Ok(())
    }

    /// Records a single processed work item while active.
    pub fn record_event(&mut self) -> Result<u64> {
        if self.state != ${stateType}::Ready {
            return Err(${spec.errorType}::InvalidState(
                "component must be ready before recording events".to_owned(),
            ));
        }
        self.processed_count = self.processed_count.saturating_add(1);
        Ok(self.processed_count)
    }

    /// Gracefully transitions the unit into the drained terminal state.
    pub fn drain(&mut self) {
        self.state = ${stateType}::Drained;
    }

    /// Returns the active configuration reference.
    #[must_use]
    pub fn config(&self) -> &${configType} {
        &self.config
    }

    /// Returns the current lifecycle state.
    #[must_use]
    pub fn state(&self) -> ${stateType} {
        self.state
    }

    /// Returns the cumulative count of recorded events.
    #[must_use]
    pub fn processed_count(&self) -> u64 {
        self.processed_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_transitions_succeed() -> Result<()> {
        let mut unit = ${componentType}::new(${configType}::default())?;
        assert_eq!(unit.state(), ${stateType}::Initialized);
        unit.activate()?;
        assert_eq!(unit.record_event()?, 1);
        unit.drain();
        assert_eq!(unit.state(), ${stateType}::Drained);
        Ok(())
    }

    #[test]
    fn zero_capacity_is_rejected() {
        let cfg = ${configType} {
            capacity: 0,
            ..${configType}::default()
        };
        assert!(${componentType}::new(cfg).is_err());
    }
}
`;
}

export function renderVirtualFileContent(entry: VirtualFileEntry): string {
  if (entry.kind === 'root_manifest') {
    return renderRootCargoToml();
  }
  const spec = CRATE_SPECS.find((c) => c.name === entry.crateName);
  if (!spec) {
    return '';
  }
  switch (entry.kind) {
    case 'crate_manifest':
      return renderCrateCargoToml(spec);
    case 'lib':
      return renderLibRs(spec);
    case 'error':
      return renderErrorRs(spec);
    case 'mod': {
      const mod = spec.modules.find((m) => m.name === entry.moduleName);
      return mod ? renderModRs(spec, mod) : '';
    }
    case 'source': {
      const mod = spec.modules.find((m) => m.name === entry.moduleName);
      const leaf = entry.fileName.replace(/\.rs$/, '');
      return mod ? renderLeafRs(spec, mod, leaf) : '';
    }
  }
}

export const WORKSPACE_DEPENDENCIES: Array<{ from: string; to: string }> = CRATE_SPECS.flatMap(
  (spec) => spec.internalDeps.map((dep) => ({ from: spec.name, to: dep })),
);
