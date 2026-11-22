//! Catalog views used by Express prompt generation, compilation, and validation.

use std::collections::{BTreeSet, HashMap};

use serde_json::Value;

use super::error::ExpressError;

/// The kind of value a catalog property accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyKind {
    Child,
    ChildList,
    Action,
    DynamicString,
    DynamicNumber,
    DynamicBoolean,
    DynamicStringList,
    DataBinding,
    Value,
}

/// One catalog-declared property.
#[derive(Debug, Clone)]
pub struct PropertyDef {
    pub name: String,
    pub kind: PropertyKind,
    pub required: bool,
    pub schema: Value,
}

/// A component definition in a catalog.
#[derive(Debug, Clone)]
pub struct ComponentDef {
    pub name: String,
    pub catalog_id: String,
    pub description: Option<String>,
    pub properties: Vec<PropertyDef>,
    pub required: BTreeSet<String>,
    pub checkable: bool,
}

impl ComponentDef {
    /// The ordered positional signature, e.g. `Text(text, variant)`.
    pub fn signature(&self) -> String {
        let names: Vec<String> = self
            .properties
            .iter()
            .map(|property| {
                if property.required {
                    property.name.clone()
                } else {
                    format!("{}?", property.name)
                }
            })
            .collect();
        format!("{}({})", self.name, names.join(", "))
    }

    /// Catalog properties in document order (the positional argument order).
    pub fn positional_properties(&self) -> impl Iterator<Item = &PropertyDef> {
        self.properties.iter()
    }

    pub fn property(&self, name: &str) -> Option<&PropertyDef> {
        self.properties
            .iter()
            .find(|property| property.name == name)
    }
}

/// A function definition in a catalog.
#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub name: String,
    pub catalog_id: String,
    pub description: Option<String>,
    pub args: Vec<PropertyDef>,
    pub required: BTreeSet<String>,
    pub return_type: Option<String>,
    pub allowed_callers: Option<String>,
    pub requires_user_activation: bool,
}

impl FunctionDef {
    pub fn signature(&self) -> String {
        let names: Vec<String> = self
            .args
            .iter()
            .map(|arg| {
                if arg.required {
                    arg.name.clone()
                } else {
                    format!("{}?", arg.name)
                }
            })
            .collect();
        format!("{}({})", self.name, names.join(", "))
    }
}

/// A parsed catalog definition.
#[derive(Debug, Clone)]
pub struct CatalogView {
    pub catalog_id: String,
    pub protocol_version: String,
    pub instructions: Option<String>,
    pub components: Vec<ComponentDef>,
    pub functions: Vec<FunctionDef>,
    raw: Value,
}

impl CatalogView {
    /// Parse a catalog JSON document.
    pub fn from_json(raw: Value) -> Result<Self, ExpressError> {
        let catalog_id = raw
            .get("catalogId")
            .and_then(Value::as_str)
            .ok_or_else(|| ExpressError::validation("catalog has no \"catalogId\""))?
            .to_string();
        let protocol_version = raw
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or("0.9")
            .to_string();
        if protocol_version != "1.0" {
            return Err(ExpressError::validation(format!(
                "catalog {catalog_id:?} targets A2UI {protocol_version}; Express requires a 1.0 catalog"
            )));
        }

        let mut components = Vec::new();
        if let Some(map) = raw.get("components").and_then(Value::as_object) {
            for (name, schema) in map {
                components.push(parse_component(&catalog_id, name, schema)?);
            }
        }

        let mut functions = Vec::new();
        if let Some(map) = raw.get("functions").and_then(Value::as_object) {
            for (name, schema) in map {
                functions.push(parse_function(&catalog_id, name, schema));
            }
        }

        Ok(Self {
            catalog_id,
            protocol_version,
            instructions: raw
                .get("instructions")
                .and_then(Value::as_str)
                .map(str::to_string),
            components,
            functions,
            raw,
        })
    }

    /// The raw catalog document, for schema validation.
    pub fn raw(&self) -> &Value {
        &self.raw
    }

    pub fn component(&self, name: &str) -> Option<&ComponentDef> {
        self.components
            .iter()
            .find(|component| component.name == name)
    }

    pub fn function(&self, name: &str) -> Option<&FunctionDef> {
        self.functions.iter().find(|function| function.name == name)
    }
}

/// A set of catalogs active for one surface or session.
#[derive(Debug, Clone, Default)]
pub struct CatalogSet {
    catalogs: Vec<CatalogView>,
}

