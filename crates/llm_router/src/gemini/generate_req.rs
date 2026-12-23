//! Module `llm_router::gemini::generate_req`.
//!
//! Domain responsibility: typed request codec and constraint validator for
//! Gemini `v1beta/models/{model}:generateContent` and `:streamGenerateContent`.

use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionRequest, ModelRole};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Maximum stop sequences supported by Gemini `generationConfig`.
pub const MAX_GEMINI_STOP_SEQUENCES: usize = 5;

/// Conversation turn role used in Gemini `contents`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GeminiRole {
    User,
    Model,
}

/// Binary inline attachment encoded as base64 in Gemini `parts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiInlineData {
    pub mime_type: String,
    pub data: String,
}

/// Model-initiated function invocation inside a `model` content part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiFunctionCall {
    pub name: String,
    pub args: serde_json::Value,
}

/// Caller-supplied function result inside a `user` content part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiFunctionResponse {
    pub name: String,
    pub response: serde_json::Value,
}

/// Individual part within a [`GeminiContentItem`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GeminiReqPart {
    Text {
        text: String,
    },
    InlineData {
        #[serde(rename = "inlineData")]
        inline_data: GeminiInlineData,
    },
    FunctionCall {
        #[serde(rename = "functionCall")]
        function_call: GeminiFunctionCall,
    },
    FunctionResponse {
        #[serde(rename = "functionResponse")]
        function_response: GeminiFunctionResponse,
    },
}

/// Multi-part conversation turn item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiContentItem {
    pub role: GeminiRole,
    pub parts: Vec<GeminiReqPart>,
}

/// System instruction container serialized under `systemInstruction`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemInstruction {
    pub parts: Vec<GeminiReqPart>,
}

/// Safety harm category supported by Gemini.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HarmCategory {
    #[serde(rename = "HARM_CATEGORY_HARASSMENT")]
    Harassment,
    #[serde(rename = "HARM_CATEGORY_HATE_SPEECH")]
    HateSpeech,
    #[serde(rename = "HARM_CATEGORY_SEXUALLY_EXPLICIT")]
    SexuallyExplicit,
    #[serde(rename = "HARM_CATEGORY_DANGEROUS_CONTENT")]
    DangerousContent,
    #[serde(rename = "HARM_CATEGORY_CIVIC_INTEGRITY")]
    CivicIntegrity,
}

/// Blocking threshold for a safety category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HarmBlockThreshold {
    #[serde(rename = "BLOCK_NONE")]
    BlockNone,
    #[serde(rename = "BLOCK_ONLY_HIGH")]
    BlockOnlyHigh,
    #[serde(rename = "BLOCK_MEDIUM_AND_ABOVE")]
    BlockMediumAndAbove,
    #[serde(rename = "BLOCK_LOW_AND_ABOVE")]
    BlockLowAndAbove,
}

/// Per-category content safety threshold entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafetySetting {
    pub category: HarmCategory,
    pub threshold: HarmBlockThreshold,
}

/// Thinking budget configuration for Gemini 2.5+ models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiThinkingConfig {
    pub thinking_budget: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_thoughts: Option<bool>,
}

/// Sampling, schema, and thinking configuration under `generationConfig`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    pub max_output_tokens: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stop_sequences: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_mime_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_schema: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_config: Option<GeminiThinkingConfig>,
}

/// OpenAPI-subset function declaration exposed to Gemini.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiFunctionDecl {
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<serde_json::Value>,
}

/// Tool group entry passed in `tools`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiToolGroup {
    pub function_declarations: Vec<GeminiFunctionDecl>,
}

/// Wire-ready body for Gemini `generateContent` / `streamGenerateContent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateContentReq {
    pub contents: Vec<GeminiContentItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<SystemInstruction>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<GeminiToolGroup>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub safety_settings: Vec<SafetySetting>,
    pub generation_config: GenerationConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_content: Option<String>,
}

