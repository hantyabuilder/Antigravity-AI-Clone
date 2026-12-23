//! Deterministic JSON Schema to GBNF grammar compiler for `llama.cpp`.

use std::fmt::Write as _;

use serde_json::Value;

use crate::error::{LlmRouterError, Result};

/// Compiled GBNF grammar ready to attach to a `llama.cpp` completion request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GbnfGrammar {
    source: String,
    rule_count: usize,
}

impl GbnfGrammar {
    /// Returns the grammar text slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.source
    }

    /// Consumes the grammar and returns its owned GBNF source string.
    #[must_use]
    pub fn into_source(self) -> String {
        self.source
    }

    /// Returns the number of named rules generated.
    #[must_use]
    pub fn rule_count(&self) -> usize {
        self.rule_count
    }
}

/// Compiler translating a practical JSON Schema subset into valid GBNF rules.
#[derive(Debug, Default)]
pub struct GbnfCompiler {
    rules: Vec<String>,
    counter: usize,
}

impl GbnfCompiler {
    /// Compiles a root JSON Schema object into a complete [`GbnfGrammar`].
    pub fn compile_schema(schema: &Value) -> Result<GbnfGrammar> {
        let mut compiler = Self::default();
        let root_expr = compiler.visit_schema("root", schema)?;
        compiler.rules.insert(0, format!("root ::= {root_expr}"));
        compiler.append_primitives();
        let rule_count = compiler.rules.len();
        Ok(GbnfGrammar {
            source: compiler.rules.join("\n"),
            rule_count,
        })
    }

    fn next_rule_name(&mut self, prefix: &str) -> String {
        let id = self.counter;
        self.counter = self.counter.saturating_add(1);
        let sanitized: String = prefix
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
            .collect();
        format!("{sanitized}-{id}")
    }

    fn visit_schema(&mut self, hint: &str, schema: &Value) -> Result<String> {
        let obj = schema.as_object().ok_or_else(|| {
            LlmRouterError::InvalidGrammar(format!("schema node '{hint}' must be a JSON object"))
        })?;

        if let Some(enum_vals) = obj.get("enum").and_then(Value::as_array) {
            if enum_vals.is_empty() {
                return Err(LlmRouterError::InvalidGrammar(format!(
                    "enum for '{hint}' cannot be empty"
                )));
            }
            let mut alts = Vec::with_capacity(enum_vals.len());
            for item in enum_vals {
                let encoded = serde_json::to_string(item)?;
                alts.push(quote_gbnf_literal(&encoded));
            }
            let name = self.next_rule_name(hint);
            self.rules.push(format!("{name} ::= {}", alts.join(" | ")));
            return Ok(name);
        }

        let schema_type = obj.get("type").and_then(Value::as_str).unwrap_or("object");
        match schema_type {
            "string" => Ok("string".to_owned()),
            "number" => Ok("number".to_owned()),
            "integer" => Ok("integer".to_owned()),
            "boolean" => Ok("boolean".to_owned()),
            "null" => Ok("null".to_owned()),
            "array" => {
                let item_expr = match obj.get("items") {
                    Some(items) => self.visit_schema(&format!("{hint}-item"), items)?,
                    None => "value".to_owned(),
                };
                let name = self.next_rule_name(hint);
                self.rules.push(format!(
                    "{name} ::= \"[\" ws ({item_expr} (\",\" ws {item_expr})*)? \"]\" ws"
                ));
                Ok(name)
            }
            "object" => {
                let props = obj.get("properties").and_then(Value::as_object);
                let Some(props) = props else {
                    return Ok("object".to_owned());
                };
                if props.is_empty() {
                    return Ok("\"{\" ws \"}\" ws".to_owned());
                }

                let mut body = String::from("\"{\" ws ");
                let mut entries: Vec<(&String, &Value)> = props.iter().collect();
                entries.sort_by_key(|(k, _)| *k);

                for (idx, (key, prop_schema)) in entries.iter().enumerate() {
                    if idx > 0 {
                        body.push_str(" \",\" ws ");
                    }
                    let key_rule = quote_gbnf_literal(&format!("\"{key}\""));
                    let val_rule = self.visit_schema(key, prop_schema)?;
                    let _ = write!(body, "{key_rule} ws \":\" ws {val_rule}");
                }
                body.push_str(" \"}\" ws");

                if hint == "root" {
                    Ok(body)
                } else {
                    let name = self.next_rule_name(hint);
                    self.rules.push(format!("{name} ::= {body}"));
                    Ok(name)
                }
            }
            other => Err(LlmRouterError::InvalidGrammar(format!(
                "unsupported JSON Schema type '{other}' at '{hint}'"
            ))),
        }
    }

    fn append_primitives(&mut self) {
        self.rules.extend([
            "string ::= \"\\\"\" ([^\"\\\\\\x7F\\x00-\\x1F] | \"\\\\\" ([\"\\\\bfnrt] | \"u\" [0-9a-fA-F]{4}))* \"\\\"\" ws".to_owned(),
            "integer ::= (\"-\"? ([0-9] | [1-9] [0-9]*)) ws".to_owned(),
            "number ::= (\"-\"? ([0-9] | [1-9] [0-9]*) (\".\" [0-9]+)? ([eE] [-+]? [0-9]+)?) ws".to_owned(),
            "boolean ::= (\"true\" | \"false\") ws".to_owned(),
            "null ::= \"null\" ws".to_owned(),
            "value ::= object | array | string | number | boolean | null".to_owned(),
            "object ::= \"{\" ws (string \":\" ws value (\",\" ws string \":\" ws value)*)? \"}\" ws".to_owned(),
            "array ::= \"[\" ws (value (\",\" ws value)*)? \"]\" ws".to_owned(),
            "ws ::= [ \\t\\n\\r]*".to_owned(),
        ]);
    }
}

fn quote_gbnf_literal(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len() + 4);
    escaped.push('"');
    for ch in raw.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c => escaped.push(c),
        }
    }
    escaped.push('"');
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_object_and_enum_schema() -> Result<()> {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "action": { "enum": ["edit", "read"] },
                "line": { "type": "integer" }
            }
        });
        let grammar = GbnfCompiler::compile_schema(&schema)?;
        let src = grammar.as_str();
        assert!(src.contains("root ::="));
        assert!(src.contains("\\\"edit\\\""));
        assert!(src.contains("integer"));
        assert!(grammar.rule_count() >= 10);
        Ok(())
    }

    #[test]
    fn rejects_empty_enum() {
        let schema = serde_json::json!({ "enum": [] });
        assert!(GbnfCompiler::compile_schema(&schema).is_err());
    }
}
