//! Dossiers de l'application, et reprise des données de l'ancien nom (SSHRUST).
//!
//! Au premier lancement sous le nom Roselet, les dossiers `sshrust` (hôtes, coffre chiffré,
//! `known_hosts`, réglages, plugins et leurs données) sont COPIÉS vers `roselet`. L'ancien
//! dossier n'est jamais modifié. La copie se fait à côté, puis prend sa place en un seul
//! renommage : une copie interrompue n'est jamais prise pour un dossier complet.
//!
//! Si la reprise échoue, l'ancien dossier sert encore pour ce lancement. S'ouvrir vide serait
//! pire : l'utilisateur croirait ses hôtes perdus, et les clés de serveur déjà approuvées
//! seraient redemandées comme si elles étaient inconnues.

use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

const NAME: &str = "roselet";
const PREVIOUS: &str = "sshrust";
/// Profondeur maximale copiée (un lien symbolique peut former une boucle).
const MAX_DEPTH: usize = 16;

/// Ce que la reprise a donné, à dire à l'utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Import {
    /// Rien à reprendre, ou déjà fait.
    None,
    /// Données copiées ; l'ancien dossier est toujours là.
    Done { previous: PathBuf },
    /// Copie impossible : l'ancien dossier est utilisé pour ce lancement.
    Failed { error: String },
}

#[derive(Debug, Clone)]
pub struct AppDirs {
    /// `hosts.toml`, `vault.age`, `known_hosts`, `settings.toml`, `plugins.toml`.
    pub config: PathBuf,
    /// `plugins/` et `plugin-data/` (le même dossier que `config` sous macOS).
    pub data: PathBuf,
    pub import: Import,
}

impl AppDirs {
    /// Dossiers de l'OS. Rien n'est copié pendant un essai (`ROSELET_HOSTS_FILE` défini).
    pub fn detect() -> Option<Self> {
        let new = directories::ProjectDirs::from("", "", NAME)?;
        let old = directories::ProjectDirs::from("", "", PREVIOUS)?;
        if crate::env::var_os("ROSELET_HOSTS_FILE").is_some() {
            return Some(Self {
                config: new.config_dir().to_owned(),
                data: new.data_dir().to_owned(),
                import: Import::None,
            });
        }
        Some(Self::resolve(
            (old.config_dir(), new.config_dir()),
            (old.data_dir(), new.data_dir()),
        ))
    }

    /// Chaque couple est (ancien dossier, nouveau dossier).
    fn resolve(config: (&Path, &Path), data: (&Path, &Path)) -> Self {
        let mut import = Import::None;
        let mut choose = |(old, new): (&Path, &Path)| match adopt(old, new) {
            Ok(copied) => {
                if copied && import == Import::None {
                    import = Import::Done {
                        previous: old.to_owned(),
                    };
                }
                new.to_owned()
            }
            Err(error) => {
                import = Import::Failed {
                    error: error.to_string(),
                };
                old.to_owned()
            }
        };
        let config = choose(config);
        let data = choose(data);
        Self {
            config,
            data,
            import,
        }
    }
}

/// Copie `old` vers `new` si `new` est absent ou vide. `true` si quelque chose a été copié.
fn adopt(old: &Path, new: &Path) -> Result<bool> {
    if has_content(new)? || !has_content(old)? {
        return Ok(false);
    }
    if let Some(parent) = new.parent() {
        private_dir(parent)?;
    }
    let mut staging = new.as_os_str().to_owned();
    staging.push(format!(".import-{}", std::process::id()));
    let staging = PathBuf::from(staging);
    let _ = std::fs::remove_dir_all(&staging);
    let moved = copy_dir(old, &staging, 0).and_then(|()| {
        // `remove_dir` ne retire qu'un dossier vide (Windows refuse de renommer par-dessus).
        let _ = std::fs::remove_dir(new);
        std::fs::rename(&staging, new)
    });
    if let Err(error) = moved {
        let _ = std::fs::remove_dir_all(&staging);
        // Une autre fenêtre lancée en même temps a pu finir la première : c'est bon aussi.
        return if has_content(new).unwrap_or(false) {
            Ok(false)
        } else {
            Err(error)
        };
    }
    Ok(true)
}

