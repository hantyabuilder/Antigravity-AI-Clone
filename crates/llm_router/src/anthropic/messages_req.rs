//! Module `llm_router::anthropic::messages_req`.
//!
//! Domain responsibility: typed request codec, prompt-cache breakpoint validator,
//! and extended-thinking configuration builder for Anthropic `/v1/messages`.

use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionRequest, ModelRole};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Maximum prompt-caching breakpoints permitted by Anthropic per request.
pub const MAX_CACHE_BREAKPOINTS: usize = 4;

/// Minimum extended-thinking token budget required by Anthropic.
pub const MIN_THINKING_BUDGET_TOKENS: u32 = 1024;

/// Prompt-cache retention tier attached to system, tool, or content blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CacheTtl {
    #[serde(rename = "5m")]
    FiveMinutes,
    #[serde(rename = "1h")]
    OneHour,
}

/// Prompt-cache marker serialized as `{"type": "ephemeral", ...}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheControlReq {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl: Option<CacheTtl>,
}

impl CacheControlReq {
    /// Creates an ephemeral prompt-cache breakpoint with default 5-minute TTL.
    #[must_use]
    pub fn ephemeral() -> Self {
        Self {
            kind: "ephemeral".to_owned(),
            ttl: None,
        }
    }

    /// Creates an ephemeral prompt-cache breakpoint with explicit TTL.
    #[must_use]
    pub fn with_ttl(ttl: CacheTtl) -> Self {
        Self {
            kind: "ephemeral".to_owned(),
            ttl: Some(ttl),
        }
    }
}

/// System instruction block supporting optional prompt-cache pinning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemPromptBlock {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<CacheControlReq>,
}

impl SystemPromptBlock {
    /// Constructs a plain text system block.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            kind: "text".to_owned(),
            text: text.into(),
            cache_control: None,
        }
    }

    /// Attaches an ephemeral cache-control marker to this system block.
    #[must_use]
    pub fn cached(mut self) -> Self {
        self.cache_control = Some(CacheControlReq::ephemeral());
        self
    }
}

/// Tool schema declaration passed in the Anthropic `tools` array.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnthropicToolDef {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<CacheControlReq>,
}

/// Tool-calling strategy controlling how Claude selects declared tools.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToolChoicePolicy {
    Auto {
        #[serde(skip_serializing_if = "Option::is_none")]
        disable_parallel_tool_use: Option<bool>,
    },
    Any {
        #[serde(skip_serializing_if = "Option::is_none")]
        disable_parallel_tool_use: Option<bool>,
    },
    Tool {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        disable_parallel_tool_use: Option<bool>,
    },
    None,
}

/// Extended-thinking configuration for reasoning-capable Claude models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ThinkingConfig {
    Enabled { budget_tokens: u32 },
    Disabled,
}

/// Structured content block within a user or assistant message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MessageContentBlock {
    Text {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControlReq>,
    },
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
    },
    ToolResult {
        tool_use_id: String,
        content: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControlReq>,
    },
}

impl MessageContentBlock {
    fn has_cache_control(&self) -> bool {
        match self {
            Self::Text { cache_control, .. } | Self::ToolResult { cache_control, .. } => {
                cache_control.is_some()
            }
            Self::ToolUse { .. } => false,
        }
    }
}

/// Conversation turn role supported in Anthropic `messages`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnthropicRole {
    User,
    Assistant,
}

/// Single conversation turn inside [`MessagesReq`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WireInputMessage {
    pub role: AnthropicRole,
    pub content: Vec<MessageContentBlock>,
}

/// Wire-ready payload for Anthropic `POST /v1/messages`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessagesReq {
    pub model: String,
    pub max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub system: Vec<SystemPromptBlock>,
    pub messages: Vec<WireInputMessage>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<AnthropicToolDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoicePolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking: Option<ThinkingConfig>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stop_sequences: Vec<String>,
    pub stream: bool,
}

impl MessagesReq {
    /// Counts total `cache_control` breakpoints across system, tools, and messages.
    #[must_use]
    pub fn cache_breakpoint_count(&self) -> usize {
        let sys_count = self
            .system
            .iter()
            .filter(|b| b.cache_control.is_some())
            .count();
        let tool_count = self
            .tools
            .iter()
            .filter(|t| t.cache_control.is_some())
            .count();
        let msg_count: usize = self
            .messages
            .iter()
            .flat_map(|m| m.content.iter())
            .filter(|block| block.has_cache_control())
            .count();
        sys_count + tool_count + msg_count
    }

