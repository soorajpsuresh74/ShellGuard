use crate::components::navigation::Navigation;

pub struct Dashboard {
    pub navigation: Navigation,
}

impl Dashboard {
    pub fn new() -> Self {
        Self {
            navigation: Navigation::new(),
        }
    }
}

#[derive(PartialEq)]
pub enum DashboardAction {
    None,
    Exit,
    Logout,
}