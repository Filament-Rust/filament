# Filament Rust

Use this when editing an app that depends on `filament-admin`.

The panel is an unofficial community port. It is not affiliated with the Filament team.

- Describe forms, tables and actions in Rust. The browser only draws the JSON tree.
- A live field posts to `/_filament/live`. Do not recompute its value in the client.
- An action posts to `/_filament/action`.
- Read a column through `FilamentModel`. Reject unknown column names before building SQL.
- The renderer is served from `/vendor/filament/renderer.js`. Register a custom component with `window.FilamentRust.register(name, component)`.
