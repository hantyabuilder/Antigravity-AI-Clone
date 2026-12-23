//! Module `llm_router::openai::responses_req`.
//!
//! Domain responsibility: typed request codec and invariant validator for
//! OpenAI `/v1/responses`, covering structured JSON Schema output, reasoning
//! effort, function tools, and multi-turn response chaining.

use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionRequest, ModelRole};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Input role accepted in OpenAI Responses API message items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResponsesRole {
    System,
    Developer,
    User,
    Assistant,
}

/// Content part inside a Responses API message item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ResponsesInputPart {
    InputText { text: String },
    OutputText { text: String },
    InputImage { image_url: String },
}

/// Item contained in the OpenAI `input` array.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ResponsesInputItem {
    Message {
        role: ResponsesRole,
        content: Vec<ResponsesInputPart>,
    },
    FunctionCallOutput {
        call_id: String,
        output: String,
    },
}

impl ResponsesInputItem {
    /// Convenience constructor for a plain-text message turn.
    #[must_use]
    pub fn text_message(role: ResponsesRole, text: impl Into<String>) -> Self {
        let part = match role {
            ResponsesRole::Assistant => ResponsesInputPart::OutputText { text: text.into() },
            ResponsesRole::System | ResponsesRole::Developer | ResponsesRole::User => {
                ResponsesInputPart::InputText { text: text.into() }
            }
        };
        Self::Message {
            role,
            content: vec![part],
        }
    }
}

/// Reasoning effort tier for `o`-series and GPT-5 reasoning models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningEffort {
    Minimal,
    Low,
    Medium,
    High,
}

/// Reasoning summary verbosity preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningSummary {
    Auto,
    Concise,
    Detailed,
}

/// Reasoning configuration block attached to `ResponsesReq`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReasoningParam {
    pub effort: ReasoningEffort,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<ReasoningSummary>,
}

/// Text output format configuration (`text`, `json_object`, or strict `json_schema`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TextFormatSpec {
    Text,
    JsonObject,
    JsonSchema {
        name: String,
        strict: bool,
        schema: serde_json::Value,
    },
}

/// Wrapper serialized as `text: { format: ... }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextOutputConfig {
    pub format: TextFormatSpec,
}

/// Function tool definition registered with OpenAI Responses API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ResponsesToolDef {
    Function {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
        parameters: serde_json::Value,
        strict: bool,
    },
}

/// Context truncation policy for long conversations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TruncationMode {
    Auto,
    Disabled,
}

/// Wire-ready JSON payload for `POST /v1/responses`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponsesReq {
    pub model: String,
    pub input: Vec<ResponsesInputItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    pub max_output_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextOutputConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<ReasoningParam>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ResponsesToolDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_response_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncation: Option<TruncationMode>,
    pub stream: bool,
}

impl ResponsesReq {
    /// Converts a generic [`CompletionRequest`] into a validated [`ResponsesReq`].
    pub fn from_completion_request(
        request: &CompletionRequest,
        model: impl Into<String>,
        reasoning_effort: Option<ReasoningEffort>,
        stream: bool,
    ) -> Result<Self> {
        let mut builder = ResponsesReqBuilder::new(model, request.max_tokens.max(1));
        builder.temperature(request.temperature).stream(stream);

        let mut system_parts = Vec::new();
        for msg in &request.messages {
            match msg.role {
                ModelRole::System => system_parts.push(msg.content.as_str()),
                ModelRole::User | ModelRole::Tool => {
                    builder.push_input(ResponsesInputItem::text_message(
                        ResponsesRole::User,
                        &msg.content,
                    ));
                }
                ModelRole::Assistant => {
                    builder.push_input(ResponsesInputItem::text_message(
                        ResponsesRole::Assistant,
                        &msg.content,
                    ));
                }
            }
        }
        if !system_parts.is_empty() {
            builder.instructions(system_parts.join("\n\n"));
        }
        if let Some(schema) = &request.output_schema {
            builder.json_schema("antigravity_output", true, schema.clone());
        }
        if let Some(effort) = reasoning_effort {
            builder.reasoning(ReasoningParam {
                effort,
                summary: None,
            });
        }
        builder.build()
    }
}

/// Validated builder for [`ResponsesReq`].
#[derive(Debug, Clone)]
pub struct ResponsesReqBuilder {
    model: String,
    input: Vec<ResponsesInputItem>,
    instructions: Option<String>,
    max_output_tokens: u32,
    temperature: Option<f32>,
    text: Option<TextOutputConfig>,
    reasoning: Option<ReasoningParam>,
    tools: Vec<ResponsesToolDef>,
    previous_response_id: Option<String>,
    store: Option<bool>,
    truncation: Option<TruncationMode>,
    stream: bool,
}

impl ResponsesReqBuilder {
    /// Creates a new builder targeting `model`.
    #[must_use]
    pub fn new(model: impl Into<String>, max_output_tokens: u32) -> Self {
        Self {
            model: model.into(),
            input: Vec::new(),
            instructions: None,
            max_output_tokens,
            temperature: None,
            text: None,
            reasoning: None,
            tools: Vec::new(),
            previous_response_id: None,
            store: None,
            truncation: None,
            stream: false,
        }
    }

    /// Sets top-level developer/system instructions.
    pub fn instructions(&mut self, instructions: impl Into<String>) -> &mut Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Appends an input item to `input`.
    pub fn push_input(&mut self, item: ResponsesInputItem) -> &mut Self {
        self.input.push(item);
        self
    }

