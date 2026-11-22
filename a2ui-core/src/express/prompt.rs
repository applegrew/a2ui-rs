//! Express prompt generation derived from catalog schemas.

use super::catalog::CatalogSet;
use super::macros::MacroRegistry;

/// Build the Express system-prompt section for the active catalogs.
///
/// Signatures, function names, and constraints come from the catalogs; nothing
/// here is catalog-specific.
pub fn build_express_prompt(
    catalogs: &CatalogSet,
    macros: Option<&MacroRegistry>,
    examples: &[String],
) -> String {
    let mut prompt = String::new();
    prompt.push_str(
        "You generate user interfaces in A2UI Express. Write each layout inside \
         <a2ui> ... </a2ui> sentinel tags and keep conversational prose outside them.\n\n",
    );
    prompt.push_str(
        "## Syntax\n\n\
         - Assign components to variables: `name = Component(arg1, key=value)`.\n\
         - Use `root = ...` for the surface root.\n\
         - Use `surface(\"id\")` to name the surface; omit it to use `default_surface`.\n\
         - Use `$/path = value` for data-model assignments.\n\
         - Use `_template(path, component)` for list templates and `Event(\"name\")` for actions.\n\
         - `Event(\"name\", userMessage=...)` resolves a dynamic user message.\n\
         - `@index(offset?)` is available inside templates.\n\
         - Add a check list such as `[?required(\"Required\")]` to validate an input component.\n\n",
    );

    if catalogs.catalogs().len() > 1 {
        prompt.push_str("## Catalogs\n\n");
        for catalog in catalogs.catalogs() {
            prompt.push_str(&format!("- {}\n", catalog.catalog_id));
        }
        prompt.push_str(
            "\nComponents and functions declared in more than one catalog need an explicit \
             `catalogId=\"...\"` argument.\n\n",
        );
    }

    prompt.push_str("## Components\n\n");
    for catalog in catalogs.catalogs() {
        for component in &catalog.components {
            prompt.push_str(&format!("- `{}`", component.signature()));
            if let Some(description) = &component.description {
                prompt.push_str(&format!(" — {description}"));
            }
            prompt.push('\n');
        }
    }

    prompt.push_str("\n## Functions\n\n");
    for catalog in catalogs.catalogs() {
        for function in &catalog.functions {
            prompt.push_str(&format!("- `{}`", function.signature()));
            if let Some(description) = &function.description {
                prompt.push_str(&format!(" — {description}"));
            }
            prompt.push('\n');
        }
    }

    let mut callable = Vec::new();
    for catalog in catalogs.catalogs() {
        for function in &catalog.functions {
            if matches!(
                function.allowed_callers.as_deref(),
                Some("agentOnly" | "rendererOrAgent")
            ) && !function.requires_user_activation
                && !callable.contains(&function.name)
            {
                callable.push(function.name.clone());
            }
        }
    }
    if !callable.is_empty() {
        let names: Vec<String> = callable.iter().map(|name| format!("`{name}`")).collect();
        prompt.push_str(&format!(
            "\nOnly these functions can be called this way: {}.\n",
            names.join(", ")
        ));
    }

    if let Some(macros) = macros {
        if !macros.definitions().is_empty() {
            prompt.push_str("\n## Macros\n\n");
            for definition in macros.definitions() {
                prompt.push_str(&format!("- `{}`", definition.signature()));
                if let Some(description) = &definition.description {
                    prompt.push_str(&format!(" — {description}"));
                }
                prompt.push('\n');
            }
        }
    }

    for catalog in catalogs.catalogs() {
        if let Some(instructions) = &catalog.instructions {
            prompt.push_str("\n## Catalog Instructions\n\n");
            prompt.push_str(instructions);
            prompt.push('\n');
        }
    }

    if !examples.is_empty() {
        prompt.push_str("\n## Examples\n\n");
        for example in examples {
            prompt.push_str("<a2ui>\n");
            prompt.push_str(example.trim());
            prompt.push_str("\n</a2ui>\n\n");
        }
    }

    prompt
}

/// Convenience wrapper for one raw catalog document.
pub fn build_express_prompt_from_json(
    catalog: serde_json::Value,
    macros: Option<&MacroRegistry>,
    examples: &[String],
) -> Result<String, super::error::ExpressError> {
    let mut catalogs = CatalogSet::new();
    catalogs.add(super::catalog::CatalogView::from_json(catalog)?);
    Ok(build_express_prompt(&catalogs, macros, examples))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn prompt_contains_signatures_and_sentinel() {
        let catalog = json!({
            "catalogId": "c",
            "protocolVersion": "1.0",
            "components": {
                "Text": {
                    "type": "object",
                    "description": "Text.",
                    "properties": {
                        "component": {"const": "Text"},
                        "text": {"$ref": "common_types.json#/$defs/DynamicString"},
                        "variant": {"type": "string"}
                    },
                    "required": ["component", "text"]
                }
            },
            "functions": {
                "formatString": {
                    "type": "object",
                    "properties": {
                        "@call": {"const": "formatString"},
                        "args": {"type": "object", "properties": {"value": {}}}
                    }
                }
            }
        });
        let catalogs = CatalogSet::from_json([catalog]).unwrap();
        let prompt = build_express_prompt(&catalogs, None, &["root = Text(\"Hi\")".to_string()]);
        assert!(prompt.contains("<a2ui>"));
        assert!(prompt.contains("Text(text"));
        assert!(prompt.contains("formatString("));
        assert!(prompt.contains("root = Text"));
        assert!(prompt.contains("default_surface"));
    }
}