/// Un dossier illisible est une erreur, pas un dossier vide.
fn has_content(dir: &Path) -> Result<bool> {
    match std::fs::read_dir(dir) {
        Ok(mut entries) => entries.next().transpose().map(|e| e.is_some()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Crée un dossier (et ses parents absents) en 0700.
fn private_dir(dir: &Path) -> Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

fn copy_dir(from: &Path, to: &Path, depth: usize) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(Error::other(format!("{} : trop profond", from.display())));
    }
    private_dir(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        // `metadata` suit les liens : un `hosts.toml` lié à un dépôt de réglages est copié.
        let kind = match std::fs::metadata(&source) {
            Ok(metadata) => metadata.file_type(),
            // Lien cassé, ou fichier temporaire disparu entre-temps.
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        if kind.is_dir() {
            copy_dir(&source, &target, depth + 1)?;
        } else if kind.is_file() {
            // `fs::copy` garde les droits (0600 pour le coffre et les hôtes).
            std::fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "roselet-dirs-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    /// (racine, ancien config, nouveau config, ancien data, nouveau data), comme sous Linux.
    fn linux() -> (PathBuf, [PathBuf; 4]) {
        let root = temp();
        let dirs = [
            root.join("config/sshrust"),
            root.join("config/roselet"),
            root.join("share/sshrust"),
            root.join("share/roselet"),
        ];
        (root, dirs)
    }

    fn resolve([old_c, new_c, old_d, new_d]: &[PathBuf; 4]) -> AppDirs {
        AppDirs::resolve((old_c, new_c), (old_d, new_d))
    }

    #[test]
    fn everything_is_copied_once_and_the_old_folder_stays() {
        let (root, dirs) = linux();
        write(&dirs[0].join("hosts.toml"), "hosts");
        write(&dirs[0].join("vault.age"), "vault");
        write(&dirs[0].join("known_hosts"), "keys");
        write(&dirs[2].join("plugins/docker/plugin.wasm"), "wasm");
        write(&dirs[2].join("plugin-data/docker.json"), "data");

        let found = resolve(&dirs);
        assert_eq!((&found.config, &found.data), (&dirs[1], &dirs[3]));
        assert_eq!(
            found.import,
            Import::Done {
                previous: dirs[0].clone()
            }
        );
        for dir in [&dirs[0], &dirs[1]] {
            assert_eq!(read(&dir.join("hosts.toml")), "hosts");
            assert_eq!(read(&dir.join("vault.age")), "vault");
            assert_eq!(read(&dir.join("known_hosts")), "keys");
        }
        assert_eq!(read(&dirs[3].join("plugins/docker/plugin.wasm")), "wasm");
        assert_eq!(read(&dirs[3].join("plugin-data/docker.json")), "data");

        // Ensuite les deux vivent leur vie : rien n'est recopié par-dessus.
        write(&dirs[1].join("hosts.toml"), "changed");
        write(&dirs[0].join("hosts.toml"), "old app");
        let again = resolve(&dirs);
        assert_eq!(again.import, Import::None);
        assert_eq!(read(&dirs[1].join("hosts.toml")), "changed");
        // Aucun dossier de copie oublié.
        assert_eq!(std::fs::read_dir(root.join("config")).unwrap().count(), 2);
    }

    #[test]
    fn a_new_user_starts_in_the_new_folder() {
        let (_root, dirs) = linux();
        let found = resolve(&dirs);
        assert_eq!((&found.config, &found.data), (&dirs[1], &dirs[3]));
        assert_eq!(found.import, Import::None);
        assert!(!dirs[1].exists(), "rien n'est créé sans données");
    }

    #[test]
    fn one_shared_folder_is_copied_once() {
        // macOS : configuration et données dans le même dossier.
        let root = temp();
        let (old, new) = (root.join("sshrust"), root.join("roselet"));
        write(&old.join("hosts.toml"), "hosts");
        write(&old.join("plugins/docker/plugin.wasm"), "wasm");
        // Un nouveau dossier vide ne bloque pas la reprise.
        std::fs::create_dir_all(&new).unwrap();
        let found = AppDirs::resolve((&old, &new), (&old, &new));
        assert_eq!(found.import, Import::Done { previous: old });
        assert_eq!(read(&new.join("plugins/docker/plugin.wasm")), "wasm");
    }

    #[test]
    fn a_failed_copy_keeps_using_the_old_folder() {
        let root = temp();
        let old = root.join("sshrust");
        write(&old.join("hosts.toml"), "hosts");
        // Le parent du nouveau dossier est un fichier : la copie est impossible.
        write(&root.join("blocked"), "");
        let new = root.join("blocked/roselet");
        let found = AppDirs::resolve((&old, &new), (&old, &new));
        assert_eq!((&found.config, &found.data), (&old, &old));
        assert!(matches!(found.import, Import::Failed { .. }));
        assert_eq!(read(&old.join("hosts.toml")), "hosts");
    }

    #[cfg(unix)]
    #[test]
    fn private_files_stay_private_and_links_are_followed() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let (root, dirs) = linux();
        write(&dirs[0].join("vault.age"), "vault");
        let private = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(dirs[0].join("vault.age"), private).unwrap();
        write(&root.join("dotfiles/hosts.toml"), "linked");
        symlink(root.join("dotfiles/hosts.toml"), dirs[0].join("hosts.toml")).unwrap();
        symlink(root.join("missing"), dirs[0].join("broken")).unwrap();

        assert!(matches!(resolve(&dirs).import, Import::Done { .. }));
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&dirs[1].join("vault.age")), 0o600);
        assert_eq!(mode(&dirs[1]), 0o700);
        assert_eq!(read(&dirs[1].join("hosts.toml")), "linked");
        assert!(!dirs[1].join("broken").exists());

        // Une boucle de liens est refusée au lieu de remplir le disque.
        let (_root, looped) = linux();
        write(&looped[0].join("hosts.toml"), "hosts");
        symlink(&looped[0], looped[0].join("loop")).unwrap();
        let found = resolve(&looped);
        assert!(matches!(found.import, Import::Failed { .. }));
        assert_eq!(found.config, looped[0]);
        assert!(!looped[1].exists());
    }
}
