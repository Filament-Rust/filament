# filament-admin

An unofficial community port of Filament to Laravel Rust.

This project is not affiliated with, endorsed by, or maintained by the Filament team.

```rust
use filament_admin::prelude::*;

let panel = Panel::make("admin").path("admin");
```

The React renderer lives in `ui/` and is embedded into the panel crate when it is built.
