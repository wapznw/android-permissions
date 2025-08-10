mod error;
mod permission;
mod permission_manager;

use std::{borrow::Cow, fmt};

pub use error::{Error, Result};

pub use permission::*;
pub use permission_manager::PermissionManager;

pub mod prelude {
    pub use super::permission::*;
    pub use super::{Permission, PermissionManager};
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Permission(Cow<'static, str>);

impl fmt::Debug for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Permission(\"{}\")", self.0)
    }
}

impl Permission {
    pub const fn from_static(s: &'static str) -> Self {
        Self(Cow::Borrowed(s))
    }

    pub fn new<S: Into<String>>(s: S) -> Self {
        Self(Cow::Owned(s.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&'static str> for Permission {
    fn from(s: &'static str) -> Self {
        Self(Cow::Borrowed(s))
    }
}

impl From<String> for Permission {
    fn from(s: String) -> Self {
        Self(Cow::Owned(s))
    }
}

impl AsRef<str> for Permission {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