impl CatalogSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_json(catalogs: impl IntoIterator<Item = Value>) -> Result<Self, ExpressError> {
        let mut set = Self::new();
        for catalog in catalogs {
            set.add(CatalogView::from_json(catalog)?);
        }
        Ok(set)
    }

    pub fn add(&mut self, catalog: CatalogView) {
        self.catalogs.push(catalog);
    }

    pub fn catalogs(&self) -> &[CatalogView] {
        &self.catalogs
    }

    pub fn is_empty(&self) -> bool {
        self.catalogs.is_empty()
    }

    pub fn catalog(&self, id: &str) -> Option<&CatalogView> {
        self.catalogs
            .iter()
            .find(|catalog| catalog.catalog_id == id)
    }

    /// Whether any active catalog declares a component with this name.
    pub fn has_component(&self, name: &str) -> bool {
        self.catalogs
            .iter()
            .any(|catalog| catalog.component(name).is_some())
    }

    /// Whether any active catalog declares a function with this name.
    pub fn has_function(&self, name: &str) -> bool {
        self.catalogs
            .iter()
            .any(|catalog| catalog.function(name).is_some())
    }

    /// Resolve a component name, honoring an explicit catalog override.
    pub fn component(
        &self,
        name: &str,
        catalog_id: Option<&str>,
    ) -> Result<&ComponentDef, ExpressError> {
        if let Some(id) = catalog_id {
            let catalog = self
                .catalog(id)
                .ok_or_else(|| ExpressError::validation(format!("unknown catalogId {id:?}")))?;
            return catalog.component(name).ok_or_else(|| {
                ExpressError::validation(format!(
                    "component {name:?} is not declared in catalog {id:?}"
                ))
            });
        }
        let matches: Vec<&ComponentDef> = self
            .catalogs
            .iter()
            .filter_map(|catalog| catalog.component(name))
            .collect();
        match matches.as_slice() {
            [component] => Ok(component),
            [] => Err(ExpressError::validation(format!(
                "unknown component {name:?}"
            ))),
            _ => Err(ExpressError::validation(format!(
                "component {name:?} is declared in multiple catalogs; add catalogId=..."
            ))),
        }
    }

    /// Resolve a function name, honoring an explicit catalog override.
    pub fn function(
        &self,
        name: &str,
        catalog_id: Option<&str>,
    ) -> Result<&FunctionDef, ExpressError> {
        if let Some(id) = catalog_id {
            let catalog = self
                .catalog(id)
                .ok_or_else(|| ExpressError::validation(format!("unknown catalogId {id:?}")))?;
            return catalog.function(name).ok_or_else(|| {
                ExpressError::validation(format!(
                    "function {name:?} is not declared in catalog {id:?}"
                ))
            });
        }
        let matches: Vec<&FunctionDef> = self
            .catalogs
            .iter()
            .filter_map(|catalog| catalog.function(name))
            .collect();
        match matches.as_slice() {
            [function] => Ok(function),
            [] => Err(ExpressError::validation(format!(
                "unknown function {name:?}"
            ))),
            _ => Err(ExpressError::validation(format!(
                "function {name:?} is declared in multiple catalogs; add catalogId=..."
            ))),
        }
    }

    /// All component names, de-duplicated, for prompt generation.
    pub fn component_names(&self) -> Vec<String> {
        let mut names = BTreeSet::new();
        for catalog in &self.catalogs {
            for component in &catalog.components {
                names.insert(component.name.clone());
            }
        }
        names.into_iter().collect()
    }

    /// All function names, de-duplicated, for prompt generation.
    pub fn function_names(&self) -> Vec<String> {
        let mut names = BTreeSet::new();
        for catalog in &self.catalogs {
            for function in &catalog.functions {
                names.insert(function.name.clone());
            }
        }
        names.into_iter().collect()
    }

    /// The catalog ID to use as the surface default: the only catalog, or the
    /// explicitly selected one. Multiple catalogs have no default.
    pub fn surface_default(&self, selected: Option<&str>) -> Option<String> {
        if let Some(id) = selected {
            return self.catalog(id).map(|catalog| catalog.catalog_id.clone());
        }
        if self.catalogs.len() == 1 {
            return Some(self.catalogs[0].catalog_id.clone());
        }
        None
    }

    /// A map of catalog ID to raw catalog, for validation callbacks.
    pub fn raw_by_id(&self) -> HashMap<String, Value> {
        self.catalogs
            .iter()
            .map(|catalog| (catalog.catalog_id.clone(), catalog.raw.clone()))
            .collect()
    }
}

