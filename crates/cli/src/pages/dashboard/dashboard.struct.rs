use crate::components::navigation::Navigation;

pub struct Dashboard {
    pub navigation: Navigation,
    pub tenant: Option<String>,
}

impl Dashboard {
    pub fn new() -> Self {
        Self {
            navigation: Navigation::new(),
            tenant: None,
        }
    }
}

#[derive(PartialEq)]
pub enum DashboardAction {
    None,
    Exit,
    Logout,
}