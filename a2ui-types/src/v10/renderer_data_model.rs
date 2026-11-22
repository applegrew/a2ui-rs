use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The renderer data models for all active surfaces, sent as transport metadata
/// under `a2uiRendererDataModel` when data-model sync is enabled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RendererDataModel {
    /// Protocol version — always `"1.0"`.
    pub version: String,

    /// A map of surface IDs to their current data models.
    pub surfaces: BTreeMap<String, serde_json::Value>,
}

impl RendererDataModel {
    /// Create an empty v1.0 data-model snapshot.
    pub fn new() -> Self {
        Self {
            version: "1.0".to_string(),
            surfaces: BTreeMap::new(),
        }
    }
}

impl Default for RendererDataModel {
    fn default() -> Self {
        Self::new()
    }
}
