//! Emit a stable 1.0 message stream for the renderer interop check.
//!
//! Run with: `cargo run -p a2ui-core --example interop_messages`

use a2ui_core::express::{
    compile_str, CatalogSet, CompileOptions, MacroDef, MacroParam, MacroParamType, MacroRegistry,
    TemplateComponent, TemplateValue,
};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw: serde_json::Value =
        serde_json::from_str(include_str!("../tests/data/basic_catalog_v1.json"))?;
    let catalogs = CatalogSet::from_json([raw])?;

    let flight = MacroDef::new(
        "FlightCard",
        TemplateComponent::new("Card").arg(
            "child",
            TemplateValue::component(TemplateComponent::new("Column").arg(
                "children",
                TemplateValue::List(vec![
                        TemplateValue::component(
                            TemplateComponent::new("Text")
                                .arg("text", TemplateValue::Literal(json!("# OS 87"))),
                        ),
                        TemplateValue::component(
                            TemplateComponent::new("Text")
                                .arg("text", TemplateValue::param("status")),
                        ),
                        TemplateValue::component(
                            TemplateComponent::new("Button").arg(
                                "child",
                                TemplateValue::component(
                                    TemplateComponent::new("Text")
                                        .arg("text", TemplateValue::Literal(json!("Refresh"))),
                                ),
                            ).arg(
                                "action",
                                TemplateValue::Literal(json!({
                                    "event": {"name": "refreshFlight"}
                                })),
                            ),
                        ),
                    ]),
            )),
        ),
    )
    .param(MacroParam::required("status", MacroParamType::Any));
    let macros = MacroRegistry::new().with(flight)?;

    let block = compile_str(
        r#"surface("flight")
$/flight/status = "Boarding"
root = FlightCard($/flight/status)"#,
        &catalogs,
        Some(&macros),
        &CompileOptions::default(),
    )?;

    println!("{}", serde_json::to_string(&block.messages)?);
    Ok(())
}
