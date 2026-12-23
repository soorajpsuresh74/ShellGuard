use crate::models::UserDto;

#[derive(Debug, Clone)]
pub struct AuthState {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub user: Option<UserDto>,
    pub expires_in: Option<u64>,
    pub tenant: Option<String>,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            access_token: None,
            refresh_token: None,
            user: None,
            expires_in: None,
            tenant: None,
        }
    }
}

impl AuthState {
    pub fn is_logged_in(&self) -> bool {
        self.access_token.is_some()
    }

    pub fn logout(&mut self) {
        self.access_token = None;
        self.refresh_token = None;
        self.user = None;
        self.tenant = None;
    }
}
