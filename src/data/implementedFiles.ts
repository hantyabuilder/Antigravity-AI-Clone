import llmRouterCargoToml from '../../crates/llm_router/Cargo.toml?raw';
import llmRouterLibRs from '../../crates/llm_router/src/lib.rs?raw';
import llmRouterErrorRs from '../../crates/llm_router/src/error.rs?raw';
import llmRouterRouterRs from '../../crates/llm_router/src/router/router.rs?raw';
import llmRouterLlamaCppClientRs from '../../crates/llm_router/src/llamacpp/llamacpp_client.rs?raw';
import llmRouterGbnfCompilerRs from '../../crates/llm_router/src/llamacpp/gbnf_compiler.rs?raw';
import llmRouterKvSlotPoolRs from '../../crates/llm_router/src/llamacpp/kv_slot_pool.rs?raw';
import llmRouterEventStreamRs from '../../crates/llm_router/src/streaming/event_stream.rs?raw';
import llmRouterTokenBudgetRs from '../../crates/llm_router/src/budget/token_budget.rs?raw';
import llmRouterAnthropicClientRs from '../../crates/llm_router/src/anthropic/anthropic_client.rs?raw';
import llmRouterOpenAiClientRs from '../../crates/llm_router/src/openai/openai_client.rs?raw';
import llmRouterGeminiClientRs from '../../crates/llm_router/src/gemini/gemini_client.rs?raw';

import agentCargoToml from '../../crates/agent_orchestrator/Cargo.toml?raw';
import agentLibRs from '../../crates/agent_orchestrator/src/lib.rs?raw';
import agentErrorRs from '../../crates/agent_orchestrator/src/error.rs?raw';
import agentPlannerEngineRs from '../../crates/agent_orchestrator/src/planner/planner_engine.rs?raw';
import agentDagEngineRs from '../../crates/agent_orchestrator/src/dag/dag_engine.rs?raw';
import agentSchedulerExecutorRs from '../../crates/agent_orchestrator/src/scheduler/scheduler_executor.rs?raw';
import agentSelfCorrectionEngineRs from '../../crates/agent_orchestrator/src/self_correction/self_correction_engine.rs?raw';
import securityBashAstParserRs from '../../crates/security_sandbox/src/bash_ast/bash_ast_parser.rs?raw';
import mcpHostEngineRs from '../../crates/mcp_ecosystem/src/host/host_engine.rs?raw';

import editorRopeBufferRs from '../../crates/editor_core/src/rope/buffer.rs?raw';
import editorBtreeSumTreeRs from '../../crates/editor_core/src/btree/sum_tree.rs?raw';
import editorDiffHistogramRs from '../../crates/editor_core/src/diff/histogram.rs?raw';
import intelligencePagerankEngineRs from '../../crates/codebase_intelligence/src/pagerank/pagerank_engine.rs?raw';
import lspJsonRpcCodecRs from '../../crates/lsp_client/src/jsonrpc/jsonrpc_codec.rs?raw';

import gpuiRendererEngineRs from '../../crates/gpui_shell/src/renderer/renderer_engine.rs?raw';
import gpuiTaffyLayoutEngineRs from '../../crates/gpui_shell/src/taffy_layout/taffy_layout_engine.rs?raw';
import gpuiMissionControlStateRs from '../../crates/gpui_shell/src/mission_control/mission_control_state.rs?raw';
import terminalOsc133ParserRs from '../../crates/terminal_pty/src/osc133/osc133_parser.rs?raw';
import browserCdpProtocolRs from '../../crates/browser_subagent/src/cdp/cdp_protocol.rs?raw';
import browserSomAnnotatorEngineRs from '../../crates/browser_subagent/src/som_annotator/som_annotator_engine.rs?raw';

import gitCheckpointsEngineRs from '../../crates/git_vcs_engine/src/checkpoints/checkpoints_engine.rs?raw';
import gitWorktreesEngineRs from '../../crates/git_vcs_engine/src/worktrees/worktrees_engine.rs?raw';
import securityPathJailValidatorRs from '../../crates/security_sandbox/src/path_jail/path_jail_validator.rs?raw';
import securitySecretRedactorFilterRs from '../../crates/security_sandbox/src/secret_redactor/secret_redactor_filter.rs?raw';
import telemetryRecorderEngineRs from '../../crates/telemetry_replay/src/recorder/recorder_engine.rs?raw';

import intelligenceHybridSearchEngineRs from '../../crates/codebase_intelligence/src/hybrid_search/hybrid_search_engine.rs?raw';
import editorInlineCompletionRs from '../../crates/editor_core/src/ghost_text/inline_completion.rs?raw';
import terminalHangDetectorEngineRs from '../../crates/terminal_pty/src/hang_detector/hang_detector_engine.rs?raw';
import lspDiagnosticsStoreRs from '../../crates/lsp_client/src/diagnostics/diagnostics_store.rs?raw';

import editorMultibufferRs from '../../crates/editor_core/src/multibuffer/multibuffer.rs?raw';
import intelligenceRepomapEngineRs from '../../crates/codebase_intelligence/src/repomap/repomap_engine.rs?raw';
import telemetryReplayEngineRs from '../../crates/telemetry_replay/src/replay/replay_engine.rs?raw';
import agentMemoryStoreRs from '../../crates/agent_orchestrator/src/memory/memory_store.rs?raw';
import mcpOauthPkceEngineRs from '../../crates/mcp_ecosystem/src/oauth_pkce/oauth_pkce_engine.rs?raw';

import editorUndoStackRs from '../../crates/editor_core/src/history/undo_stack.rs?raw';
import editorCursorSetRs from '../../crates/editor_core/src/cursor/cursor_set.rs?raw';
import intelligenceSymbolGraphEngineRs from '../../crates/codebase_intelligence/src/symbol_graph/symbol_graph_engine.rs?raw';
import gpuiArtifactViewerStateRs from '../../crates/gpui_shell/src/artifact_viewer/artifact_viewer_state.rs?raw';
import telemetryEvalHarnessEngineRs from '../../crates/telemetry_replay/src/eval_harness/eval_harness_engine.rs?raw';

import editorFoldMapRs from '../../crates/editor_core/src/folding/fold_map.rs?raw';
import editorLiteralSearchRs from '../../crates/editor_core/src/search/literal_search.rs?raw';
import intelligenceAstChunkerEngineRs from '../../crates/codebase_intelligence/src/ast_chunker/ast_chunker_engine.rs?raw';
import mcpSchemaSanitizerEngineRs from '../../crates/mcp_ecosystem/src/schema_sanitizer/schema_sanitizer_engine.rs?raw';
import browserAxTreeEngineRs from '../../crates/browser_subagent/src/ax_tree/ax_tree_engine.rs?raw';

import editorLineEndingRs from '../../crates/editor_core/src/encoding/line_ending.rs?raw';
import editorWrapMapRs from '../../crates/editor_core/src/layout_map/wrap_map.rs?raw';
import intelligenceQuantizationEngineRs from '../../crates/codebase_intelligence/src/quantization/quantization_engine.rs?raw';
import gitDiffEngineRs from '../../crates/git_vcs_engine/src/diff_engine/diff_engine_engine.rs?raw';
import mcpRegistryEngineRs from '../../crates/mcp_ecosystem/src/registry/registry_engine.rs?raw';

import editorDiagnosticSetRs from '../../crates/editor_core/src/diagnostics/diagnostic_set.rs?raw';
import editorGutterModelRs from '../../crates/editor_core/src/gutter/gutter_model.rs?raw';
import gpuiKeybindingsEngineRs from '../../crates/gpui_shell/src/keybindings/keybindings_engine.rs?raw';
import terminalMultiplexerEngineRs from '../../crates/terminal_pty/src/multiplexer/multiplexer_engine.rs?raw';
import agentToolsEngineRs from '../../crates/agent_orchestrator/src/tools/tools_engine.rs?raw';

import editorSelectionSetRs from '../../crates/editor_core/src/selection/selection_set.rs?raw';
import gpuiFocusEngineRs from '../../crates/gpui_shell/src/focus/focus_engine.rs?raw';
import securityOsSandboxEngineRs from '../../crates/security_sandbox/src/os_sandbox/os_sandbox_engine.rs?raw';
import gitHooksEngineRs from '../../crates/git_vcs_engine/src/hooks/hooks_engine.rs?raw';
import agentArtifactsEngineRs from '../../crates/agent_orchestrator/src/artifacts/artifacts_engine.rs?raw';

import editorHighlightMapRs from '../../crates/editor_core/src/syntax/highlight_map.rs?raw';
import gpuiThemeEngineRs from '../../crates/gpui_shell/src/theme/theme_engine.rs?raw';
import mcpVaultEngineRs from '../../crates/mcp_ecosystem/src/vault/vault_engine.rs?raw';
import lspLifecycleEngineRs from '../../crates/lsp_client/src/lifecycle/lifecycle_engine.rs?raw';
import browserQaRunnerEngineRs from '../../crates/browser_subagent/src/qa_runner/qa_runner_engine.rs?raw';

import gpuiPanelsEngineRs from '../../crates/gpui_shell/src/panels/panels_engine.rs?raw';
import agentSubagentsEngineRs from '../../crates/agent_orchestrator/src/subagents/subagents_engine.rs?raw';
import intelligenceVectorIndexEngineRs from '../../crates/codebase_intelligence/src/vector_index/vector_index_engine.rs?raw';
import lspServersEngineRs from '../../crates/lsp_client/src/servers/servers_engine.rs?raw';
import browserScreencastEngineRs from '../../crates/browser_subagent/src/screencast/screencast_engine.rs?raw';

import editorIncrementalEditRs from '../../crates/editor_core/src/treesitter/incremental_edit.rs?raw';
import gpuiMarkdownEngineRs from '../../crates/gpui_shell/src/markdown/markdown_engine.rs?raw';
import terminalShellIntegrationEngineRs from '../../crates/terminal_pty/src/shell_integration/shell_integration_engine.rs?raw';
import intelligenceIndexingEngineRs from '../../crates/codebase_intelligence/src/indexing/indexing_engine.rs?raw';
import mcpStdioTransportEngineRs from '../../crates/mcp_ecosystem/src/stdio_transport/stdio_transport_engine.rs?raw';

import gpuiMermaidEngineRs from '../../crates/gpui_shell/src/mermaid/mermaid_engine.rs?raw';
import gpuiCommentsEngineRs from '../../crates/gpui_shell/src/comments/comments_engine.rs?raw';
import mcpHttpSseEngineRs from '../../crates/mcp_ecosystem/src/http_sse/http_sse_engine.rs?raw';
import browserActionsEngineRs from '../../crates/browser_subagent/src/actions/actions_engine.rs?raw';
import gitHistoryEngineRs from '../../crates/git_vcs_engine/src/history/history_engine.rs?raw';

import intelligenceCacheEngineRs from '../../crates/codebase_intelligence/src/cache/cache_engine.rs?raw';
import intelligenceLanguagesEngineRs from '../../crates/codebase_intelligence/src/languages/languages_engine.rs?raw';
import gitRepoEngineRs from '../../crates/git_vcs_engine/src/repo/repo_engine.rs?raw';
import lspCompletionEngineRs from '../../crates/lsp_client/src/completion/completion_engine.rs?raw';
import browserNetworkEngineRs from '../../crates/browser_subagent/src/network/network_engine.rs?raw';

import intelligenceBm25EngineRs from '../../crates/codebase_intelligence/src/bm25/bm25_engine.rs?raw';
import gpuiWindowEngineRs from '../../crates/gpui_shell/src/window/window_engine.rs?raw';
import lspNavigationEngineRs from '../../crates/lsp_client/src/navigation/navigation_engine.rs?raw';
import terminalGridEngineRs from '../../crates/terminal_pty/src/grid/grid_engine.rs?raw';
import agentArchitectEngineRs from '../../crates/agent_orchestrator/src/architect/architect_engine.rs?raw';

import agentCoderEngineRs from '../../crates/agent_orchestrator/src/coder/coder_engine.rs?raw';
import agentReviewerEngineRs from '../../crates/agent_orchestrator/src/reviewer/reviewer_engine.rs?raw';
import agentTesterEngineRs from '../../crates/agent_orchestrator/src/tester/tester_engine.rs?raw';
import lspRefactoringEngineRs from '../../crates/lsp_client/src/refactoring/refactoring_engine.rs?raw';
import browserChromiumEngineRs from '../../crates/browser_subagent/src/chromium/chromium_engine.rs?raw';

