//! Identity and session use cases and their helpers (design D2).

mod activate_user;
mod admin_change;
mod authenticate;
mod authenticate_basic;
mod basic_permit;
mod bootstrap;
mod change_own_password;
mod context;
mod create_user;
mod deactivate_user;
mod detached;
#[cfg(any(test, feature = "memory"))]
mod doubles;
#[cfg(test)]
pub(crate) mod fixtures;
mod gate;
mod hasher;
mod issue;
mod login;
mod logout;
mod no_session;
mod one_time;
mod queries;
mod reset_password;
mod retry;
mod set_user_role;
mod settings;
#[cfg(test)]
mod source_tests;
mod throttle;
mod unlock_login;

pub use activate_user::ActivateUser;
pub use authenticate::{Authenticated, authenticate, authenticate_passive};
pub use authenticate_basic::{BasicCredentials, BasicPrincipal, authenticate_basic};
pub use basic_permit::{BasicPermit, BasicPool};
pub use bootstrap::{BootstrapOutcome, bootstrap_administrator};
pub use change_own_password::{ChangeOwnPassword, ChangeOwnPasswordInput};
pub use context::IdentityContext;
pub use create_user::{CreateUser, CreateUserInput};
pub use deactivate_user::DeactivateUser;
pub use detached::{DetachedResult, DetachedSlot, DetachedTasks, record_security_event};
#[cfg(any(test, feature = "memory"))]
pub use doubles::BlockingHasher;
#[cfg(test)]
pub use doubles::PanickingHasher;
pub use gate::{HashGate, HashPermit};
pub use hasher::{Argon2Hasher, Argon2Params, HashFailure, PasswordHasher};
pub(crate) use issue::random_uuid;
pub use issue::{IssuedSession, NONCE_BYTES, new_request_id, random_nonce};
pub use login::{Login, LoginInput, LoginOutcome};
pub use logout::Logout;
pub use one_time::IssuedPassword;
pub use queries::{
    GetLoginForm, GetOwnPasswordForm, GetOwnProfile, GetUser, GetUserForm, ListUsers,
    ListUsersInput, LoginForm, OwnPasswordForm, OwnProfile, UserDetail, UserForm,
};
pub use reset_password::ResetPassword;
pub use retry::serializable_once_more;
pub use set_user_role::{SetUserRole, SetUserRoleInput};
pub use settings::IdentitySettings;
pub use unlock_login::UnlockLogin;
