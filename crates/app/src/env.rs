//! Variables d'environnement d'essai (`ROSELET_…`).
//!
//! L'ancien nom `SSHRUST_…` est encore lu : ces variables protègent la vraie configuration
//! pendant un essai, et un ancien script l'ouvrirait sans le dire si elles étaient ignorées.

use std::ffi::OsString;

fn old_name(name: &str) -> String {
    name.replacen("ROSELET_", "SSHRUST_", 1)
}

/// Valeur de `name` (`ROSELET_…`), sinon celle de son ancien nom.
pub fn var_os(name: &str) -> Option<OsString> {
    std::env::var_os(name).or_else(|| std::env::var_os(old_name(name)))
}

/// Comme [`var_os`], en texte (`None` si la valeur n'est pas de l'UTF-8).
pub fn var(name: &str) -> Option<String> {
    var_os(name).and_then(|v| v.into_string().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_name_only_changes_the_prefix() {
        assert_eq!(old_name("ROSELET_HOSTS_FILE"), "SSHRUST_HOSTS_FILE");
        assert_eq!(var("ROSELET_NEVER_SET_ANYWHERE"), None);
    }
}
