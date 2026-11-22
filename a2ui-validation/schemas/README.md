# Vendored A2UI 1.0 schemas

These files are copied from the A2UI project at commit
`5ff1b05f02d39f969b52a942e78e864ef3ac01fa`:

- `specification/v1_0/json/agent_to_renderer.json`
- `specification/v1_0/json/renderer_to_agent.json`
- `specification/v1_0/json/common_types.json`
- `specification/v1_0/json/catalog_definition.json`
- `specification/v1_0/json/renderer_data_model.json`
- `specification/v1_0/json/agent_capabilities.json`
- `specification/v1_0/json/renderer_capabilities.json`
- `LICENSE` (Apache License 2.0, from the repository root)

They are embedded into `a2ui-validation` with `include_str!`. Do not edit them
by hand; update the pin and re-copy the files together.

The test catalogs under `a2ui-core/tests/data/` come from the same commit:

- `conformance/test_data/catalogs/simplified_catalog_v1_0.json`
- `catalogs/basic/v1/catalog.json`
