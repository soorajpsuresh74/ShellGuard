//! ShellGuard core: the pure domain layer.
//!
//! This crate knows nothing about HTTP frameworks or concrete databases. It
//! defines the [`store::Store`] trait that storage backends implement and the
//! [`auth::service::AuthService`] that the HTTP layer calls.

pub mod auth;
pub mod domain;
pub mod security;
pub mod store;