import gpuiInputEngineRs from '../../crates/gpui_shell/src/input/input_engine.rs?raw';
import gpuiElementsEngineRs from '../../crates/gpui_shell/src/elements/elements_engine.rs?raw';
import gpuiShadersEngineRs from '../../crates/gpui_shell/src/shaders/shaders_engine.rs?raw';
import lspTransportEngineRs from '../../crates/lsp_client/src/transport/transport_engine.rs?raw';
import terminalPtyEngineRs from '../../crates/terminal_pty/src/pty/pty_engine.rs?raw';

import lspProtocolEngineRs from '../../crates/lsp_client/src/protocol/protocol_engine.rs?raw';
import terminalRenderingEngineRs from '../../crates/terminal_pty/src/rendering/rendering_engine.rs?raw';
import editorRopeChunkRs from '../../crates/editor_core/src/rope/chunk.rs?raw';
import editorRopeSnapshotRs from '../../crates/editor_core/src/rope/snapshot.rs?raw';
import editorDiffMyersRs from '../../crates/editor_core/src/diff/myers.rs?raw';

import editorDiffPatienceRs from '../../crates/editor_core/src/diff/patience.rs?raw';
import editorRopeLineIndexRs from '../../crates/editor_core/src/rope/line_index.rs?raw';
import editorBtreeNodeRs from '../../crates/editor_core/src/btree/node.rs?raw';
import editorBtreeCursorRs from '../../crates/editor_core/src/btree/cursor.rs?raw';
import editorHistoryTransactionRs from '../../crates/editor_core/src/history/transaction.rs?raw';

import llmDeltaAggregatorRs from '../../crates/llm_router/src/streaming/delta_aggregator.rs?raw';
import llmToolCallBufferRs from '../../crates/llm_router/src/streaming/tool_call_buffer.rs?raw';
import agentDagTypesRs from '../../crates/agent_orchestrator/src/dag/dag_types.rs?raw';
import securityBashAstPolicyRs from '../../crates/security_sandbox/src/bash_ast/bash_ast_policy.rs?raw';
import gitCheckpointsConfigRs from '../../crates/git_vcs_engine/src/checkpoints/checkpoints_config.rs?raw';

import telemetryRecorderTypesRs from '../../crates/telemetry_replay/src/recorder/recorder_types.rs?raw';
import telemetryReplayTypesRs from '../../crates/telemetry_replay/src/replay/replay_types.rs?raw';
import mcpHostTypesRs from '../../crates/mcp_ecosystem/src/host/host_types.rs?raw';
import browserCdpSessionRs from '../../crates/browser_subagent/src/cdp/cdp_session.rs?raw';
import intelligencePagerankTypesRs from '../../crates/codebase_intelligence/src/pagerank/pagerank_types.rs?raw';

import llmBudgetCostTableRs from '../../crates/llm_router/src/budget/cost_table.rs?raw';
import llmBudgetSpendLedgerRs from '../../crates/llm_router/src/budget/spend_ledger.rs?raw';
import editorSearchQueryRs from '../../crates/editor_core/src/search/query.rs?raw';
import editorCursorMovementRs from '../../crates/editor_core/src/cursor/movement.rs?raw';
import editorFoldingFoldRangeRs from '../../crates/editor_core/src/folding/fold_range.rs?raw';

import llmLlamaCppReqRs from '../../crates/llm_router/src/llamacpp/completion_req.rs?raw';
import llmLlamaCppRespRs from '../../crates/llm_router/src/llamacpp/completion_resp.rs?raw';
import editorSelectionRangeOpsRs from '../../crates/editor_core/src/selection/range_ops.rs?raw';
import editorEncodingBomDetectRs from '../../crates/editor_core/src/encoding/bom_detect.rs?raw';
import gpuiRendererTypesRs from '../../crates/gpui_shell/src/renderer/renderer_types.rs?raw';

import editorGhostSuggestionRs from '../../crates/editor_core/src/ghost_text/suggestion.rs?raw';
import editorLayoutTabMapRs from '../../crates/editor_core/src/layout_map/tab_map.rs?raw';
import editorSyntaxThemeScopeRs from '../../crates/editor_core/src/syntax/theme_scope.rs?raw';
import editorTreesitterParserPoolRs from '../../crates/editor_core/src/treesitter/parser_pool.rs?raw';
import agentPlannerTypesRs from '../../crates/agent_orchestrator/src/planner/planner_types.rs?raw';

import llmAnthropicMessagesReqRs from '../../crates/llm_router/src/anthropic/messages_req.rs?raw';
import llmOpenAiResponsesReqRs from '../../crates/llm_router/src/openai/responses_req.rs?raw';
import llmGeminiGenerateReqRs from '../../crates/llm_router/src/gemini/generate_req.rs?raw';
import securityPathJailSymlinkRs from '../../crates/security_sandbox/src/path_jail/path_jail_symlink.rs?raw';
import securitySecretRedactorEntropyRs from '../../crates/security_sandbox/src/secret_redactor/secret_redactor_entropy.rs?raw';

import llmAnthropicMessagesRespRs from '../../crates/llm_router/src/anthropic/messages_resp.rs?raw';
import llmOpenAiResponsesRespRs from '../../crates/llm_router/src/openai/responses_resp.rs?raw';
import llmGeminiGenerateRespRs from '../../crates/llm_router/src/gemini/generate_resp.rs?raw';
import securityPathJailConfigRs from '../../crates/security_sandbox/src/path_jail/path_jail_config.rs?raw';
import securitySecretRedactorConfigRs from '../../crates/security_sandbox/src/secret_redactor/secret_redactor_config.rs?raw';

import llmStreamingSseFramerRs from '../../crates/llm_router/src/streaming/sse_framer.rs?raw';
import llmRouterCircuitBreakerRs from '../../crates/llm_router/src/router/circuit_breaker.rs?raw';
import securityBashAstTypesRs from '../../crates/security_sandbox/src/bash_ast/bash_ast_types.rs?raw';
import securityBashAstRulesRs from '../../crates/security_sandbox/src/bash_ast/bash_ast_rules.rs?raw';
import editorDiagnosticRs from '../../crates/editor_core/src/diagnostics/diagnostic.rs?raw';

import llmRouterFallbackChainRs from '../../crates/llm_router/src/router/fallback_chain.rs?raw';
import llmRouterRetryBackoffRs from '../../crates/llm_router/src/router/retry_backoff.rs?raw';
import editorMultibufferExcerptRs from '../../crates/editor_core/src/multibuffer/excerpt.rs?raw';
import editorCursorWordBoundaryRs from '../../crates/editor_core/src/cursor/word_boundary.rs?raw';
import editorDiffHunkRs from '../../crates/editor_core/src/diff/hunk.rs?raw';

import llmRouterModelRegistryRs from '../../crates/llm_router/src/router/model_registry.rs?raw';
import llmRouterRoutingPolicyRs from '../../crates/llm_router/src/router/routing_policy.rs?raw';
import editorGhostStateRs from '../../crates/editor_core/src/ghost_text/ghost_state.rs?raw';
import editorTreesitterTreeStoreRs from '../../crates/editor_core/src/treesitter/tree_store.rs?raw';
import securityOsSandboxConfigRs from '../../crates/security_sandbox/src/os_sandbox/os_sandbox_config.rs?raw';

import llmBudgetContextWindowRs from '../../crates/llm_router/src/budget/context_window.rs?raw';
import llmBudgetPruningPolicyRs from '../../crates/llm_router/src/budget/pruning_policy.rs?raw';
import editorRopeEditBatchRs from '../../crates/editor_core/src/rope/edit_batch.rs?raw';
import editorGutterLineNumberRs from '../../crates/editor_core/src/gutter/line_number.rs?raw';
import agentSelfCorrectionTypesRs from '../../crates/agent_orchestrator/src/self_correction/self_correction_types.rs?raw';

import llmLlamaCppGbnfGrammarRs from '../../crates/llm_router/src/llamacpp/gbnf_grammar.rs?raw';
import llmStreamingUtf8LineBufRs from '../../crates/llm_router/src/streaming/utf8_line_buf.rs?raw';
import editorLayoutDisplayMapRs from '../../crates/editor_core/src/layout_map/display_map.rs?raw';
import editorEncodingUtf16CodecRs from '../../crates/editor_core/src/encoding/utf16_codec.rs?raw';
import agentToolsTypesRs from '../../crates/agent_orchestrator/src/tools/tools_types.rs?raw';

import llmLlamaCppSamplingParamsRs from '../../crates/llm_router/src/llamacpp/sampling_params.rs?raw';
import editorSearchRegexSearchRs from '../../crates/editor_core/src/search/regex_search.rs?raw';
import editorBtreeSplitRs from '../../crates/editor_core/src/btree/split.rs?raw';
import editorHistoryRedoStackRs from '../../crates/editor_core/src/history/redo_stack.rs?raw';
import agentMemoryTypesRs from '../../crates/agent_orchestrator/src/memory/memory_types.rs?raw';

import editorRopeMetricsRs from '../../crates/editor_core/src/rope/rope_metrics.rs?raw';
import intelligenceSymbolGraphTypesRs from '../../crates/codebase_intelligence/src/symbol_graph/symbol_graph_types.rs?raw';
import gitDiffEngineTypesRs from '../../crates/git_vcs_engine/src/diff_engine/diff_engine_types.rs?raw';
import mcpVaultTypesRs from '../../crates/mcp_ecosystem/src/vault/vault_types.rs?raw';
import terminalOsc133TypesRs from '../../crates/terminal_pty/src/osc133/osc133_types.rs?raw';

import lspJsonRpcTypesRs from '../../crates/lsp_client/src/jsonrpc/jsonrpc_types.rs?raw';
import browserAxTreeTypesRs from '../../crates/browser_subagent/src/ax_tree/ax_tree_types.rs?raw';
import gpuiMissionControlTypesRs from '../../crates/gpui_shell/src/mission_control/mission_control_types.rs?raw';
import telemetryEvalHarnessTypesRs from '../../crates/telemetry_replay/src/eval_harness/eval_harness_types.rs?raw';
import agentSchedulerTypesRs from '../../crates/agent_orchestrator/src/scheduler/scheduler_types.rs?raw';

import editorCursorColumnMemoryRs from '../../crates/editor_core/src/cursor/column_memory.rs?raw';
import editorMultibufferExcerptMapRs from '../../crates/editor_core/src/multibuffer/excerpt_map.rs?raw';
import gpuiArtifactViewerTypesRs from '../../crates/gpui_shell/src/artifact_viewer/artifact_viewer_types.rs?raw';
import browserSomAnnotatorTypesRs from '../../crates/browser_subagent/src/som_annotator/som_annotator_types.rs?raw';
import intelligenceHybridSearchTypesRs from '../../crates/codebase_intelligence/src/hybrid_search/hybrid_search_types.rs?raw';

import gitWorktreesTypesRs from '../../crates/git_vcs_engine/src/worktrees/worktrees_types.rs?raw';
import mcpOauthPkceTypesRs from '../../crates/mcp_ecosystem/src/oauth_pkce/oauth_pkce_types.rs?raw';
import terminalHangDetectorTypesRs from '../../crates/terminal_pty/src/hang_detector/hang_detector_types.rs?raw';
import lspDiagnosticsTypesRs from '../../crates/lsp_client/src/diagnostics/diagnostics_types.rs?raw';
import editorFoldRegionRs from '../../crates/editor_core/src/folding/fold_region.rs?raw';

import editorDiffUnifiedPatchRs from '../../crates/editor_core/src/diff/unified_patch.rs?raw';
import editorGhostPrefixMatchRs from '../../crates/editor_core/src/ghost_text/prefix_match.rs?raw';
import intelligenceRepomapTypesRs from '../../crates/codebase_intelligence/src/repomap/repomap_types.rs?raw';
import mcpSchemaSanitizerTypesRs from '../../crates/mcp_ecosystem/src/schema_sanitizer/schema_sanitizer_types.rs?raw';
import gpuiKeybindingsTypesRs from '../../crates/gpui_shell/src/keybindings/keybindings_types.rs?raw';

