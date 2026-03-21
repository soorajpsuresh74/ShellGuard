#[path = "navigation.struct.rs"]
pub mod struct_def;
#[path = "navigation.methods.rs"]
pub mod methods;
#[path = "navigation.rs"]
pub mod view;

pub use struct_def::{Navigation, Navigator, Page};
pub use view::draw_navigation_menu;