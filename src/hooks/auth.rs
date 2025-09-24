use crate::models::User;
use leptos::prelude::*;

#[derive(Clone)]
pub struct AuthContext {
    pub user: RwSignal<Option<User>>,
}

impl AuthContext {
    pub fn set_user(&self, user: User) {
        self.user.set(Some(user));
    }

    pub fn is_authenticated(&self) -> bool {
        self.user.get().is_some()
    }

    pub fn clear_user(&self) {
        self.user.set(None);
    }
}

pub fn provide_auth() {
    let user = RwSignal::new(None);

    provide_context(AuthContext { user })
}

pub fn expect_auth() -> AuthContext {
    expect_context::<AuthContext>()
}