import llmRouterSlotAffinityRs from '../../crates/llm_router/src/router/slot_affinity.rs?raw';
import llmRouterLatencyTrackerRs from '../../crates/llm_router/src/router/latency_tracker.rs?raw';
import llmLlamaCppPromptCacheRs from '../../crates/llm_router/src/llamacpp/prompt_cache.rs?raw';
import securityPathJailNormalizeRs from '../../crates/security_sandbox/src/path_jail/path_jail_normalize.rs?raw';
import securitySecretRedactorPatternsRs from '../../crates/security_sandbox/src/secret_redactor/secret_redactor_patterns.rs?raw';

import editorEncodingCrlfNormalizeRs from '../../crates/editor_core/src/encoding/crlf_normalize.rs?raw';
import editorSelectionNormalizeRs from '../../crates/editor_core/src/selection/normalize.rs?raw';
import editorDiffWhitespaceIgnoreRs from '../../crates/editor_core/src/diff/whitespace_ignore.rs?raw';
import editorGutterGitBarRs from '../../crates/editor_core/src/gutter/git_bar.rs?raw';
import editorRopeUtf8BoundaryRs from '../../crates/editor_core/src/rope/utf8_boundary.rs?raw';

import agentPlannerConfigRs from '../../crates/agent_orchestrator/src/planner/planner_config.rs?raw';
import agentDagConfigRs from '../../crates/agent_orchestrator/src/dag/dag_config.rs?raw';
import agentSubagentsTypesRs from '../../crates/agent_orchestrator/src/subagents/subagents_types.rs?raw';
import gitCheckpointsTypesRs from '../../crates/git_vcs_engine/src/checkpoints/checkpoints_types.rs?raw';
import gitRepoTypesRs from '../../crates/git_vcs_engine/src/repo/repo_types.rs?raw';

import intelligenceBm25TypesRs from '../../crates/codebase_intelligence/src/bm25/bm25_types.rs?raw';
import intelligenceAstChunkerTypesRs from '../../crates/codebase_intelligence/src/ast_chunker/ast_chunker_types.rs?raw';
import intelligenceQuantizationTypesRs from '../../crates/codebase_intelligence/src/quantization/quantization_types.rs?raw';
import lspCompletionTypesRs from '../../crates/lsp_client/src/completion/completion_types.rs?raw';
import lspNavigationTypesRs from '../../crates/lsp_client/src/navigation/navigation_types.rs?raw';

import gpuiThemeTypesRs from '../../crates/gpui_shell/src/theme/theme_types.rs?raw';
import gpuiFocusTypesRs from '../../crates/gpui_shell/src/focus/focus_types.rs?raw';
import gpuiPanelsTypesRs from '../../crates/gpui_shell/src/panels/panels_types.rs?raw';
import gpuiInputTypesRs from '../../crates/gpui_shell/src/input/input_types.rs?raw';
import gpuiWindowTypesRs from '../../crates/gpui_shell/src/window/window_types.rs?raw';

import browserCdpInputRs from '../../crates/browser_subagent/src/cdp/cdp_input.rs?raw';
import browserActionsTypesRs from '../../crates/browser_subagent/src/actions/actions_types.rs?raw';
import browserNetworkTypesRs from '../../crates/browser_subagent/src/network/network_types.rs?raw';
import terminalPtyTypesRs from '../../crates/terminal_pty/src/pty/pty_types.rs?raw';
import terminalMultiplexerTypesRs from '../../crates/terminal_pty/src/multiplexer/multiplexer_types.rs?raw';

import mcpStdioTransportTypesRs from '../../crates/mcp_ecosystem/src/stdio_transport/stdio_transport_types.rs?raw';
import mcpHttpSseTypesRs from '../../crates/mcp_ecosystem/src/http_sse/http_sse_types.rs?raw';
import mcpRegistryTypesRs from '../../crates/mcp_ecosystem/src/registry/registry_types.rs?raw';
import telemetryRecorderConfigRs from '../../crates/telemetry_replay/src/recorder/recorder_config.rs?raw';
import telemetryReplayConfigRs from '../../crates/telemetry_replay/src/replay/replay_config.rs?raw';

import securityBashAstRedirectRs from '../../crates/security_sandbox/src/bash_ast/bash_ast_redirect.rs?raw';
import securityBashAstPipelineRs from '../../crates/security_sandbox/src/bash_ast/bash_ast_pipeline.rs?raw';
import llmRouterLoadBalancerRs from '../../crates/llm_router/src/router/load_balancer.rs?raw';
import llmRouterHealthProbeRs from '../../crates/llm_router/src/router/health_probe.rs?raw';
import llmLlamaCppSlotMetricsRs from '../../crates/llm_router/src/llamacpp/slot_metrics.rs?raw';

import editorBtreeMergeRs from '../../crates/editor_core/src/btree/merge.rs?raw';
import editorHistorySavePointRs from '../../crates/editor_core/src/history/save_point.rs?raw';
import editorLayoutWrapPointRs from '../../crates/editor_core/src/layout_map/wrap_point.rs?raw';
import editorSyntaxBracketPairsRs from '../../crates/editor_core/src/syntax/bracket_pairs.rs?raw';
import editorGhostSuffixOverlapRs from '../../crates/editor_core/src/ghost_text/suffix_overlap.rs?raw';

import llmLlamaCppTokenizeRs from '../../crates/llm_router/src/llamacpp/tokenize.rs?raw';
import llmLlamaCppStopSequencesRs from '../../crates/llm_router/src/llamacpp/stop_sequences.rs?raw';
import llmAnthropicCacheControlRs from '../../crates/llm_router/src/anthropic/cache_control.rs?raw';
import llmOpenAiStructuredOutputRs from '../../crates/llm_router/src/openai/structured_output.rs?raw';
import llmStreamingBackpressureRs from '../../crates/llm_router/src/streaming/backpressure.rs?raw';

import browserCdpPageRs from '../../crates/browser_subagent/src/cdp/cdp_page.rs?raw';
import browserCdpDomRs from '../../crates/browser_subagent/src/cdp/cdp_dom.rs?raw';
import browserCdpConsoleRs from '../../crates/browser_subagent/src/cdp/cdp_console.rs?raw';
import browserChromiumTypesRs from '../../crates/browser_subagent/src/chromium/chromium_types.rs?raw';
import browserQaRunnerTypesRs from '../../crates/browser_subagent/src/qa_runner/qa_runner_types.rs?raw';

import securityOsSandboxTypesRs from '../../crates/security_sandbox/src/os_sandbox/os_sandbox_types.rs?raw';
import securityBashAstQuoteRs from '../../crates/security_sandbox/src/bash_ast/bash_ast_quote.rs?raw';
import securityPathJailAuditRs from '../../crates/security_sandbox/src/path_jail/path_jail_audit.rs?raw';
import securitySecretRedactorReportRs from '../../crates/security_sandbox/src/secret_redactor/secret_redactor_report.rs?raw';
import telemetryEvalHarnessConfigRs from '../../crates/telemetry_replay/src/eval_harness/eval_harness_config.rs?raw';

import editorRopeCursorSeekRs from '../../crates/editor_core/src/rope/cursor_seek.rs?raw';
import editorRopeAnchorRs from '../../crates/editor_core/src/rope/anchor.rs?raw';
import editorGhostAcceptWordRs from '../../crates/editor_core/src/ghost_text/accept_word.rs?raw';
import editorDiffStatsRs from '../../crates/editor_core/src/diff/diff_stats.rs?raw';
import editorDiffConflictMarkerRs from '../../crates/editor_core/src/diff/conflict_marker.rs?raw';

import gpuiMissionControlEngineRs from '../../crates/gpui_shell/src/mission_control/mission_control_engine.rs?raw';
import gpuiArtifactViewerEngineRs from '../../crates/gpui_shell/src/artifact_viewer/artifact_viewer_engine.rs?raw';
import gpuiShadersTypesRs from '../../crates/gpui_shell/src/shaders/shaders_types.rs?raw';
import gpuiTaffyLayoutTypesRs from '../../crates/gpui_shell/src/taffy_layout/taffy_layout_types.rs?raw';
import gpuiMarkdownTypesRs from '../../crates/gpui_shell/src/markdown/markdown_types.rs?raw';

import agentSchedulerEngineRs from '../../crates/agent_orchestrator/src/scheduler/scheduler_engine.rs?raw';
import agentMemoryEngineRs from '../../crates/agent_orchestrator/src/memory/memory_engine.rs?raw';
import agentArchitectTypesRs from '../../crates/agent_orchestrator/src/architect/architect_types.rs?raw';
import agentCoderTypesRs from '../../crates/agent_orchestrator/src/coder/coder_types.rs?raw';
import agentReviewerTypesRs from '../../crates/agent_orchestrator/src/reviewer/reviewer_types.rs?raw';

import intelligenceVectorIndexTypesRs from '../../crates/codebase_intelligence/src/vector_index/vector_index_types.rs?raw';
import intelligenceIndexingTypesRs from '../../crates/codebase_intelligence/src/indexing/indexing_types.rs?raw';
import intelligenceLanguagesTypesRs from '../../crates/codebase_intelligence/src/languages/languages_types.rs?raw';
import intelligenceRepomapConfigRs from '../../crates/codebase_intelligence/src/repomap/repomap_config.rs?raw';
import intelligenceSymbolGraphConfigRs from '../../crates/codebase_intelligence/src/symbol_graph/symbol_graph_config.rs?raw';

import lspJsonRpcEngineRs from '../../crates/lsp_client/src/jsonrpc/jsonrpc_engine.rs?raw';
import lspDiagnosticsEngineRs from '../../crates/lsp_client/src/diagnostics/diagnostics_engine.rs?raw';
import lspLifecycleTypesRs from '../../crates/lsp_client/src/lifecycle/lifecycle_types.rs?raw';
import lspRefactoringTypesRs from '../../crates/lsp_client/src/refactoring/refactoring_types.rs?raw';
import lspServersTypesRs from '../../crates/lsp_client/src/servers/servers_types.rs?raw';

import terminalOsc133EngineRs from '../../crates/terminal_pty/src/osc133/osc133_engine.rs?raw';
import terminalGridTypesRs from '../../crates/terminal_pty/src/grid/grid_types.rs?raw';
import terminalShellIntegrationTypesRs from '../../crates/terminal_pty/src/shell_integration/shell_integration_types.rs?raw';
import gitHistoryTypesRs from '../../crates/git_vcs_engine/src/history/history_types.rs?raw';
import gitHooksTypesRs from '../../crates/git_vcs_engine/src/hooks/hooks_types.rs?raw';

import mcpHostConfigRs from '../../crates/mcp_ecosystem/src/host/host_config.rs?raw';
import mcpVaultConfigRs from '../../crates/mcp_ecosystem/src/vault/vault_config.rs?raw';
import editorSearchReplacePlanRs from '../../crates/editor_core/src/search/replace_plan.rs?raw';
import editorHistoryTimeCoalesceRs from '../../crates/editor_core/src/history/time_coalesce.rs?raw';
import editorEncodingBomStripRs from '../../crates/editor_core/src/encoding/bom_strip.rs?raw';

import gpuiRendererConfigRs from '../../crates/gpui_shell/src/renderer/renderer_config.rs?raw';
import gpuiShadersConfigRs from '../../crates/gpui_shell/src/shaders/shaders_config.rs?raw';
import gpuiTaffyLayoutConfigRs from '../../crates/gpui_shell/src/taffy_layout/taffy_layout_config.rs?raw';
import gpuiElementsTypesRs from '../../crates/gpui_shell/src/elements/elements_types.rs?raw';
import gpuiWindowConfigRs from '../../crates/gpui_shell/src/window/window_config.rs?raw';

import gpuiInputConfigRs from '../../crates/gpui_shell/src/input/input_config.rs?raw';
import gpuiFocusConfigRs from '../../crates/gpui_shell/src/focus/focus_config.rs?raw';
import gpuiThemeConfigRs from '../../crates/gpui_shell/src/theme/theme_config.rs?raw';
import gpuiMissionControlConfigRs from '../../crates/gpui_shell/src/mission_control/mission_control_config.rs?raw';
import gpuiArtifactViewerConfigRs from '../../crates/gpui_shell/src/artifact_viewer/artifact_viewer_config.rs?raw';

