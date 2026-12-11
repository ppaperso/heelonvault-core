//! What the signed-in user may see and do, derived from the account role.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entitlements {
    pub is_admin: bool,
}

impl Entitlements {
    pub fn new(is_admin: bool) -> Self {
        Self { is_admin }
    }

    /// Encrypted `.hvb` export of the whole database: admin role.
    pub fn can_export_backup(self) -> bool {
        self.is_admin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_admins_can_export_the_backup() {
        assert!(Entitlements::new(true).can_export_backup());
        assert!(!Entitlements::new(false).can_export_backup());
    }
}