fn parse_component(
    catalog_id: &str,
    name: &str,
    schema: &Value,
) -> Result<ComponentDef, ExpressError> {
    let mut required: BTreeSet<String> = BTreeSet::new();
    let mut properties = Vec::new();
    let mut seen = std::collections::HashSet::new();
    collect_properties(schema, &mut properties, &mut required, &mut seen);
    for property in &mut properties {
        property.required = required.contains(&property.name);
    }

    Ok(ComponentDef {
        name: name.to_string(),
        catalog_id: catalog_id.to_string(),
        description: schema
            .get("description")
            .and_then(Value::as_str)
            .map(str::to_string),
        properties,
        required,
        checkable: has_checkable(schema),
    })
}

fn has_checkable(schema: &Value) -> bool {
    if schema
        .get("$ref")
        .and_then(Value::as_str)
        .is_some_and(|reference| reference.ends_with("/Checkable"))
    {
        return true;
    }
    if schema
        .get("properties")
        .and_then(|properties| properties.get("@checks"))
        .is_some()
    {
        return true;
    }
    schema
        .get("allOf")
        .and_then(Value::as_array)
        .is_some_and(|branches| branches.iter().any(has_checkable))
}

fn collect_properties(
    schema: &Value,
    properties: &mut Vec<PropertyDef>,
    required: &mut BTreeSet<String>,
    seen: &mut std::collections::HashSet<String>,
) {
    if let Some(branches) = schema.get("allOf").and_then(Value::as_array) {
        for branch in branches {
            collect_properties(branch, properties, required, seen);
        }
    }
    if let Some(items) = schema.get("required").and_then(Value::as_array) {
        for item in items.iter().filter_map(Value::as_str) {
            required.insert(item.to_string());
        }
    }
    if let Some(map) = schema.get("properties").and_then(Value::as_object) {
        for (property_name, property_schema) in map {
            if property_name == "component"
                || property_name == "id"
                || property_name.starts_with('@')
            {
                continue;
            }
            if !seen.insert(property_name.clone()) {
                continue;
            }
            properties.push(PropertyDef {
                name: property_name.clone(),
                kind: property_kind(property_schema),
                required: false,
                schema: property_schema.clone(),
            });
        }
    }
}

fn parse_function(catalog_id: &str, name: &str, schema: &Value) -> FunctionDef {
    let args_schema = schema
        .get("properties")
        .and_then(|properties| properties.get("args"));
    let required: BTreeSet<String> = args_schema
        .and_then(|args| args.get("required"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();

    let mut args = Vec::new();
    if let Some(map) = args_schema
        .and_then(|args| args.get("properties"))
        .and_then(Value::as_object)
    {
        for (arg_name, arg_schema) in map {
            args.push(PropertyDef {
                name: arg_name.clone(),
                kind: property_kind(arg_schema),
                required: required.contains(arg_name),
                schema: arg_schema.clone(),
            });
        }
    }

    FunctionDef {
        name: name.to_string(),
        catalog_id: catalog_id.to_string(),
        description: schema
            .get("description")
            .and_then(Value::as_str)
            .map(str::to_string),
        args,
        required,
        return_type: schema
            .get("returnType")
            .and_then(Value::as_str)
            .map(str::to_string),
        allowed_callers: schema
            .get("allowedCallers")
            .and_then(Value::as_str)
            .map(str::to_string),
        requires_user_activation: schema
            .get("requiresUserActivation")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

fn property_kind(schema: &Value) -> PropertyKind {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        if reference.ends_with("/Child") {
            return PropertyKind::Child;
        }
        if reference.ends_with("/ChildList") {
            return PropertyKind::ChildList;
        }
        if reference.ends_with("/Action") {
            return PropertyKind::Action;
        }
        if reference.ends_with("/DynamicString") {
            return PropertyKind::DynamicString;
        }
        if reference.ends_with("/DynamicNumber") {
            return PropertyKind::DynamicNumber;
        }
        if reference.ends_with("/DynamicBoolean") {
            return PropertyKind::DynamicBoolean;
        }
        if reference.ends_with("/DynamicStringList") {
            return PropertyKind::DynamicStringList;
        }
        if reference.ends_with("/DataBinding") {
            return PropertyKind::DataBinding;
        }
    }
    if schema.get("type").and_then(Value::as_str) == Some("array")
        && schema
            .get("items")
            .and_then(|items| items.get("$ref"))
            .and_then(Value::as_str)
            .is_some_and(|reference| reference.ends_with("/ComponentId"))
    {
        return PropertyKind::ChildList;
    }
    PropertyKind::Value
}
