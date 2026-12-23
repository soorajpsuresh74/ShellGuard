#[path = "login.struct.rs"]
pub mod struct_def;
#[path = "login.methods.rs"]
pub mod methods;
#[path = "login.rs"]
pub mod view;

pub use struct_def::{Login, InputMode, LoginAction, Toast, ToastLevel};
pub use methods::handle_input;
pub use view::draw_login_page;