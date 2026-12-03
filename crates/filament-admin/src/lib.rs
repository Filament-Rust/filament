//! Umbrella crate for the Filament Rust admin panel.
//!
//! This is an unofficial community port of Filament. It is not affiliated with,
//! endorsed by, or maintained by the Filament team.
//!
//! ```ignore
//! use filament_admin::prelude::*;
//! ```

pub mod prelude {
    pub use filament_actions::{Action, ActionResult};
    pub use filament_forms::{Select, TextInput, Toggle};
    pub use filament_infolists::TextEntry;
    pub use filament_macros::FilamentModel;
    pub use filament_notifications::{Level, Notification};
    pub use filament_panels::{
        ActionRequest, LiveRequest, LiveResponse, NavigationItem, Page, Panel, RelationManager,
        RenderHook, Resource, Shell, Tenant, act_request, global_search, live, mfa_accepts,
        tenant_path,
    };
    pub use filament_schemas::{Node, Schema};
    pub use filament_support::{
        Color, FilamentModel as FilamentRecord, HasColor, HasIcon, HasLabel, Heroicon,
    };
    pub use filament_tables::{
        ExportColumn, FilterKind, TableAction, TableFilter, TableQuery, TableTab, TextColumn,
        export_csv, page_window, parse_csv,
    };
    pub use filament_widgets::{Chart, ChartPoint, Stat};
}

pub use prelude::*;
