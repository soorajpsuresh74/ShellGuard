#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Users,
    Roles,
    Permissions,
    Policies,
    Clients,
    Sessions,
    Logs,
    Settings,
    Help,
    Account,
    Logout,
}

pub struct Navigation {
    pub current_page: Page,
    pub pages: Vec<Page>,
}

impl Navigation {
    pub fn new() -> Self {
        Self {
            current_page: Page::Dashboard,
            pages: vec![
                Page::Dashboard,
                Page::Users,
                Page::Roles,
                Page::Permissions,
                Page::Policies,
                Page::Clients,
                Page::Sessions,
                Page::Logs,
                Page::Settings,
                Page::Help,
                Page::Account,
                Page::Logout,
            ],
        }
    }
}

pub trait Navigator {
    fn current_page(&self) -> Page;
    fn next_page(&mut self);
    fn previous_page(&mut self);
    fn go_to_page(&mut self, page: Page);
    fn get_pages(&self) -> &[Page];
}
