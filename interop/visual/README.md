# Visual renderer interop evidence

The screenshot `flight-card.png` is the output of the pinned upstream React
renderer (`typescript/renderers/react` at A2UI commit
`5ff1b05f02d39f969b52a942e78e864ef3ac01fa`) rendering the message stream from
`a2ui-core/examples/interop_messages.rs` in Chromium.

The published npm `@a2ui/react@0.15.0` package does not expose a `v1_0` entry
point, so reproducing this requires building the pinned upstream workspace:

```bash
git clone https://github.com/a2ui-project/a2ui.git
cd a2ui && git checkout 5ff1b05f02d39f969b52a942e78e864ef3ac01fa
corepack enable && yarn install
yarn workspace @a2ui/e2e-web build
```

Then add a tiny Vite entry that imports `MessageProcessor` from
`@a2ui/web_core/v1_0`, `basicCatalog` from
`@a2ui/web_core/catalogs/basic/v1`, and `A2uiSurface` from `@a2ui/react`,
feed it the JSON written by the Rust example, and assert the rendered text
contains `Boarding`, `OS 87`, and `Refresh`.

For the automated headless check against the published core SDK, run
`./scripts/check-a2ui-web-core.sh`.
