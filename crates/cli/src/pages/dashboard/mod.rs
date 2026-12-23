#[path = "dashboard.struct.rs"]
pub mod struct_def;
#[path = "dashboard.methods.rs"]
pub mod methods;
#[path = "dashboard.rs"]
pub mod view;

pub use struct_def::{Dashboard, DashboardAction};
pub use methods::handle_input;
pub use view::draw_dashboard_page;