    /// Sets sampling temperature within `[0.0, 2.0]`.
    pub fn temperature(&mut self, temperature: f32) -> &mut Self {
        self.temperature = Some(temperature);
        self
    }

    /// Attaches a JSON Schema structured output constraint.
    pub fn json_schema(
        &mut self,
        name: impl Into<String>,
        strict: bool,
        schema: serde_json::Value,
    ) -> &mut Self {
        self.text = Some(TextOutputConfig {
            format: TextFormatSpec::JsonSchema {
                name: name.into(),
                strict,
                schema,
            },
        });
        self
    }

    /// Attaches reasoning effort settings.
    pub fn reasoning(&mut self, param: ReasoningParam) -> &mut Self {
        self.reasoning = Some(param);
        self
    }

    /// Registers a function tool.
    pub fn push_tool(&mut self, tool: ResponsesToolDef) -> &mut Self {
        self.tools.push(tool);
        self
    }

    /// Links a previous response identifier for stateful server turns.
    pub fn previous_response_id(&mut self, response_id: impl Into<String>) -> &mut Self {
        self.previous_response_id = Some(response_id.into());
        self
    }

    /// Configures server-side storage and truncation strategy.
    pub fn store_and_truncation(&mut self, store: bool, truncation: TruncationMode) -> &mut Self {
        self.store = Some(store);
        self.truncation = Some(truncation);
        self
    }

    /// Enables or disables SSE streaming.
    pub fn stream(&mut self, stream: bool) -> &mut Self {
        self.stream = stream;
        self
    }

    /// Validates all fields and constructs [`ResponsesReq`].
    pub fn build(self) -> Result<ResponsesReq> {
        if self.model.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "OpenAI model cannot be empty".to_owned(),
            ));
        }
        if self.max_output_tokens == 0 {
            return Err(LlmRouterError::InvalidState(
                "OpenAI max_output_tokens must be greater than zero".to_owned(),
            ));
        }
        if self.input.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "OpenAI Responses input cannot be empty".to_owned(),
            ));
        }
        if let Some(temp) = self.temperature {
            if !temp.is_finite() || temp < 0.0 || temp > 2.0 {
                return Err(LlmRouterError::InvalidState(
                    "OpenAI temperature must be finite within [0.0, 2.0]".to_owned(),
                ));
            }
        }
        if let Some(ref text_cfg) = self.text {
            if let TextFormatSpec::JsonSchema {
                ref name,
                strict: _,
                ref schema,
            } = text_cfg.format
            {
                if name.trim().is_empty() {
                    return Err(LlmRouterError::InvalidState(
                        "json_schema format name cannot be empty".to_owned(),
                    ));
                }
                if !schema.is_object() {
                    return Err(LlmRouterError::InvalidState(
                        "json_schema schema payload must be a JSON object".to_owned(),
                    ));
                }
            }
        }
        if let Some(ref prev_id) = self.previous_response_id {
            if prev_id.trim().is_empty() {
                return Err(LlmRouterError::InvalidState(
                    "previous_response_id cannot be blank when provided".to_owned(),
                ));
            }
        }

        debug!(
            target: "llm_router",
            model = %self.model,
            items = self.input.len(),
            tools = self.tools.len(),
            stream = self.stream,
            "built OpenAI ResponsesReq"
        );
        Ok(ResponsesReq {
            model: self.model,
            input: self.input,
            instructions: self.instructions,
            max_output_tokens: self.max_output_tokens,
            temperature: self.temperature,
            text: self.text,
            reasoning: self.reasoning,
            tools: self.tools,
            previous_response_id: self.previous_response_id,
            store: self.store,
            truncation: self.truncation,
            stream: self.stream,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::router::ModelMessage;

    #[test]
    fn maps_completion_request_with_schema_and_reasoning() -> Result<()> {
        let req = CompletionRequest {
            session_key: "o2".to_owned(),
            messages: vec![
                ModelMessage::system("Emit unified patches."),
                ModelMessage::user("Fix RopeSnapshot."),
            ],
            max_tokens: 512,
            temperature: 0.0,
            output_schema: Some(serde_json::json!({ "type": "object", "properties": {} })),
            stop: Vec::new(),
            prefer_local: false,
        };
        let built = ResponsesReq::from_completion_request(
            &req,
            "gpt-5",
            Some(ReasoningEffort::Medium),
            false,
        )?;
        assert_eq!(built.instructions.as_deref(), Some("Emit unified patches."));
        assert_eq!(built.input.len(), 1);
        let serialized = serde_json::to_value(&built)?;
        assert_eq!(serialized["text"]["format"]["type"], "json_schema");
        assert_eq!(serialized["reasoning"]["effort"], "medium");
        Ok(())
    }

    #[test]
    fn rejects_non_object_json_schema_or_blank_previous_response_id() {
        let mut builder = ResponsesReqBuilder::new("gpt-5", 256);
        builder
            .push_input(ResponsesInputItem::text_message(ResponsesRole::User, "hi"))
            .json_schema("bad", true, serde_json::json!(["not_an_object"]));
        assert!(builder.build().is_err());

        let mut bad_chain = ResponsesReqBuilder::new("gpt-5", 256);
        bad_chain
            .push_input(ResponsesInputItem::text_message(ResponsesRole::User, "hi"))
            .previous_response_id("   ");
        assert!(bad_chain.build().is_err());
    }
}