    /// Converts a generic [`CompletionRequest`] into a validated [`MessagesReq`].
    pub fn from_completion_request(
        request: &CompletionRequest,
        model: impl Into<String>,
        enable_prompt_cache: bool,
        stream: bool,
    ) -> Result<Self> {
        let mut builder = MessagesReqBuilder::new(model, request.max_tokens.max(1));
        builder.temperature(request.temperature).stream(stream);

        for msg in &request.messages {
            if msg.role == ModelRole::System {
                let mut block = SystemPromptBlock::text(&msg.content);
                if enable_prompt_cache {
                    block = block.cached();
                }
                builder.push_system(block);
            } else {
                let role = match msg.role {
                    ModelRole::Assistant => AnthropicRole::Assistant,
                    ModelRole::System | ModelRole::User | ModelRole::Tool => AnthropicRole::User,
                };
                builder.push_text_message(role, &msg.content);
            }
        }

        for stop in &request.stop {
            builder.push_stop_sequence(stop);
        }

        builder.build()
    }
}

/// Validated builder for [`MessagesReq`].
#[derive(Debug, Clone)]
pub struct MessagesReqBuilder {
    model: String,
    max_tokens: u32,
    temperature: Option<f32>,
    system: Vec<SystemPromptBlock>,
    messages: Vec<WireInputMessage>,
    tools: Vec<AnthropicToolDef>,
    tool_choice: Option<ToolChoicePolicy>,
    thinking: Option<ThinkingConfig>,
    stop_sequences: Vec<String>,
    stream: bool,
}

impl MessagesReqBuilder {
    /// Initializes a request builder with required `model` and `max_tokens`.
    #[must_use]
    pub fn new(model: impl Into<String>, max_tokens: u32) -> Self {
        Self {
            model: model.into(),
            max_tokens,
            temperature: None,
            system: Vec::new(),
            messages: Vec::new(),
            tools: Vec::new(),
            tool_choice: None,
            thinking: None,
            stop_sequences: Vec::new(),
            stream: false,
        }
    }

    /// Sets sampling temperature in `[0.0, 1.0]`.
    pub fn temperature(&mut self, temperature: f32) -> &mut Self {
        self.temperature = Some(temperature);
        self
    }

    /// Appends a structured system block.
    pub fn push_system(&mut self, block: SystemPromptBlock) -> &mut Self {
        self.system.push(block);
        self
    }

    /// Appends a text message, merging consecutive messages sharing the same role.
    pub fn push_text_message(&mut self, role: AnthropicRole, text: impl Into<String>) -> &mut Self {
        let block = MessageContentBlock::Text {
            text: text.into(),
            cache_control: None,
        };
        if let Some(last) = self.messages.last_mut() {
            if last.role == role {
                last.content.push(block);
                return self;
            }
        }
        self.messages.push(WireInputMessage {
            role,
            content: vec![block],
        });
        self
    }

    /// Appends a fully constructed message turn.
    pub fn push_message(&mut self, message: WireInputMessage) -> &mut Self {
        self.messages.push(message);
        self
    }

    /// Registers a callable tool definition.
    pub fn push_tool(&mut self, tool: AnthropicToolDef) -> &mut Self {
        self.tools.push(tool);
        self
    }

    /// Sets tool-selection policy.
    pub fn tool_choice(&mut self, policy: ToolChoicePolicy) -> &mut Self {
        self.tool_choice = Some(policy);
        self
    }

    /// Enables or disables extended thinking.
    pub fn thinking(&mut self, config: ThinkingConfig) -> &mut Self {
        self.thinking = Some(config);
        self
    }

    /// Appends a stop sequence if non-empty.
    pub fn push_stop_sequence(&mut self, seq: impl Into<String>) -> &mut Self {
        let owned = seq.into();
        if !owned.is_empty() && !self.stop_sequences.contains(&owned) {
            self.stop_sequences.push(owned);
        }
        self
    }

    /// Configures SSE streaming.
    pub fn stream(&mut self, stream: bool) -> &mut Self {
        self.stream = stream;
        self
    }