impl GenerateContentReq {
    /// Builds a validated [`GenerateContentReq`] from a normalized [`CompletionRequest`].
    pub fn from_completion_request(request: &CompletionRequest) -> Result<Self> {
        let mut builder = GenerateContentReqBuilder::new(request.max_tokens.max(1));
        builder.temperature(request.temperature);

        let mut system_lines = Vec::new();
        for msg in &request.messages {
            if msg.role == ModelRole::System {
                system_lines.push(msg.content.as_str());
                continue;
            }
            let role = match msg.role {
                ModelRole::Assistant => GeminiRole::Model,
                ModelRole::System | ModelRole::User | ModelRole::Tool => GeminiRole::User,
            };
            builder.push_text_turn(role, &msg.content);
        }

        if !system_lines.is_empty() {
            builder.system_instruction(system_lines.join("\n\n"));
        }
        for seq in &request.stop {
            builder.push_stop_sequence(seq);
        }
        if let Some(schema) = &request.output_schema {
            builder.json_schema(schema.clone());
        }
        builder.build()
    }
}

/// Validated builder for [`GenerateContentReq`].
#[derive(Debug, Clone)]
pub struct GenerateContentReqBuilder {
    contents: Vec<GeminiContentItem>,
    system_instruction: Option<SystemInstruction>,
    tools: Vec<GeminiFunctionDecl>,
    safety_settings: Vec<SafetySetting>,
    temperature: Option<f32>,
    top_p: Option<f32>,
    top_k: Option<u32>,
    max_output_tokens: u32,
    stop_sequences: Vec<String>,
    response_mime_type: Option<String>,
    response_schema: Option<serde_json::Value>,
    thinking_config: Option<GeminiThinkingConfig>,
    cached_content: Option<String>,
}

impl GenerateContentReqBuilder {
    /// Initializes a builder with `max_output_tokens`.
    #[must_use]
    pub fn new(max_output_tokens: u32) -> Self {
        Self {
            contents: Vec::new(),
            system_instruction: None,
            tools: Vec::new(),
            safety_settings: Vec::new(),
            temperature: None,
            top_p: None,
            top_k: None,
            max_output_tokens,
            stop_sequences: Vec::new(),
            response_mime_type: None,
            response_schema: None,
            thinking_config: None,
            cached_content: None,
        }
    }

    /// Attaches top-level `systemInstruction`.
    pub fn system_instruction(&mut self, text: impl Into<String>) -> &mut Self {
        self.system_instruction = Some(SystemInstruction {
            parts: vec![GeminiReqPart::Text { text: text.into() }],
        });
        self
    }

    /// Appends a single text turn to `contents`.
    pub fn push_text_turn(&mut self, role: GeminiRole, text: impl Into<String>) -> &mut Self {
        self.contents.push(GeminiContentItem {
            role,
            parts: vec![GeminiReqPart::Text { text: text.into() }],
        });
        self
    }

    /// Appends a custom content turn.
    pub fn push_content(&mut self, item: GeminiContentItem) -> &mut Self {
        self.contents.push(item);
        self
    }

    /// Registers a function declaration tool.
    pub fn push_function(&mut self, decl: GeminiFunctionDecl) -> &mut Self {
        self.tools.push(decl);
        self
    }

    /// Appends a safety threshold override.
    pub fn push_safety_setting(&mut self, setting: SafetySetting) -> &mut Self {
        self.safety_settings.push(setting);
        self
    }

    /// Sets sampling temperature within `[0.0, 2.0]`.
    pub fn temperature(&mut self, temperature: f32) -> &mut Self {
        self.temperature = Some(temperature);
        self
    }

    /// Sets nucleus sampling `top_p` within `(0.0, 1.0]`.
    pub fn top_p(&mut self, top_p: f32) -> &mut Self {
        self.top_p = Some(top_p);
        self
    }

    /// Sets `top_k` sampling cap.
    pub fn top_k(&mut self, top_k: u32) -> &mut Self {
        self.top_k = Some(top_k);
        self
    }

    /// Appends a stop sequence.
    pub fn push_stop_sequence(&mut self, seq: impl Into<String>) -> &mut Self {
        let owned = seq.into();
        if !owned.is_empty() && !self.stop_sequences.contains(&owned) {
            self.stop_sequences.push(owned);
        }
        self
    }

    /// Configures structured JSON schema output.
    pub fn json_schema(&mut self, schema: serde_json::Value) -> &mut Self {
        self.response_mime_type = Some("application/json".to_owned());
        self.response_schema = Some(schema);
        self
    }

    /// Sets `thinkingConfig` budget and visibility.
    pub fn thinking(&mut self, thinking_budget: i32, include_thoughts: bool) -> &mut Self {
        self.thinking_config = Some(GeminiThinkingConfig {
            thinking_budget,
            include_thoughts: Some(include_thoughts),
        });
        self
    }

