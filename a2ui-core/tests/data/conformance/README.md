# Pinned conformance fixtures

Copied from the A2UI repository at commit
`5ff1b05f02d39f969b52a942e78e864ef3ac01fa`:

- `express_compiler.yaml` — `conformance/agent/express/compiler.yaml`
- `express_response_parser.yaml` — `conformance/agent/express/response_parser.yaml`
- `macros.yaml` — `conformance/agent/macros/macros.yaml` (pinned for the next macro-conformance pass)
- `catalogs/*.json` — the v1.0 catalogs under `conformance/test_data/catalogs/`

The runners live in `a2ui-core/tests/conformance_express.rs` and
`a2ui-core/tests/conformance_response_parser.rs`. They deliberately skip cases
that require the legacy v0.9 envelope, unsupported format actions, or the
`is_final` part flag, and report the skipped count.