    /// Validates all Anthropic API contract invariants and returns [`MessagesReq`].
    pub fn build(self) -> Result<MessagesReq> {
        if self.model.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "Anthropic model identifier cannot be empty".to_owned(),
            ));
        }
        if self.max_tokens == 0 {
            return Err(LlmRouterError::InvalidState(
                "Anthropic max_tokens must be greater than zero".to_owned(),
            ));
        }
        if self.messages.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "Anthropic messages array must contain at least one turn".to_owned(),
            ));
        }
        if let Some(temp) = self.temperature {
            if !temp.is_finite() || temp < 0.0 || temp > 1.0 {
                return Err(LlmRouterError::InvalidState(
                    "Anthropic temperature must be finite within [0.0, 1.0]".to_owned(),
                ));
            }
        }
        if let Some(ThinkingConfig::Enabled { budget_tokens }) = self.thinking {
            if budget_tokens < MIN_THINKING_BUDGET_TOKENS {
                return Err(LlmRouterError::InvalidState(format!(
                    "Anthropic thinking budget_tokens ({budget_tokens}) must be >= {MIN_THINKING_BUDGET_TOKENS}"
                )));
            }
            if budget_tokens >= self.max_tokens {
                return Err(LlmRouterError::InvalidState(
                    "Anthropic max_tokens must strictly exceed thinking budget_tokens".to_owned(),
                ));
            }
            if let Some(temp) = self.temperature {
                if (temp - 1.0).abs() > f32::EPSILON {
                    return Err(LlmRouterError::InvalidState(
                        "Anthropic extended thinking requires temperature = 1.0 or omitted".to_owned(),
                    ));
                }
            }
        }
        if let Some(ToolChoicePolicy::Tool { ref name, .. }) = self.tool_choice {
            if !self.tools.iter().any(|t| t.name == *name) {
                return Err(LlmRouterError::NotFound(format!(
                    "tool_choice references undeclared Anthropic tool '{name}'"
                )));
            }
        }

        let req = MessagesReq {
            model: self.model,
            max_tokens: self.max_tokens,
            temperature: self.temperature,
            system: self.system,
            messages: self.messages,
            tools: self.tools,
            tool_choice: self.tool_choice,
            thinking: self.thinking,
            stop_sequences: self.stop_sequences,
            stream: self.stream,
        };

        let breakpoints = req.cache_breakpoint_count();
        if breakpoints > MAX_CACHE_BREAKPOINTS {
            return Err(LlmRouterError::InvalidState(format!(
                "Anthropic request has {breakpoints} cache_control breakpoints (max {MAX_CACHE_BREAKPOINTS})"
            )));
        }

        debug!(
            target: "llm_router",
            model = %req.model,
            turns = req.messages.len(),
            cache_breakpoints = breakpoints,
            stream = req.stream,
            "built Anthropic MessagesReq"
        );
        Ok(req)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::router::ModelMessage;

    #[test]
    fn converts_completion_request_and_merges_adjacent_user_turns() -> Result<()> {
        let req = CompletionRequest {
            session_key: "a1".to_owned(),
            messages: vec![
                ModelMessage::system("Follow Rust 2024 rules."),
                ModelMessage::user("Part 1."),
                ModelMessage::user("Part 2."),
                ModelMessage::assistant("Understood."),
            ],
            max_tokens: 1024,
            temperature: 0.2,
            output_schema: None,
            stop: vec!["DONE".to_owned()],
            prefer_local: false,
        };

        let built = MessagesReq::from_completion_request(&req, "claude-sonnet-4", true, true)?;
        assert_eq!(built.system.len(), 1);
        assert_eq!(built.cache_breakpoint_count(), 1);
        assert_eq!(built.messages.len(), 2);
        assert_eq!(built.messages[0].content.len(), 2);
        assert!(built.stream);
        Ok(())
    }

    #[test]
    fn rejects_excess_cache_breakpoints_and_invalid_thinking_budget() {
        let mut too_many = MessagesReqBuilder::new("claude-sonnet-4", 1024);
        for idx in 0..5 {
            too_many.push_system(SystemPromptBlock::text(format!("sys-{idx}")).cached());
        }
        too_many.push_text_message(AnthropicRole::User, "hi");
        assert!(too_many.build().is_err());

        let mut bad_thinking = MessagesReqBuilder::new("claude-sonnet-4", 2048);
        bad_thinking
            .temperature(0.2)
            .thinking(ThinkingConfig::Enabled { budget_tokens: 1024 })
            .push_text_message(AnthropicRole::User, "reason");
        assert!(bad_thinking.build().is_err());
    }
}