import agentSchedulerConfigRs from '../../crates/agent_orchestrator/src/scheduler/scheduler_config.rs?raw';
import agentSubagentsConfigRs from '../../crates/agent_orchestrator/src/subagents/subagents_config.rs?raw';
import agentArchitectConfigRs from '../../crates/agent_orchestrator/src/architect/architect_config.rs?raw';
import agentCoderConfigRs from '../../crates/agent_orchestrator/src/coder/coder_config.rs?raw';
import agentReviewerConfigRs from '../../crates/agent_orchestrator/src/reviewer/reviewer_config.rs?raw';

import agentTesterTypesRs from '../../crates/agent_orchestrator/src/tester/tester_types.rs?raw';
import agentArtifactsTypesRs from '../../crates/agent_orchestrator/src/artifacts/artifacts_types.rs?raw';
import agentMemoryConfigRs from '../../crates/agent_orchestrator/src/memory/memory_config.rs?raw';
import agentToolsConfigRs from '../../crates/agent_orchestrator/src/tools/tools_config.rs?raw';
import intelligenceCacheTypesRs from '../../crates/codebase_intelligence/src/cache/cache_types.rs?raw';

import intelligencePageRankConfigRs from '../../crates/codebase_intelligence/src/pagerank/pagerank_config.rs?raw';
import intelligenceAstChunkerConfigRs from '../../crates/codebase_intelligence/src/ast_chunker/ast_chunker_config.rs?raw';
import intelligenceBm25ConfigRs from '../../crates/codebase_intelligence/src/bm25/bm25_config.rs?raw';
import intelligenceVectorIndexConfigRs from '../../crates/codebase_intelligence/src/vector_index/vector_index_config.rs?raw';
import intelligenceHybridSearchConfigRs from '../../crates/codebase_intelligence/src/hybrid_search/hybrid_search_config.rs?raw';

import lspJsonRpcConfigRs from '../../crates/lsp_client/src/jsonrpc/jsonrpc_config.rs?raw';
import lspProtocolTypesRs from '../../crates/lsp_client/src/protocol/protocol_types.rs?raw';
import lspLifecycleConfigRs from '../../crates/lsp_client/src/lifecycle/lifecycle_config.rs?raw';
import lspDiagnosticsConfigRs from '../../crates/lsp_client/src/diagnostics/diagnostics_config.rs?raw';
import lspCompletionConfigRs from '../../crates/lsp_client/src/completion/completion_config.rs?raw';

import browserChromiumConfigRs from '../../crates/browser_subagent/src/chromium/chromium_config.rs?raw';
import browserAxTreeConfigRs from '../../crates/browser_subagent/src/ax_tree/ax_tree_config.rs?raw';
import browserSomAnnotatorConfigRs from '../../crates/browser_subagent/src/som_annotator/som_annotator_config.rs?raw';
import browserActionsConfigRs from '../../crates/browser_subagent/src/actions/actions_config.rs?raw';
import browserScreencastTypesRs from '../../crates/browser_subagent/src/screencast/screencast_types.rs?raw';

import terminalPtyConfigRs from '../../crates/terminal_pty/src/pty/pty_config.rs?raw';
import terminalGridConfigRs from '../../crates/terminal_pty/src/grid/grid_config.rs?raw';
import terminalOsc133ConfigRs from '../../crates/terminal_pty/src/osc133/osc133_config.rs?raw';
import gitRepoConfigRs from '../../crates/git_vcs_engine/src/repo/repo_config.rs?raw';
import gitWorktreesConfigRs from '../../crates/git_vcs_engine/src/worktrees/worktrees_config.rs?raw';

import mcpStdioTransportConfigRs from '../../crates/mcp_ecosystem/src/stdio_transport/stdio_transport_config.rs?raw';
import mcpHttpSseConfigRs from '../../crates/mcp_ecosystem/src/http_sse/http_sse_config.rs?raw';
import mcpRegistryConfigRs from '../../crates/mcp_ecosystem/src/registry/registry_config.rs?raw';
import llmRouterProviderTraitRs from '../../crates/llm_router/src/router/provider_trait.rs?raw';
import llmRouterMetricsRs from '../../crates/llm_router/src/router/metrics.rs?raw';

import securityOsSandboxStateRs from '../../crates/security_sandbox/src/os_sandbox/os_sandbox_state.rs?raw';
import securityPathJailPolicyRs from '../../crates/security_sandbox/src/path_jail/path_jail_policy.rs?raw';
import securitySecretRedactorPemRs from '../../crates/security_sandbox/src/secret_redactor/secret_redactor_pem.rs?raw';
import editorRopePointRs from '../../crates/editor_core/src/rope/point.rs?raw';
import editorRopeRangeRs from '../../crates/editor_core/src/rope/range.rs?raw';

export interface ImplementedFileMeta {
  sliceLabel: string;
  content: string;
}

