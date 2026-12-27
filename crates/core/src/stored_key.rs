//! Clé SSH rangée dans le trousseau (étape 39) : lue une fois depuis son fichier, puis utilisée
//! depuis la mémoire. Le fichier d'origine n'est jamais modifié.
//!
//! La clé est gardée DÉCHIFFRÉE (format OpenSSH) : c'est le trousseau, chiffré par le mot de
//! passe maître, qui la protège. Sa passphrase, qui sert peut-être ailleurs, n'est pas gardée.

use std::fmt;
use std::path::Path;

use russh::keys::ssh_key::LineEnding;
use russh::keys::{PrivateKey, PublicKey};
use zeroize::Zeroizing;

use crate::error::{Error, Result};
use crate::known_hosts;
use crate::session::load_key;

/// Clé prête à être rangée.
pub struct StoredKey {
    pub private: Zeroizing<String>,
    /// Ligne `ssh-ed25519 AAAA… commentaire`, à copier dans `authorized_keys`.
    pub public: String,
}

// Debug écrit à la main : la clé privée ne doit jamais s'afficher.
impl fmt::Debug for StoredKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoredKey")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

/// Lit un fichier de clé privée. [`Error::KeyNeedsPassphrase`] s'il en faut une.
pub fn read_key_file(path: &Path, passphrase: Option<&str>) -> Result<StoredKey> {
    texts(&load_key(path, passphrase)?)
}

/// Relit une clé déjà rangée (import) : la clé publique est recalculée, jamais crue sur parole.
pub fn read_stored_key(private: &str) -> Result<StoredKey> {
    texts(&parse(private)?)
}

fn texts(key: &PrivateKey) -> Result<StoredKey> {
    let failed = |source: russh::keys::ssh_key::Error| Error::StoredKey {
        source: source.into(),
    };
    Ok(StoredKey {
        private: key.to_openssh(LineEnding::LF).map_err(failed)?,
        public: key.public_key().to_openssh().map_err(failed)?,
    })
}

/// Type (`ssh-ed25519`…) et empreinte SHA256 d'une ligne de clé publique ; `None` si elle est
/// illisible.
pub fn describe_public_key(line: &str) -> Option<(String, String)> {
    let key = PublicKey::from_openssh(line).ok()?;
    Some((known_hosts::key_type(&key), known_hosts::fingerprint(&key)))
}

pub(crate) fn parse(private: &str) -> Result<PrivateKey> {
    russh::keys::decode_secret_key(private, None).map_err(|source| Error::StoredKey { source })
}

#[cfg(test)]
mod tests {
    use super::*;
    use russh::keys::Algorithm;

    fn temp(name: &str, text: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("roselet-key-{}-{name}", std::process::id()));
        std::fs::write(&path, text).unwrap();
        path
    }

    fn key() -> PrivateKey {
        PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap()
    }

    #[test]
    fn a_key_file_with_a_passphrase_is_kept_without_it() {
        let locked = key().encrypt(&mut rand::rng(), "phrase de passe").unwrap();
        let path = temp("locked", &locked.to_openssh(LineEnding::LF).unwrap());
        assert!(matches!(
            read_key_file(&path, None),
            Err(Error::KeyNeedsPassphrase { .. })
        ));
        assert!(matches!(
            read_key_file(&path, Some("autre")),
            Err(Error::WrongPassphrase { .. })
        ));
        let stored = read_key_file(&path, Some("phrase de passe")).unwrap();
        let again = parse(&stored.private).unwrap();
        assert_eq!(
            again.public_key().key_data(),
            locked.public_key().key_data()
        );
        let (kind, fingerprint) = describe_public_key(&stored.public).unwrap();
        assert_eq!(kind, "ssh-ed25519");
        assert!(fingerprint.starts_with("SHA256:"));
        assert!(!format!("{stored:?}").contains("PRIVATE"));
        // Le fichier d'origine reste tel quel, toujours protégé.
        assert!(matches!(
            read_key_file(&path, None),
            Err(Error::KeyNeedsPassphrase { .. })
        ));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn anything_else_is_refused() {
        let path = temp("text", "pas une clé");
        assert!(matches!(
            read_key_file(&path, None),
            Err(Error::KeyLoad { .. })
        ));
        assert!(matches!(parse(""), Err(Error::StoredKey { .. })));
        assert!(describe_public_key("pas une clé").is_none());
        let _ = std::fs::remove_file(path);
    }
}
