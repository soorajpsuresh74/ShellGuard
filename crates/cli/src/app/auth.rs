use crate::routes::public::UserDto;


pub struct AuthState {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub user: Option<UserDto>,
}

impl AuthState {
    pub fn is_logged_in(&self) -> bool {
        self.access_token.is_some()
    }

    pub fn logout(&mut self) {
        self.access_token = None;
        self.refresh_token = None;
        self.user = None;
    }
}