# Upstream web_core interop check

This check feeds the messages produced by
`a2ui-core/examples/interop_messages.rs` (an Express `FlightCard` macro
expansion) into the upstream `@a2ui/web_core@0.15.0` v1.0 `MessageProcessor`
and verifies the surface, component tree, data model, update, and deletion.

```bash
./scripts/check-a2ui-web-core.sh
```

Node is required. The visual React/Lit renderers published on npm do not yet
expose a v1.0 entry point, so this is a headless 1.0 interop gate against the
upstream Core SDK implementation.