    /// Attaches a context cache resource name (`cachedContents/...`).
    pub fn cached_content(&mut self, resource_name: impl Into<String>) -> &mut Self {
        self.cached_content = Some(resource_name.into());
        self
    }

    /// Validates all Gemini request invariants and builds [`GenerateContentReq`].
    pub fn build(self) -> Result<GenerateContentReq> {
        if self.contents.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "Gemini contents array must contain at least one turn".to_owned(),
            ));
        }
        if self.max_output_tokens == 0 {
            return Err(LlmRouterError::InvalidState(
                "Gemini maxOutputTokens must be greater than zero".to_owned(),
            ));
        }
        if let Some(temp) = self.temperature {
            if !temp.is_finite() || temp < 0.0 || temp > 2.0 {
                return Err(LlmRouterError::InvalidState(
                    "Gemini temperature must be finite within [0.0, 2.0]".to_owned(),
                ));
            }
        }
        if let Some(top_p) = self.top_p {
            if !top_p.is_finite() || top_p <= 0.0 || top_p > 1.0 {
                return Err(LlmRouterError::InvalidState(
                    "Gemini topP must be finite within (0.0, 1.0]".to_owned(),
                ));
            }
        }
        if self.stop_sequences.len() > MAX_GEMINI_STOP_SEQUENCES {
            return Err(LlmRouterError::InvalidState(format!(
                "Gemini supports at most {MAX_GEMINI_STOP_SEQUENCES} stopSequences (got {})",
                self.stop_sequences.len()
            )));
        }
        if self.response_schema.is_some()
            && self.response_mime_type.as_deref() != Some("application/json")
        {
            return Err(LlmRouterError::InvalidState(
                "Gemini responseSchema requires responseMimeType = application/json".to_owned(),
            ));
        }
        if let Some(ref thinking) = self.thinking_config {
            if thinking.thinking_budget < -1 {
                return Err(LlmRouterError::InvalidState(
                    "Gemini thinkingBudget must be >= -1".to_owned(),
                ));
            }
        }

        let tool_groups = if self.tools.is_empty() {
            Vec::new()
        } else {
            vec![GeminiToolGroup {
                function_declarations: self.tools,
            }]
        };

        debug!(
            target: "llm_router",
            turns = self.contents.len(),
            has_schema = self.response_schema.is_some(),
            has_cache = self.cached_content.is_some(),
            "built Gemini GenerateContentReq"
        );
        Ok(GenerateContentReq {
            contents: self.contents,
            system_instruction: self.system_instruction,
            tools: tool_groups,
            safety_settings: self.safety_settings,
            generation_config: GenerationConfig {
                temperature: self.temperature,
                top_p: self.top_p,
                top_k: self.top_k,
                max_output_tokens: self.max_output_tokens,
                stop_sequences: self.stop_sequences,
                response_mime_type: self.response_mime_type,
                response_schema: self.response_schema,
                thinking_config: self.thinking_config,
            },
            cached_content: self.cached_content,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::router::ModelMessage;

    #[test]
    fn converts_completion_request_with_camel_case_wire_keys() -> Result<()> {
        let req = CompletionRequest {
            session_key: "g2".to_owned(),
            messages: vec![
                ModelMessage::system("Follow MSRV 1.85."),
                ModelMessage::user("Explain SumTree."),
            ],
            max_tokens: 768,
            temperature: 0.1,
            output_schema: Some(serde_json::json!({ "type": "OBJECT" })),
            stop: vec!["END".to_owned()],
            prefer_local: false,
        };
        let built = GenerateContentReq::from_completion_request(&req)?;
        let json = serde_json::to_value(&built)?;
        assert_eq!(json["systemInstruction"]["parts"][0]["text"], "Follow MSRV 1.85.");
        assert_eq!(json["generationConfig"]["responseMimeType"], "application/json");
        assert_eq!(json["generationConfig"]["stopSequences"][0], "END");
        Ok(())
    }

    #[test]
    fn rejects_excess_stop_sequences_and_out_of_range_top_p() {
        let mut builder = GenerateContentReqBuilder::new(512);
        builder.push_text_turn(GeminiRole::User, "hello");
        for i in 0..6 {
            builder.push_stop_sequence(format!("STOP_{i}"));
        }
        assert!(builder.build().is_err());

        let mut bad_top_p = GenerateContentReqBuilder::new(512);
        bad_top_p
            .push_text_turn(GeminiRole::User, "hello")
            .top_p(1.5);
        assert!(bad_top_p.build().is_err());
    }
}
