use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Which roles may invoke a catalog function.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AllowedCallers {
    #[default]
    RendererOnly,
    AgentOnly,
    RendererOrAgent,
}

/// A component definition in a catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ComponentDefinition {
    /// Human-readable description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Component property schemas, keyed by property name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<BTreeMap<String, Value>>,

    /// Required property names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<Vec<String>>,

    /// Parent component types that may contain this component.
    #[serde(rename = "allowedParents", skip_serializing_if = "Option::is_none")]
    pub allowed_parents: Option<Vec<String>>,

    /// Child component types allowed inside this component.
    #[serde(rename = "allowedChildren", skip_serializing_if = "Option::is_none")]
    pub allowed_children: Option<Vec<String>>,

    /// Optional static metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,

    /// Remaining JSON Schema keywords (`type`, `allOf`, `$ref`, …), preserved
    /// losslessly.
    #[serde(flatten)]
    pub schema: BTreeMap<String, Value>,
}

/// A function definition in a catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct FunctionDefinition {
    /// Human-readable description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// The function's return type (for example `"string"` or
    /// `"validationResult"`).
    #[serde(rename = "returnType", skip_serializing_if = "Option::is_none")]
    pub return_type: Option<String>,

    /// Which roles may invoke the function.
    #[serde(rename = "allowedCallers", skip_serializing_if = "Option::is_none")]
    pub allowed_callers: Option<AllowedCallers>,

    /// Whether a user gesture is required.
    #[serde(
        rename = "requiresUserActivation",
        skip_serializing_if = "Option::is_none"
    )]
    pub requires_user_activation: Option<bool>,

    /// Argument schemas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<BTreeMap<String, Value>>,

    /// Required argument names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<Vec<String>>,

    /// Remaining JSON Schema keywords, preserved losslessly.
    #[serde(flatten)]
    pub schema: BTreeMap<String, Value>,
}

/// A collection of component and function definitions that make up a catalog.
///
/// The typed component and function maps cover the fields A2UI tooling needs;
/// unrecognized JSON Schema keywords are preserved in each definition's
/// `schema` map so validation still has the full document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    /// Unique identifier for this catalog.
    #[serde(rename = "catalogId")]
    pub catalog_id: String,

    /// The A2UI specification version of this catalog (e.g. `"1.0"`).
    ///
    /// The spec defaults an omitted `protocolVersion` to `"0.9"`; catalogs
    /// targeting 1.0 MUST set this explicitly.
    #[serde(rename = "protocolVersion", skip_serializing_if = "Option::is_none")]
    pub protocol_version: Option<String>,

    /// Markdown-formatted design guidelines or instructions specific to this catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,

    /// Definitions for UI components supported by this catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<BTreeMap<String, ComponentDefinition>>,

    /// Definitions for functions supported by this catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub functions: Option<BTreeMap<String, FunctionDefinition>>,

    /// Optional catalog-level metadata (`{"extensions": {...}}`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,

    /// Standard JSON Schema `$schema` metadata, when present.
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,

    /// Standard JSON Schema `$id` metadata, when present.
    #[serde(rename = "$id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// Human-readable catalog title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Human-readable catalog description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl Catalog {
    /// Parse a catalog JSON document.
    pub fn from_json(value: Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value(value)
    }

    /// Whether this catalog declares A2UI 1.0 compatibility.
    pub fn targets_v1_0(&self) -> bool {
        self.protocol_version.as_deref() == Some("1.0")
    }

    pub fn component(&self, name: &str) -> Option<&ComponentDefinition> {
        self.components
            .as_ref()
            .and_then(|components| components.get(name))
    }

    pub fn function(&self, name: &str) -> Option<&FunctionDefinition> {
        self.functions
            .as_ref()
            .and_then(|functions| functions.get(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typed_definitions_preserve_schema_keywords() {
        let raw = json!({
            "catalogId": "c",
            "protocolVersion": "1.0",
            "components": {
                "Text": {
                    "type": "object",
                    "properties": {"text": {"type": "string"}},
                    "required": ["text"],
                    "allowedParents": ["Surface"]
                }
            },
            "functions": {
                "openUrl": {
                    "type": "object",
                    "returnType": "void",
                    "allowedCallers": "rendererOnly",
                    "requiresUserActivation": true
                }
            }
        });
        let catalog = Catalog::from_json(raw.clone()).unwrap();
        let text = catalog.component("Text").unwrap();
        assert_eq!(text.required.as_deref(), Some(&["text".to_string()][..]));
        assert_eq!(
            text.allowed_parents.as_deref(),
            Some(&["Surface".to_string()][..])
        );
        assert_eq!(text.schema["type"], "object");
        let open_url = catalog.function("openUrl").unwrap();
        assert_eq!(open_url.allowed_callers, Some(AllowedCallers::RendererOnly));
        assert_eq!(open_url.requires_user_activation, Some(true));
        assert_eq!(serde_json::to_value(&catalog).unwrap(), raw);
    }
}