const ENTRIES: Record<string, ImplementedFileMeta> = {
  'crates/llm_router/Cargo.toml': { sliceLabel: 'Slice 1 implemented', content: llmRouterCargoToml },
  'crates/llm_router/src/lib.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterLibRs },
  'crates/llm_router/src/error.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterErrorRs },
  'crates/llm_router/src/router/router.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterRouterRs },
  'crates/llm_router/src/llamacpp/llamacpp_client.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterLlamaCppClientRs },
  'crates/llm_router/src/llamacpp/gbnf_compiler.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterGbnfCompilerRs },
  'crates/llm_router/src/llamacpp/kv_slot_pool.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterKvSlotPoolRs },
  'crates/llm_router/src/streaming/event_stream.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterEventStreamRs },
  'crates/llm_router/src/budget/token_budget.rs': { sliceLabel: 'Slice 1 implemented', content: llmRouterTokenBudgetRs },

  'crates/agent_orchestrator/Cargo.toml': { sliceLabel: 'Slice 2 implemented', content: agentCargoToml },
  'crates/agent_orchestrator/src/lib.rs': { sliceLabel: 'Slice 2 implemented', content: agentLibRs },
  'crates/agent_orchestrator/src/error.rs': { sliceLabel: 'Slice 2 implemented', content: agentErrorRs },
  'crates/agent_orchestrator/src/planner/planner_engine.rs': { sliceLabel: 'Slice 2 implemented', content: agentPlannerEngineRs },
  'crates/agent_orchestrator/src/dag/dag_engine.rs': { sliceLabel: 'Slice 2 implemented', content: agentDagEngineRs },
  'crates/agent_orchestrator/src/scheduler/scheduler_executor.rs': { sliceLabel: 'Slice 2 implemented', content: agentSchedulerExecutorRs },
  'crates/security_sandbox/src/bash_ast/bash_ast_parser.rs': { sliceLabel: 'Slice 2 implemented', content: securityBashAstParserRs },
  'crates/mcp_ecosystem/src/host/host_engine.rs': { sliceLabel: 'Slice 2 implemented', content: mcpHostEngineRs },

  'crates/editor_core/src/rope/buffer.rs': { sliceLabel: 'Slice 3 implemented', content: editorRopeBufferRs },
  'crates/editor_core/src/btree/sum_tree.rs': { sliceLabel: 'Slice 3 implemented', content: editorBtreeSumTreeRs },
  'crates/editor_core/src/diff/histogram.rs': { sliceLabel: 'Slice 3 implemented', content: editorDiffHistogramRs },
  'crates/codebase_intelligence/src/pagerank/pagerank_engine.rs': { sliceLabel: 'Slice 3 implemented', content: intelligencePagerankEngineRs },
  'crates/lsp_client/src/jsonrpc/jsonrpc_codec.rs': { sliceLabel: 'Slice 3 implemented', content: lspJsonRpcCodecRs },

  'crates/gpui_shell/src/renderer/renderer_engine.rs': { sliceLabel: 'Slice 4 implemented', content: gpuiRendererEngineRs },
  'crates/gpui_shell/src/taffy_layout/taffy_layout_engine.rs': { sliceLabel: 'Slice 4 implemented', content: gpuiTaffyLayoutEngineRs },
  'crates/gpui_shell/src/mission_control/mission_control_state.rs': { sliceLabel: 'Slice 4 implemented', content: gpuiMissionControlStateRs },
  'crates/terminal_pty/src/osc133/osc133_parser.rs': { sliceLabel: 'Slice 4 implemented', content: terminalOsc133ParserRs },
  'crates/browser_subagent/src/cdp/cdp_protocol.rs': { sliceLabel: 'Slice 4 implemented', content: browserCdpProtocolRs },

  'crates/git_vcs_engine/src/checkpoints/checkpoints_engine.rs': { sliceLabel: 'Slice 5 implemented', content: gitCheckpointsEngineRs },
  'crates/git_vcs_engine/src/worktrees/worktrees_engine.rs': { sliceLabel: 'Slice 5 implemented', content: gitWorktreesEngineRs },
  'crates/security_sandbox/src/path_jail/path_jail_validator.rs': { sliceLabel: 'Slice 5 implemented', content: securityPathJailValidatorRs },
  'crates/security_sandbox/src/secret_redactor/secret_redactor_filter.rs': { sliceLabel: 'Slice 5 implemented', content: securitySecretRedactorFilterRs },
  'crates/telemetry_replay/src/recorder/recorder_engine.rs': { sliceLabel: 'Slice 5 implemented', content: telemetryRecorderEngineRs },

  'crates/llm_router/src/anthropic/anthropic_client.rs': { sliceLabel: 'Slice 6 implemented', content: llmRouterAnthropicClientRs },
  'crates/llm_router/src/openai/openai_client.rs': { sliceLabel: 'Slice 6 implemented', content: llmRouterOpenAiClientRs },
  'crates/llm_router/src/gemini/gemini_client.rs': { sliceLabel: 'Slice 6 implemented', content: llmRouterGeminiClientRs },
  'crates/agent_orchestrator/src/self_correction/self_correction_engine.rs': { sliceLabel: 'Slice 6 implemented', content: agentSelfCorrectionEngineRs },
  'crates/browser_subagent/src/som_annotator/som_annotator_engine.rs': { sliceLabel: 'Slice 6 implemented', content: browserSomAnnotatorEngineRs },

  'crates/codebase_intelligence/src/hybrid_search/hybrid_search_engine.rs': { sliceLabel: 'Slice 7 implemented', content: intelligenceHybridSearchEngineRs },
  'crates/editor_core/src/ghost_text/inline_completion.rs': { sliceLabel: 'Slice 7 implemented', content: editorInlineCompletionRs },
  'crates/terminal_pty/src/hang_detector/hang_detector_engine.rs': { sliceLabel: 'Slice 7 implemented', content: terminalHangDetectorEngineRs },
  'crates/lsp_client/src/diagnostics/diagnostics_store.rs': { sliceLabel: 'Slice 7 implemented', content: lspDiagnosticsStoreRs },

  'crates/editor_core/src/multibuffer/multibuffer.rs': { sliceLabel: 'Slice 8 implemented', content: editorMultibufferRs },
  'crates/codebase_intelligence/src/repomap/repomap_engine.rs': { sliceLabel: 'Slice 8 implemented', content: intelligenceRepomapEngineRs },
  'crates/telemetry_replay/src/replay/replay_engine.rs': { sliceLabel: 'Slice 8 implemented', content: telemetryReplayEngineRs },
  'crates/agent_orchestrator/src/memory/memory_store.rs': { sliceLabel: 'Slice 8 implemented', content: agentMemoryStoreRs },
  'crates/mcp_ecosystem/src/oauth_pkce/oauth_pkce_engine.rs': { sliceLabel: 'Slice 8 implemented', content: mcpOauthPkceEngineRs },

  'crates/editor_core/src/history/undo_stack.rs': { sliceLabel: 'Slice 9 implemented', content: editorUndoStackRs },
  'crates/editor_core/src/cursor/cursor_set.rs': { sliceLabel: 'Slice 9 implemented', content: editorCursorSetRs },
  'crates/codebase_intelligence/src/symbol_graph/symbol_graph_engine.rs': { sliceLabel: 'Slice 9 implemented', content: intelligenceSymbolGraphEngineRs },
  'crates/gpui_shell/src/artifact_viewer/artifact_viewer_state.rs': { sliceLabel: 'Slice 9 implemented', content: gpuiArtifactViewerStateRs },
  'crates/telemetry_replay/src/eval_harness/eval_harness_engine.rs': { sliceLabel: 'Slice 9 implemented', content: telemetryEvalHarnessEngineRs },

  'crates/editor_core/src/folding/fold_map.rs': { sliceLabel: 'Slice 10 implemented', content: editorFoldMapRs },
  'crates/editor_core/src/search/literal_search.rs': { sliceLabel: 'Slice 10 implemented', content: editorLiteralSearchRs },
  'crates/codebase_intelligence/src/ast_chunker/ast_chunker_engine.rs': { sliceLabel: 'Slice 10 implemented', content: intelligenceAstChunkerEngineRs },
  'crates/mcp_ecosystem/src/schema_sanitizer/schema_sanitizer_engine.rs': { sliceLabel: 'Slice 10 implemented', content: mcpSchemaSanitizerEngineRs },
  'crates/browser_subagent/src/ax_tree/ax_tree_engine.rs': { sliceLabel: 'Slice 10 implemented', content: browserAxTreeEngineRs },

  'crates/editor_core/src/encoding/line_ending.rs': { sliceLabel: 'Slice 11 implemented', content: editorLineEndingRs },
  'crates/editor_core/src/layout_map/wrap_map.rs': { sliceLabel: 'Slice 11 implemented', content: editorWrapMapRs },
  'crates/codebase_intelligence/src/quantization/quantization_engine.rs': { sliceLabel: 'Slice 11 implemented', content: intelligenceQuantizationEngineRs },
  'crates/git_vcs_engine/src/diff_engine/diff_engine_engine.rs': { sliceLabel: 'Slice 11 implemented', content: gitDiffEngineRs },
  'crates/mcp_ecosystem/src/registry/registry_engine.rs': { sliceLabel: 'Slice 11 implemented', content: mcpRegistryEngineRs },

  'crates/editor_core/src/diagnostics/diagnostic_set.rs': { sliceLabel: 'Slice 12 implemented', content: editorDiagnosticSetRs },
  'crates/editor_core/src/gutter/gutter_model.rs': { sliceLabel: 'Slice 12 implemented', content: editorGutterModelRs },
  'crates/gpui_shell/src/keybindings/keybindings_engine.rs': { sliceLabel: 'Slice 12 implemented', content: gpuiKeybindingsEngineRs },
  'crates/terminal_pty/src/multiplexer/multiplexer_engine.rs': { sliceLabel: 'Slice 12 implemented', content: terminalMultiplexerEngineRs },
  'crates/agent_orchestrator/src/tools/tools_engine.rs': { sliceLabel: 'Slice 12 implemented', content: agentToolsEngineRs },

  'crates/editor_core/src/selection/selection_set.rs': { sliceLabel: 'Slice 13 implemented', content: editorSelectionSetRs },
  'crates/gpui_shell/src/focus/focus_engine.rs': { sliceLabel: 'Slice 13 implemented', content: gpuiFocusEngineRs },
  'crates/security_sandbox/src/os_sandbox/os_sandbox_engine.rs': { sliceLabel: 'Slice 13 implemented', content: securityOsSandboxEngineRs },
  'crates/git_vcs_engine/src/hooks/hooks_engine.rs': { sliceLabel: 'Slice 13 implemented', content: gitHooksEngineRs },
  'crates/agent_orchestrator/src/artifacts/artifacts_engine.rs': { sliceLabel: 'Slice 13 implemented', content: agentArtifactsEngineRs },

  'crates/editor_core/src/syntax/highlight_map.rs': { sliceLabel: 'Slice 14 implemented', content: editorHighlightMapRs },
  'crates/gpui_shell/src/theme/theme_engine.rs': { sliceLabel: 'Slice 14 implemented', content: gpuiThemeEngineRs },
  'crates/mcp_ecosystem/src/vault/vault_engine.rs': { sliceLabel: 'Slice 14 implemented', content: mcpVaultEngineRs },
  'crates/lsp_client/src/lifecycle/lifecycle_engine.rs': { sliceLabel: 'Slice 14 implemented', content: lspLifecycleEngineRs },
  'crates/browser_subagent/src/qa_runner/qa_runner_engine.rs': { sliceLabel: 'Slice 14 implemented', content: browserQaRunnerEngineRs },

  'crates/gpui_shell/src/panels/panels_engine.rs': { sliceLabel: 'Slice 15 implemented', content: gpuiPanelsEngineRs },
  'crates/agent_orchestrator/src/subagents/subagents_engine.rs': { sliceLabel: 'Slice 15 implemented', content: agentSubagentsEngineRs },
  'crates/codebase_intelligence/src/vector_index/vector_index_engine.rs': { sliceLabel: 'Slice 15 implemented', content: intelligenceVectorIndexEngineRs },
  'crates/lsp_client/src/servers/servers_engine.rs': { sliceLabel: 'Slice 15 implemented', content: lspServersEngineRs },
  'crates/browser_subagent/src/screencast/screencast_engine.rs': { sliceLabel: 'Slice 15 implemented', content: browserScreencastEngineRs },

  'crates/editor_core/src/treesitter/incremental_edit.rs': { sliceLabel: 'Slice 16 implemented', content: editorIncrementalEditRs },
  'crates/gpui_shell/src/markdown/markdown_engine.rs': { sliceLabel: 'Slice 16 implemented', content: gpuiMarkdownEngineRs },
  'crates/terminal_pty/src/shell_integration/shell_integration_engine.rs': { sliceLabel: 'Slice 16 implemented', content: terminalShellIntegrationEngineRs },
  'crates/codebase_intelligence/src/indexing/indexing_engine.rs': { sliceLabel: 'Slice 16 implemented', content: intelligenceIndexingEngineRs },
  'crates/mcp_ecosystem/src/stdio_transport/stdio_transport_engine.rs': { sliceLabel: 'Slice 16 implemented', content: mcpStdioTransportEngineRs },

  'crates/gpui_shell/src/mermaid/mermaid_engine.rs': { sliceLabel: 'Slice 17 implemented', content: gpuiMermaidEngineRs },
  'crates/gpui_shell/src/comments/comments_engine.rs': { sliceLabel: 'Slice 17 implemented', content: gpuiCommentsEngineRs },
  'crates/mcp_ecosystem/src/http_sse/http_sse_engine.rs': { sliceLabel: 'Slice 17 implemented', content: mcpHttpSseEngineRs },
  'crates/browser_subagent/src/actions/actions_engine.rs': { sliceLabel: 'Slice 17 implemented', content: browserActionsEngineRs },
  'crates/git_vcs_engine/src/history/history_engine.rs': { sliceLabel: 'Slice 17 implemented', content: gitHistoryEngineRs },

  'crates/codebase_intelligence/src/cache/cache_engine.rs': { sliceLabel: 'Slice 18 implemented', content: intelligenceCacheEngineRs },
  'crates/codebase_intelligence/src/languages/languages_engine.rs': { sliceLabel: 'Slice 18 implemented', content: intelligenceLanguagesEngineRs },
  'crates/git_vcs_engine/src/repo/repo_engine.rs': { sliceLabel: 'Slice 18 implemented', content: gitRepoEngineRs },
  'crates/lsp_client/src/completion/completion_engine.rs': { sliceLabel: 'Slice 18 implemented', content: lspCompletionEngineRs },
  'crates/browser_subagent/src/network/network_engine.rs': { sliceLabel: 'Slice 18 implemented', content: browserNetworkEngineRs },

  'crates/codebase_intelligence/src/bm25/bm25_engine.rs': { sliceLabel: 'Slice 19 implemented', content: intelligenceBm25EngineRs },
  'crates/gpui_shell/src/window/window_engine.rs': { sliceLabel: 'Slice 19 implemented', content: gpuiWindowEngineRs },
  'crates/lsp_client/src/navigation/navigation_engine.rs': { sliceLabel: 'Slice 19 implemented', content: lspNavigationEngineRs },
  'crates/terminal_pty/src/grid/grid_engine.rs': { sliceLabel: 'Slice 19 implemented', content: terminalGridEngineRs },
  'crates/agent_orchestrator/src/architect/architect_engine.rs': { sliceLabel: 'Slice 19 implemented', content: agentArchitectEngineRs },

  'crates/agent_orchestrator/src/coder/coder_engine.rs': { sliceLabel: 'Slice 20 implemented', content: agentCoderEngineRs },
  'crates/agent_orchestrator/src/reviewer/reviewer_engine.rs': { sliceLabel: 'Slice 20 implemented', content: agentReviewerEngineRs },
  'crates/agent_orchestrator/src/tester/tester_engine.rs': { sliceLabel: 'Slice 20 implemented', content: agentTesterEngineRs },
  'crates/lsp_client/src/refactoring/refactoring_engine.rs': { sliceLabel: 'Slice 20 implemented', content: lspRefactoringEngineRs },
  'crates/browser_subagent/src/chromium/chromium_engine.rs': { sliceLabel: 'Slice 20 implemented', content: browserChromiumEngineRs },

  'crates/gpui_shell/src/input/input_engine.rs': { sliceLabel: 'Slice 21 implemented', content: gpuiInputEngineRs },
  'crates/gpui_shell/src/elements/elements_engine.rs': { sliceLabel: 'Slice 21 implemented', content: gpuiElementsEngineRs },
  'crates/gpui_shell/src/shaders/shaders_engine.rs': { sliceLabel: 'Slice 21 implemented', content: gpuiShadersEngineRs },
  'crates/lsp_client/src/transport/transport_engine.rs': { sliceLabel: 'Slice 21 implemented', content: lspTransportEngineRs },
  'crates/terminal_pty/src/pty/pty_engine.rs': { sliceLabel: 'Slice 21 implemented', content: terminalPtyEngineRs },

  'crates/lsp_client/src/protocol/protocol_engine.rs': { sliceLabel: 'Slice 22 implemented', content: lspProtocolEngineRs },
  'crates/terminal_pty/src/rendering/rendering_engine.rs': { sliceLabel: 'Slice 22 implemented', content: terminalRenderingEngineRs },
  'crates/editor_core/src/rope/chunk.rs': { sliceLabel: 'Slice 22 implemented', content: editorRopeChunkRs },
  'crates/editor_core/src/rope/snapshot.rs': { sliceLabel: 'Slice 22 implemented', content: editorRopeSnapshotRs },
  'crates/editor_core/src/diff/myers.rs': { sliceLabel: 'Slice 22 implemented', content: editorDiffMyersRs },

  'crates/editor_core/src/diff/patience.rs': { sliceLabel: 'Slice 23 implemented', content: editorDiffPatienceRs },
  'crates/editor_core/src/rope/line_index.rs': { sliceLabel: 'Slice 23 implemented', content: editorRopeLineIndexRs },
  'crates/editor_core/src/btree/node.rs': { sliceLabel: 'Slice 23 implemented', content: editorBtreeNodeRs },
  'crates/editor_core/src/btree/cursor.rs': { sliceLabel: 'Slice 23 implemented', content: editorBtreeCursorRs },
  'crates/editor_core/src/history/transaction.rs': { sliceLabel: 'Slice 23 implemented', content: editorHistoryTransactionRs },

  'crates/llm_router/src/streaming/delta_aggregator.rs': { sliceLabel: 'Slice 24 implemented', content: llmDeltaAggregatorRs },
  'crates/llm_router/src/streaming/tool_call_buffer.rs': { sliceLabel: 'Slice 24 implemented', content: llmToolCallBufferRs },
  'crates/agent_orchestrator/src/dag/dag_types.rs': { sliceLabel: 'Slice 24 implemented', content: agentDagTypesRs },
  'crates/security_sandbox/src/bash_ast/bash_ast_policy.rs': { sliceLabel: 'Slice 24 implemented', content: securityBashAstPolicyRs },
  'crates/git_vcs_engine/src/checkpoints/checkpoints_config.rs': { sliceLabel: 'Slice 24 implemented', content: gitCheckpointsConfigRs },

  'crates/telemetry_replay/src/recorder/recorder_types.rs': { sliceLabel: 'Slice 25 implemented', content: telemetryRecorderTypesRs },
  'crates/telemetry_replay/src/replay/replay_types.rs': { sliceLabel: 'Slice 25 implemented', content: telemetryReplayTypesRs },
  'crates/mcp_ecosystem/src/host/host_types.rs': { sliceLabel: 'Slice 25 implemented', content: mcpHostTypesRs },
  'crates/browser_subagent/src/cdp/cdp_session.rs': { sliceLabel: 'Slice 25 implemented', content: browserCdpSessionRs },
  'crates/codebase_intelligence/src/pagerank/pagerank_types.rs': { sliceLabel: 'Slice 25 implemented', content: intelligencePagerankTypesRs },

  'crates/llm_router/src/budget/cost_table.rs': { sliceLabel: 'Slice 26 implemented', content: llmBudgetCostTableRs },
  'crates/llm_router/src/budget/spend_ledger.rs': { sliceLabel: 'Slice 26 implemented', content: llmBudgetSpendLedgerRs },
  'crates/editor_core/src/search/query.rs': { sliceLabel: 'Slice 26 implemented', content: editorSearchQueryRs },
  'crates/editor_core/src/cursor/movement.rs': { sliceLabel: 'Slice 26 implemented', content: editorCursorMovementRs },
  'crates/editor_core/src/folding/fold_range.rs': { sliceLabel: 'Slice 26 implemented', content: editorFoldingFoldRangeRs },

  'crates/llm_router/src/llamacpp/completion_req.rs': { sliceLabel: 'Slice 27 implemented', content: llmLlamaCppReqRs },
  'crates/llm_router/src/llamacpp/completion_resp.rs': { sliceLabel: 'Slice 27 implemented', content: llmLlamaCppRespRs },
  'crates/editor_core/src/selection/range_ops.rs': { sliceLabel: 'Slice 27 implemented', content: editorSelectionRangeOpsRs },
  'crates/editor_core/src/encoding/bom_detect.rs': { sliceLabel: 'Slice 27 implemented', content: editorEncodingBomDetectRs },
  'crates/gpui_shell/src/renderer/renderer_types.rs': { sliceLabel: 'Slice 27 implemented', content: gpuiRendererTypesRs },

  'crates/editor_core/src/ghost_text/suggestion.rs': { sliceLabel: 'Slice 28 implemented', content: editorGhostSuggestionRs },
  'crates/editor_core/src/layout_map/tab_map.rs': { sliceLabel: 'Slice 28 implemented', content: editorLayoutTabMapRs },
  'crates/editor_core/src/syntax/theme_scope.rs': { sliceLabel: 'Slice 28 implemented', content: editorSyntaxThemeScopeRs },
  'crates/editor_core/src/treesitter/parser_pool.rs': { sliceLabel: 'Slice 28 implemented', content: editorTreesitterParserPoolRs },
  'crates/agent_orchestrator/src/planner/planner_types.rs': { sliceLabel: 'Slice 28 implemented', content: agentPlannerTypesRs },

  'crates/llm_router/src/anthropic/messages_req.rs': { sliceLabel: 'Slice 29 implemented', content: llmAnthropicMessagesReqRs },
  'crates/llm_router/src/openai/responses_req.rs': { sliceLabel: 'Slice 29 implemented', content: llmOpenAiResponsesReqRs },
  'crates/llm_router/src/gemini/generate_req.rs': { sliceLabel: 'Slice 29 implemented', content: llmGeminiGenerateReqRs },
  'crates/security_sandbox/src/path_jail/path_jail_symlink.rs': { sliceLabel: 'Slice 29 implemented', content: securityPathJailSymlinkRs },
  'crates/security_sandbox/src/secret_redactor/secret_redactor_entropy.rs': { sliceLabel: 'Slice 29 implemented', content: securitySecretRedactorEntropyRs },

  'crates/llm_router/src/anthropic/messages_resp.rs': { sliceLabel: 'Slice 30 implemented', content: llmAnthropicMessagesRespRs },
  'crates/llm_router/src/openai/responses_resp.rs': { sliceLabel: 'Slice 30 implemented', content: llmOpenAiResponsesRespRs },
  'crates/llm_router/src/gemini/generate_resp.rs': { sliceLabel: 'Slice 30 implemented', content: llmGeminiGenerateRespRs },
  'crates/security_sandbox/src/path_jail/path_jail_config.rs': { sliceLabel: 'Slice 30 implemented', content: securityPathJailConfigRs },
  'crates/security_sandbox/src/secret_redactor/secret_redactor_config.rs': { sliceLabel: 'Slice 30 implemented', content: securitySecretRedactorConfigRs },

  'crates/llm_router/src/streaming/sse_framer.rs': { sliceLabel: 'Slice 31 implemented', content: llmStreamingSseFramerRs },
  'crates/llm_router/src/router/circuit_breaker.rs': { sliceLabel: 'Slice 31 implemented', content: llmRouterCircuitBreakerRs },
  'crates/security_sandbox/src/bash_ast/bash_ast_types.rs': { sliceLabel: 'Slice 31 implemented', content: securityBashAstTypesRs },
  'crates/security_sandbox/src/bash_ast/bash_ast_rules.rs': { sliceLabel: 'Slice 31 implemented', content: securityBashAstRulesRs },
  'crates/editor_core/src/diagnostics/diagnostic.rs': { sliceLabel: 'Slice 31 implemented', content: editorDiagnosticRs },

  'crates/llm_router/src/router/fallback_chain.rs': { sliceLabel: 'Slice 32 implemented', content: llmRouterFallbackChainRs },
  'crates/llm_router/src/router/retry_backoff.rs': { sliceLabel: 'Slice 32 implemented', content: llmRouterRetryBackoffRs },
  'crates/editor_core/src/multibuffer/excerpt.rs': { sliceLabel: 'Slice 32 implemented', content: editorMultibufferExcerptRs },
  'crates/editor_core/src/cursor/word_boundary.rs': { sliceLabel: 'Slice 32 implemented', content: editorCursorWordBoundaryRs },
  'crates/editor_core/src/diff/hunk.rs': { sliceLabel: 'Slice 32 implemented', content: editorDiffHunkRs },

  'crates/llm_router/src/router/model_registry.rs': { sliceLabel: 'Slice 33 implemented', content: llmRouterModelRegistryRs },
  'crates/llm_router/src/router/routing_policy.rs': { sliceLabel: 'Slice 33 implemented', content: llmRouterRoutingPolicyRs },
  'crates/editor_core/src/ghost_text/ghost_state.rs': { sliceLabel: 'Slice 33 implemented', content: editorGhostStateRs },
  'crates/editor_core/src/treesitter/tree_store.rs': { sliceLabel: 'Slice 33 implemented', content: editorTreesitterTreeStoreRs },
  'crates/security_sandbox/src/os_sandbox/os_sandbox_config.rs': { sliceLabel: 'Slice 33 implemented', content: securityOsSandboxConfigRs },

  'crates/llm_router/src/budget/context_window.rs': { sliceLabel: 'Slice 34 implemented', content: llmBudgetContextWindowRs },
  'crates/llm_router/src/budget/pruning_policy.rs': { sliceLabel: 'Slice 34 implemented', content: llmBudgetPruningPolicyRs },
  'crates/editor_core/src/rope/edit_batch.rs': { sliceLabel: 'Slice 34 implemented', content: editorRopeEditBatchRs },
  'crates/editor_core/src/gutter/line_number.rs': { sliceLabel: 'Slice 34 implemented', content: editorGutterLineNumberRs },
  'crates/agent_orchestrator/src/self_correction/self_correction_types.rs': { sliceLabel: 'Slice 34 implemented', content: agentSelfCorrectionTypesRs },

  'crates/llm_router/src/llamacpp/gbnf_grammar.rs': { sliceLabel: 'Slice 35 implemented', content: llmLlamaCppGbnfGrammarRs },
  'crates/llm_router/src/streaming/utf8_line_buf.rs': { sliceLabel: 'Slice 35 implemented', content: llmStreamingUtf8LineBufRs },
  'crates/editor_core/src/layout_map/display_map.rs': { sliceLabel: 'Slice 35 implemented', content: editorLayoutDisplayMapRs },
  'crates/editor_core/src/encoding/utf16_codec.rs': { sliceLabel: 'Slice 35 implemented', content: editorEncodingUtf16CodecRs },
  'crates/agent_orchestrator/src/tools/tools_types.rs': { sliceLabel: 'Slice 35 implemented', content: agentToolsTypesRs },

  'crates/llm_router/src/llamacpp/sampling_params.rs': { sliceLabel: 'Slice 36 implemented', content: llmLlamaCppSamplingParamsRs },
  'crates/editor_core/src/search/regex_search.rs': { sliceLabel: 'Slice 36 implemented', content: editorSearchRegexSearchRs },
  'crates/editor_core/src/btree/split.rs': { sliceLabel: 'Slice 36 implemented', content: editorBtreeSplitRs },
  'crates/editor_core/src/history/redo_stack.rs': { sliceLabel: 'Slice 36 implemented', content: editorHistoryRedoStackRs },
  'crates/agent_orchestrator/src/memory/memory_types.rs': { sliceLabel: 'Slice 36 implemented', content: agentMemoryTypesRs },

  'crates/editor_core/src/rope/rope_metrics.rs': { sliceLabel: 'Slice 37 implemented', content: editorRopeMetricsRs },
  'crates/codebase_intelligence/src/symbol_graph/symbol_graph_types.rs': { sliceLabel: 'Slice 37 implemented', content: intelligenceSymbolGraphTypesRs },
  'crates/git_vcs_engine/src/diff_engine/diff_engine_types.rs': { sliceLabel: 'Slice 37 implemented', content: gitDiffEngineTypesRs },
  'crates/mcp_ecosystem/src/vault/vault_types.rs': { sliceLabel: 'Slice 37 implemented', content: mcpVaultTypesRs },
  'crates/terminal_pty/src/osc133/osc133_types.rs': { sliceLabel: 'Slice 37 implemented', content: terminalOsc133TypesRs },

  'crates/lsp_client/src/jsonrpc/jsonrpc_types.rs': { sliceLabel: 'Slice 38 implemented', content: lspJsonRpcTypesRs },
  'crates/browser_subagent/src/ax_tree/ax_tree_types.rs': { sliceLabel: 'Slice 38 implemented', content: browserAxTreeTypesRs },
  'crates/gpui_shell/src/mission_control/mission_control_types.rs': { sliceLabel: 'Slice 38 implemented', content: gpuiMissionControlTypesRs },
  'crates/telemetry_replay/src/eval_harness/eval_harness_types.rs': { sliceLabel: 'Slice 38 implemented', content: telemetryEvalHarnessTypesRs },
  'crates/agent_orchestrator/src/scheduler/scheduler_types.rs': { sliceLabel: 'Slice 38 implemented', content: agentSchedulerTypesRs },

  'crates/editor_core/src/cursor/column_memory.rs': { sliceLabel: 'Slice 39 implemented', content: editorCursorColumnMemoryRs },
  'crates/editor_core/src/multibuffer/excerpt_map.rs': { sliceLabel: 'Slice 39 implemented', content: editorMultibufferExcerptMapRs },
  'crates/gpui_shell/src/artifact_viewer/artifact_viewer_types.rs': { sliceLabel: 'Slice 39 implemented', content: gpuiArtifactViewerTypesRs },
  'crates/browser_subagent/src/som_annotator/som_annotator_types.rs': { sliceLabel: 'Slice 39 implemented', content: browserSomAnnotatorTypesRs },
  'crates/codebase_intelligence/src/hybrid_search/hybrid_search_types.rs': { sliceLabel: 'Slice 39 implemented', content: intelligenceHybridSearchTypesRs },

  'crates/git_vcs_engine/src/worktrees/worktrees_types.rs': { sliceLabel: 'Slice 40 implemented', content: gitWorktreesTypesRs },
  'crates/mcp_ecosystem/src/oauth_pkce/oauth_pkce_types.rs': { sliceLabel: 'Slice 40 implemented', content: mcpOauthPkceTypesRs },
  'crates/terminal_pty/src/hang_detector/hang_detector_types.rs': { sliceLabel: 'Slice 40 implemented', content: terminalHangDetectorTypesRs },
  'crates/lsp_client/src/diagnostics/diagnostics_types.rs': { sliceLabel: 'Slice 40 implemented', content: lspDiagnosticsTypesRs },
  'crates/editor_core/src/folding/fold_region.rs': { sliceLabel: 'Slice 40 implemented', content: editorFoldRegionRs },

  'crates/editor_core/src/diff/unified_patch.rs': { sliceLabel: 'Slice 41 implemented', content: editorDiffUnifiedPatchRs },
  'crates/editor_core/src/ghost_text/prefix_match.rs': { sliceLabel: 'Slice 41 implemented', content: editorGhostPrefixMatchRs },
  'crates/codebase_intelligence/src/repomap/repomap_types.rs': { sliceLabel: 'Slice 41 implemented', content: intelligenceRepomapTypesRs },
  'crates/mcp_ecosystem/src/schema_sanitizer/schema_sanitizer_types.rs': { sliceLabel: 'Slice 41 implemented', content: mcpSchemaSanitizerTypesRs },
  'crates/gpui_shell/src/keybindings/keybindings_types.rs': { sliceLabel: 'Slice 41 implemented', content: gpuiKeybindingsTypesRs },

  'crates/llm_router/src/router/slot_affinity.rs': { sliceLabel: 'Slice 42 implemented', content: llmRouterSlotAffinityRs },
  'crates/llm_router/src/router/latency_tracker.rs': { sliceLabel: 'Slice 42 implemented', content: llmRouterLatencyTrackerRs },
  'crates/llm_router/src/llamacpp/prompt_cache.rs': { sliceLabel: 'Slice 42 implemented', content: llmLlamaCppPromptCacheRs },
  'crates/security_sandbox/src/path_jail/path_jail_normalize.rs': { sliceLabel: 'Slice 42 implemented', content: securityPathJailNormalizeRs },
  'crates/security_sandbox/src/secret_redactor/secret_redactor_patterns.rs': { sliceLabel: 'Slice 42 implemented', content: securitySecretRedactorPatternsRs },

  'crates/editor_core/src/encoding/crlf_normalize.rs': { sliceLabel: 'Slice 43 implemented', content: editorEncodingCrlfNormalizeRs },
  'crates/editor_core/src/selection/normalize.rs': { sliceLabel: 'Slice 43 implemented', content: editorSelectionNormalizeRs },
  'crates/editor_core/src/diff/whitespace_ignore.rs': { sliceLabel: 'Slice 43 implemented', content: editorDiffWhitespaceIgnoreRs },
  'crates/editor_core/src/gutter/git_bar.rs': { sliceLabel: 'Slice 43 implemented', content: editorGutterGitBarRs },
  'crates/editor_core/src/rope/utf8_boundary.rs': { sliceLabel: 'Slice 43 implemented', content: editorRopeUtf8BoundaryRs },

  'crates/agent_orchestrator/src/planner/planner_config.rs': { sliceLabel: 'Slice 44 implemented', content: agentPlannerConfigRs },
  'crates/agent_orchestrator/src/dag/dag_config.rs': { sliceLabel: 'Slice 44 implemented', content: agentDagConfigRs },
  'crates/agent_orchestrator/src/subagents/subagents_types.rs': { sliceLabel: 'Slice 44 implemented', content: agentSubagentsTypesRs },
  'crates/git_vcs_engine/src/checkpoints/checkpoints_types.rs': { sliceLabel: 'Slice 44 implemented', content: gitCheckpointsTypesRs },
  'crates/git_vcs_engine/src/repo/repo_types.rs': { sliceLabel: 'Slice 44 implemented', content: gitRepoTypesRs },

  'crates/codebase_intelligence/src/bm25/bm25_types.rs': { sliceLabel: 'Slice 45 implemented', content: intelligenceBm25TypesRs },
  'crates/codebase_intelligence/src/ast_chunker/ast_chunker_types.rs': { sliceLabel: 'Slice 45 implemented', content: intelligenceAstChunkerTypesRs },
  'crates/codebase_intelligence/src/quantization/quantization_types.rs': { sliceLabel: 'Slice 45 implemented', content: intelligenceQuantizationTypesRs },
  'crates/lsp_client/src/completion/completion_types.rs': { sliceLabel: 'Slice 45 implemented', content: lspCompletionTypesRs },
  'crates/lsp_client/src/navigation/navigation_types.rs': { sliceLabel: 'Slice 45 implemented', content: lspNavigationTypesRs },

  'crates/gpui_shell/src/theme/theme_types.rs': { sliceLabel: 'Slice 46 implemented', content: gpuiThemeTypesRs },
  'crates/gpui_shell/src/focus/focus_types.rs': { sliceLabel: 'Slice 46 implemented', content: gpuiFocusTypesRs },
  'crates/gpui_shell/src/panels/panels_types.rs': { sliceLabel: 'Slice 46 implemented', content: gpuiPanelsTypesRs },
  'crates/gpui_shell/src/input/input_types.rs': { sliceLabel: 'Slice 46 implemented', content: gpuiInputTypesRs },
  'crates/gpui_shell/src/window/window_types.rs': { sliceLabel: 'Slice 46 implemented', content: gpuiWindowTypesRs },

  'crates/browser_subagent/src/cdp/cdp_input.rs': { sliceLabel: 'Slice 47 implemented', content: browserCdpInputRs },
  'crates/browser_subagent/src/actions/actions_types.rs': { sliceLabel: 'Slice 47 implemented', content: browserActionsTypesRs },
  'crates/browser_subagent/src/network/network_types.rs': { sliceLabel: 'Slice 47 implemented', content: browserNetworkTypesRs },
  'crates/terminal_pty/src/pty/pty_types.rs': { sliceLabel: 'Slice 47 implemented', content: terminalPtyTypesRs },
  'crates/terminal_pty/src/multiplexer/multiplexer_types.rs': { sliceLabel: 'Slice 47 implemented', content: terminalMultiplexerTypesRs },

  'crates/mcp_ecosystem/src/stdio_transport/stdio_transport_types.rs': { sliceLabel: 'Slice 48 implemented', content: mcpStdioTransportTypesRs },
  'crates/mcp_ecosystem/src/http_sse/http_sse_types.rs': { sliceLabel: 'Slice 48 implemented', content: mcpHttpSseTypesRs },
  'crates/mcp_ecosystem/src/registry/registry_types.rs': { sliceLabel: 'Slice 48 implemented', content: mcpRegistryTypesRs },
  'crates/telemetry_replay/src/recorder/recorder_config.rs': { sliceLabel: 'Slice 48 implemented', content: telemetryRecorderConfigRs },
  'crates/telemetry_replay/src/replay/replay_config.rs': { sliceLabel: 'Slice 48 implemented', content: telemetryReplayConfigRs },

  'crates/security_sandbox/src/bash_ast/bash_ast_redirect.rs': { sliceLabel: 'Slice 49 implemented', content: securityBashAstRedirectRs },
  'crates/security_sandbox/src/bash_ast/bash_ast_pipeline.rs': { sliceLabel: 'Slice 49 implemented', content: securityBashAstPipelineRs },
  'crates/llm_router/src/router/load_balancer.rs': { sliceLabel: 'Slice 49 implemented', content: llmRouterLoadBalancerRs },
  'crates/llm_router/src/router/health_probe.rs': { sliceLabel: 'Slice 49 implemented', content: llmRouterHealthProbeRs },
  'crates/llm_router/src/llamacpp/slot_metrics.rs': { sliceLabel: 'Slice 49 implemented', content: llmLlamaCppSlotMetricsRs },

  'crates/editor_core/src/btree/merge.rs': { sliceLabel: 'Slice 50 implemented', content: editorBtreeMergeRs },
  'crates/editor_core/src/history/save_point.rs': { sliceLabel: 'Slice 50 implemented', content: editorHistorySavePointRs },
  'crates/editor_core/src/layout_map/wrap_point.rs': { sliceLabel: 'Slice 50 implemented', content: editorLayoutWrapPointRs },
  'crates/editor_core/src/syntax/bracket_pairs.rs': { sliceLabel: 'Slice 50 implemented', content: editorSyntaxBracketPairsRs },
  'crates/editor_core/src/ghost_text/suffix_overlap.rs': { sliceLabel: 'Slice 50 implemented', content: editorGhostSuffixOverlapRs },

  'crates/llm_router/src/llamacpp/tokenize.rs': { sliceLabel: 'Slice 51 implemented', content: llmLlamaCppTokenizeRs },
  'crates/llm_router/src/llamacpp/stop_sequences.rs': { sliceLabel: 'Slice 51 implemented', content: llmLlamaCppStopSequencesRs },
  'crates/llm_router/src/anthropic/cache_control.rs': { sliceLabel: 'Slice 51 implemented', content: llmAnthropicCacheControlRs },
  'crates/llm_router/src/openai/structured_output.rs': { sliceLabel: 'Slice 51 implemented', content: llmOpenAiStructuredOutputRs },
  'crates/llm_router/src/streaming/backpressure.rs': { sliceLabel: 'Slice 51 implemented', content: llmStreamingBackpressureRs },

  'crates/browser_subagent/src/cdp/cdp_page.rs': { sliceLabel: 'Slice 52 implemented', content: browserCdpPageRs },
  'crates/browser_subagent/src/cdp/cdp_dom.rs': { sliceLabel: 'Slice 52 implemented', content: browserCdpDomRs },
  'crates/browser_subagent/src/cdp/cdp_console.rs': { sliceLabel: 'Slice 52 implemented', content: browserCdpConsoleRs },
  'crates/browser_subagent/src/chromium/chromium_types.rs': { sliceLabel: 'Slice 52 implemented', content: browserChromiumTypesRs },
  'crates/browser_subagent/src/qa_runner/qa_runner_types.rs': { sliceLabel: 'Slice 52 implemented', content: browserQaRunnerTypesRs },

  'crates/security_sandbox/src/os_sandbox/os_sandbox_types.rs': { sliceLabel: 'Slice 53 implemented', content: securityOsSandboxTypesRs },
  'crates/security_sandbox/src/bash_ast/bash_ast_quote.rs': { sliceLabel: 'Slice 53 implemented', content: securityBashAstQuoteRs },
  'crates/security_sandbox/src/path_jail/path_jail_audit.rs': { sliceLabel: 'Slice 53 implemented', content: securityPathJailAuditRs },
  'crates/security_sandbox/src/secret_redactor/secret_redactor_report.rs': { sliceLabel: 'Slice 53 implemented', content: securitySecretRedactorReportRs },
  'crates/telemetry_replay/src/eval_harness/eval_harness_config.rs': { sliceLabel: 'Slice 53 implemented', content: telemetryEvalHarnessConfigRs },

  'crates/editor_core/src/rope/cursor_seek.rs': { sliceLabel: 'Slice 54 implemented', content: editorRopeCursorSeekRs },
  'crates/editor_core/src/rope/anchor.rs': { sliceLabel: 'Slice 54 implemented', content: editorRopeAnchorRs },
  'crates/editor_core/src/ghost_text/accept_word.rs': { sliceLabel: 'Slice 54 implemented', content: editorGhostAcceptWordRs },
  'crates/editor_core/src/diff/diff_stats.rs': { sliceLabel: 'Slice 54 implemented', content: editorDiffStatsRs },
  'crates/editor_core/src/diff/conflict_marker.rs': { sliceLabel: 'Slice 54 implemented', content: editorDiffConflictMarkerRs },

  'crates/gpui_shell/src/mission_control/mission_control_engine.rs': { sliceLabel: 'Slice 55 implemented', content: gpuiMissionControlEngineRs },
  'crates/gpui_shell/src/artifact_viewer/artifact_viewer_engine.rs': { sliceLabel: 'Slice 55 implemented', content: gpuiArtifactViewerEngineRs },
  'crates/gpui_shell/src/shaders/shaders_types.rs': { sliceLabel: 'Slice 55 implemented', content: gpuiShadersTypesRs },
  'crates/gpui_shell/src/taffy_layout/taffy_layout_types.rs': { sliceLabel: 'Slice 55 implemented', content: gpuiTaffyLayoutTypesRs },
  'crates/gpui_shell/src/markdown/markdown_types.rs': { sliceLabel: 'Slice 55 implemented', content: gpuiMarkdownTypesRs },

  'crates/agent_orchestrator/src/scheduler/scheduler_engine.rs': { sliceLabel: 'Slice 56 implemented', content: agentSchedulerEngineRs },
  'crates/agent_orchestrator/src/memory/memory_engine.rs': { sliceLabel: 'Slice 56 implemented', content: agentMemoryEngineRs },
  'crates/agent_orchestrator/src/architect/architect_types.rs': { sliceLabel: 'Slice 56 implemented', content: agentArchitectTypesRs },
  'crates/agent_orchestrator/src/coder/coder_types.rs': { sliceLabel: 'Slice 56 implemented', content: agentCoderTypesRs },
  'crates/agent_orchestrator/src/reviewer/reviewer_types.rs': { sliceLabel: 'Slice 56 implemented', content: agentReviewerTypesRs },

  'crates/codebase_intelligence/src/vector_index/vector_index_types.rs': { sliceLabel: 'Slice 57 implemented', content: intelligenceVectorIndexTypesRs },
  'crates/codebase_intelligence/src/indexing/indexing_types.rs': { sliceLabel: 'Slice 57 implemented', content: intelligenceIndexingTypesRs },
  'crates/codebase_intelligence/src/languages/languages_types.rs': { sliceLabel: 'Slice 57 implemented', content: intelligenceLanguagesTypesRs },
  'crates/codebase_intelligence/src/repomap/repomap_config.rs': { sliceLabel: 'Slice 57 implemented', content: intelligenceRepomapConfigRs },
  'crates/codebase_intelligence/src/symbol_graph/symbol_graph_config.rs': { sliceLabel: 'Slice 57 implemented', content: intelligenceSymbolGraphConfigRs },

  'crates/lsp_client/src/jsonrpc/jsonrpc_engine.rs': { sliceLabel: 'Slice 58 implemented', content: lspJsonRpcEngineRs },
  'crates/lsp_client/src/diagnostics/diagnostics_engine.rs': { sliceLabel: 'Slice 58 implemented', content: lspDiagnosticsEngineRs },
  'crates/lsp_client/src/lifecycle/lifecycle_types.rs': { sliceLabel: 'Slice 58 implemented', content: lspLifecycleTypesRs },
  'crates/lsp_client/src/refactoring/refactoring_types.rs': { sliceLabel: 'Slice 58 implemented', content: lspRefactoringTypesRs },
  'crates/lsp_client/src/servers/servers_types.rs': { sliceLabel: 'Slice 58 implemented', content: lspServersTypesRs },

  'crates/terminal_pty/src/osc133/osc133_engine.rs': { sliceLabel: 'Slice 59 implemented', content: terminalOsc133EngineRs },
  'crates/terminal_pty/src/grid/grid_types.rs': { sliceLabel: 'Slice 59 implemented', content: terminalGridTypesRs },
  'crates/terminal_pty/src/shell_integration/shell_integration_types.rs': { sliceLabel: 'Slice 59 implemented', content: terminalShellIntegrationTypesRs },
  'crates/git_vcs_engine/src/history/history_types.rs': { sliceLabel: 'Slice 59 implemented', content: gitHistoryTypesRs },
  'crates/git_vcs_engine/src/hooks/hooks_types.rs': { sliceLabel: 'Slice 59 implemented', content: gitHooksTypesRs },

  'crates/mcp_ecosystem/src/host/host_config.rs': { sliceLabel: 'Slice 60 implemented', content: mcpHostConfigRs },
  'crates/mcp_ecosystem/src/vault/vault_config.rs': { sliceLabel: 'Slice 60 implemented', content: mcpVaultConfigRs },
  'crates/editor_core/src/search/replace_plan.rs': { sliceLabel: 'Slice 60 implemented', content: editorSearchReplacePlanRs },
  'crates/editor_core/src/history/time_coalesce.rs': { sliceLabel: 'Slice 60 implemented', content: editorHistoryTimeCoalesceRs },
  'crates/editor_core/src/encoding/bom_strip.rs': { sliceLabel: 'Slice 60 implemented', content: editorEncodingBomStripRs },

  'crates/gpui_shell/src/renderer/renderer_config.rs': { sliceLabel: 'Slice 61 implemented', content: gpuiRendererConfigRs },
  'crates/gpui_shell/src/shaders/shaders_config.rs': { sliceLabel: 'Slice 61 implemented', content: gpuiShadersConfigRs },
  'crates/gpui_shell/src/taffy_layout/taffy_layout_config.rs': { sliceLabel: 'Slice 61 implemented', content: gpuiTaffyLayoutConfigRs },
  'crates/gpui_shell/src/elements/elements_types.rs': { sliceLabel: 'Slice 61 implemented', content: gpuiElementsTypesRs },
  'crates/gpui_shell/src/window/window_config.rs': { sliceLabel: 'Slice 61 implemented', content: gpuiWindowConfigRs },

  'crates/gpui_shell/src/input/input_config.rs': { sliceLabel: 'Slice 62 implemented', content: gpuiInputConfigRs },
  'crates/gpui_shell/src/focus/focus_config.rs': { sliceLabel: 'Slice 62 implemented', content: gpuiFocusConfigRs },
  'crates/gpui_shell/src/theme/theme_config.rs': { sliceLabel: 'Slice 62 implemented', content: gpuiThemeConfigRs },
  'crates/gpui_shell/src/mission_control/mission_control_config.rs': { sliceLabel: 'Slice 62 implemented', content: gpuiMissionControlConfigRs },
  'crates/gpui_shell/src/artifact_viewer/artifact_viewer_config.rs': { sliceLabel: 'Slice 62 implemented', content: gpuiArtifactViewerConfigRs },

  'crates/agent_orchestrator/src/scheduler/scheduler_config.rs': { sliceLabel: 'Slice 63 implemented', content: agentSchedulerConfigRs },
  'crates/agent_orchestrator/src/subagents/subagents_config.rs': { sliceLabel: 'Slice 63 implemented', content: agentSubagentsConfigRs },
  'crates/agent_orchestrator/src/architect/architect_config.rs': { sliceLabel: 'Slice 63 implemented', content: agentArchitectConfigRs },
  'crates/agent_orchestrator/src/coder/coder_config.rs': { sliceLabel: 'Slice 63 implemented', content: agentCoderConfigRs },
  'crates/agent_orchestrator/src/reviewer/reviewer_config.rs': { sliceLabel: 'Slice 63 implemented', content: agentReviewerConfigRs },

  'crates/agent_orchestrator/src/tester/tester_types.rs': { sliceLabel: 'Slice 64 implemented', content: agentTesterTypesRs },
  'crates/agent_orchestrator/src/artifacts/artifacts_types.rs': { sliceLabel: 'Slice 64 implemented', content: agentArtifactsTypesRs },
  'crates/agent_orchestrator/src/memory/memory_config.rs': { sliceLabel: 'Slice 64 implemented', content: agentMemoryConfigRs },
  'crates/agent_orchestrator/src/tools/tools_config.rs': { sliceLabel: 'Slice 64 implemented', content: agentToolsConfigRs },
  'crates/codebase_intelligence/src/cache/cache_types.rs': { sliceLabel: 'Slice 64 implemented', content: intelligenceCacheTypesRs },

  'crates/codebase_intelligence/src/pagerank/pagerank_config.rs': { sliceLabel: 'Slice 65 implemented', content: intelligencePageRankConfigRs },
  'crates/codebase_intelligence/src/ast_chunker/ast_chunker_config.rs': { sliceLabel: 'Slice 65 implemented', content: intelligenceAstChunkerConfigRs },
  'crates/codebase_intelligence/src/bm25/bm25_config.rs': { sliceLabel: 'Slice 65 implemented', content: intelligenceBm25ConfigRs },
  'crates/codebase_intelligence/src/vector_index/vector_index_config.rs': { sliceLabel: 'Slice 65 implemented', content: intelligenceVectorIndexConfigRs },
  'crates/codebase_intelligence/src/hybrid_search/hybrid_search_config.rs': { sliceLabel: 'Slice 65 implemented', content: intelligenceHybridSearchConfigRs },

  'crates/lsp_client/src/jsonrpc/jsonrpc_config.rs': { sliceLabel: 'Slice 66 implemented', content: lspJsonRpcConfigRs },
  'crates/lsp_client/src/protocol/protocol_types.rs': { sliceLabel: 'Slice 66 implemented', content: lspProtocolTypesRs },
  'crates/lsp_client/src/lifecycle/lifecycle_config.rs': { sliceLabel: 'Slice 66 implemented', content: lspLifecycleConfigRs },
  'crates/lsp_client/src/diagnostics/diagnostics_config.rs': { sliceLabel: 'Slice 66 implemented', content: lspDiagnosticsConfigRs },
  'crates/lsp_client/src/completion/completion_config.rs': { sliceLabel: 'Slice 66 implemented', content: lspCompletionConfigRs },

  'crates/browser_subagent/src/chromium/chromium_config.rs': { sliceLabel: 'Slice 67 implemented', content: browserChromiumConfigRs },
  'crates/browser_subagent/src/ax_tree/ax_tree_config.rs': { sliceLabel: 'Slice 67 implemented', content: browserAxTreeConfigRs },
  'crates/browser_subagent/src/som_annotator/som_annotator_config.rs': { sliceLabel: 'Slice 67 implemented', content: browserSomAnnotatorConfigRs },
  'crates/browser_subagent/src/actions/actions_config.rs': { sliceLabel: 'Slice 67 implemented', content: browserActionsConfigRs },
  'crates/browser_subagent/src/screencast/screencast_types.rs': { sliceLabel: 'Slice 67 implemented', content: browserScreencastTypesRs },

  'crates/terminal_pty/src/pty/pty_config.rs': { sliceLabel: 'Slice 68 implemented', content: terminalPtyConfigRs },
  'crates/terminal_pty/src/grid/grid_config.rs': { sliceLabel: 'Slice 68 implemented', content: terminalGridConfigRs },
  'crates/terminal_pty/src/osc133/osc133_config.rs': { sliceLabel: 'Slice 68 implemented', content: terminalOsc133ConfigRs },
  'crates/git_vcs_engine/src/repo/repo_config.rs': { sliceLabel: 'Slice 68 implemented', content: gitRepoConfigRs },
  'crates/git_vcs_engine/src/worktrees/worktrees_config.rs': { sliceLabel: 'Slice 68 implemented', content: gitWorktreesConfigRs },

  'crates/mcp_ecosystem/src/stdio_transport/stdio_transport_config.rs': { sliceLabel: 'Slice 69 implemented', content: mcpStdioTransportConfigRs },
  'crates/mcp_ecosystem/src/http_sse/http_sse_config.rs': { sliceLabel: 'Slice 69 implemented', content: mcpHttpSseConfigRs },
  'crates/mcp_ecosystem/src/registry/registry_config.rs': { sliceLabel: 'Slice 69 implemented', content: mcpRegistryConfigRs },
  'crates/llm_router/src/router/provider_trait.rs': { sliceLabel: 'Slice 69 implemented', content: llmRouterProviderTraitRs },
  'crates/llm_router/src/router/metrics.rs': { sliceLabel: 'Slice 69 implemented', content: llmRouterMetricsRs },

  'crates/security_sandbox/src/os_sandbox/os_sandbox_state.rs': { sliceLabel: 'Slice 70 implemented', content: securityOsSandboxStateRs },
  'crates/security_sandbox/src/path_jail/path_jail_policy.rs': { sliceLabel: 'Slice 70 implemented', content: securityPathJailPolicyRs },
  'crates/security_sandbox/src/secret_redactor/secret_redactor_pem.rs': { sliceLabel: 'Slice 70 implemented', content: securitySecretRedactorPemRs },
  'crates/editor_core/src/rope/point.rs': { sliceLabel: 'Slice 70 implemented', content: editorRopePointRs },
  'crates/editor_core/src/rope/range.rs': { sliceLabel: 'Slice 70 implemented', content: editorRopeRangeRs },
};

export const IMPLEMENTED_FILES: Record<string, string> = Object.fromEntries(
  Object.entries(ENTRIES).map(([path, meta]) => [path, meta.content]),
);

export function isImplementedFile(path: string): boolean {
  return Object.prototype.hasOwnProperty.call(ENTRIES, path);
}

export function getImplementedSliceLabel(path: string): string | null {
  return ENTRIES[path]?.sliceLabel ?? null;
}

export const IMPLEMENTED_FILE_COUNT = Object.keys(ENTRIES).length;
