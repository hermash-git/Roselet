//! Accords de l'utilisateur (`plugins.toml`, dossier de configuration) : quel `.wasm` (par son
//! empreinte SHA-256) peut tourner, avec quelles permissions. Un fichier changé ou une
//! permission nouvelle dans le manifeste = nouvel accord demandé, jamais accepté en silence.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use roselet_plugin_api::Permission;
use serde::{Deserialize, Serialize};

use crate::Found;

/// Accord donné à un plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    /// Empreinte SHA-256 (hexadécimal) du `.wasm` accordé.
    pub sha256: String,
    /// Permissions demandées par le manifeste au moment de l'accord.
    #[serde(default)]
    pub asked: Vec<Permission>,
    /// Permissions accordées (sous-ensemble de `asked` : l'utilisateur peut en retirer).
    #[serde(default)]
    pub granted: Vec<Permission>,
    #[serde(default)]
    pub enabled: bool,
    /// Hôtes où Docker est permis (avec la permission `docker`), choisis un par un.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub docker_hosts: Vec<u64>,
}

/// Ce que Roselet peut faire d'un plugin trouvé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Jamais accordé : à demander.
    New,
    /// Le `.wasm` a changé depuis l'accord : à redemander.
    Changed,
    /// Le manifeste demande des permissions qui n'étaient pas demandées à l'accord.
    MorePermissions(Vec<Permission>),
    /// Accordé mais désactivé par l'utilisateur.
    Disabled,
    /// Peut tourner avec ces permissions.
    Ready(Vec<Permission>),
}

/// Origine d’un plugin installé depuis GitHub (absent = copié à la main).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Installed {
    /// Dépôt `auteur/nom`.
    pub repo: String,
    /// Clé publique minisign retenue à la première installation : toute mise à jour doit être
    /// signée par elle.
    pub key: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    /// Lus un par un : un accord illisible ne doit pas bloquer les autres plugins.
    #[serde(default)]
    plugin: BTreeMap<String, toml::Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    installed: BTreeMap<String, Installed>,
}

/// Fichier des accords.
#[derive(Debug)]
pub struct Approvals {
    path: PathBuf,
    entries: BTreeMap<String, Approval>,
    /// Accords que cette version ne comprend pas (permission d'une version suivante) : ils
    /// n'accordent rien ici et sont réécrits tels quels.
    unreadable: BTreeMap<String, toml::Value>,
    installed: BTreeMap<String, Installed>,
}

impl Approvals {
    /// Lit le fichier ; absent = aucun accord. Un fichier illisible n'accorde RIEN (et n'est
    /// pas écrasé tant qu'aucun accord n'est donné).
    pub fn load(path: &Path) -> Result<Self, String> {
        let file = match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str::<File>(&text).map_err(|e| e.to_string())?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => File::default(),
            Err(e) => return Err(e.to_string()),
        };
        let mut entries = BTreeMap::new();
        let mut unreadable = BTreeMap::new();
        for (id, value) in file.plugin {
            match value.clone().try_into::<Approval>() {
                Ok(approval) => {
                    entries.insert(id, approval);
                }
                Err(_) => {
                    unreadable.insert(id, value);
                }
            }
        }
        Ok(Self {
            path: path.to_owned(),
            entries,
            unreadable,
            installed: file.installed,
        })
    }

    pub fn get(&self, id: &str) -> Option<&Approval> {
        self.entries.get(id)
    }

    /// État d'un plugin trouvé par rapport à son accord.
    pub fn status(&self, found: &Found) -> Status {
        let Some(approval) = self.entries.get(&found.manifest.id) else {
            return Status::New;
        };
        if approval.sha256 != found.sha256 {
            return Status::Changed;
        }
        let more: Vec<Permission> = found
            .manifest
            .permissions
            .iter()
            .filter(|p| !approval.asked.contains(p))
            .copied()
            .collect();
        if !more.is_empty() {
            return Status::MorePermissions(more);
        }
        if !approval.enabled {
            return Status::Disabled;
        }
        // Une permission retirée du manifeste n'est plus donnée, même si elle était accordée.
        let granted = approval
            .granted
            .iter()
            .filter(|p| found.manifest.permissions.contains(p))
            .copied()
            .collect();
        Status::Ready(granted)
    }

    /// Accorde (ou réaccorde) ce `.wasm` avec les permissions choisies parmi celles demandées.
    pub fn approve(&mut self, found: &Found, granted: &[Permission]) -> std::io::Result<()> {
        let asked = found.manifest.permissions.clone();
        let mut granted: Vec<Permission> = granted
            .iter()
            .filter(|p| asked.contains(p))
            .copied()
            .collect();
        granted.sort();
        granted.dedup();
        // Un nouvel accord (mise à jour, fichier changé) garde les hôtes Docker déjà choisis,
        // seulement si la permission reste accordée.
        let docker_hosts = match self.entries.get(&found.manifest.id) {
            Some(old) if granted.contains(&Permission::Docker) => old.docker_hosts.clone(),
            _ => Vec::new(),
        };
        self.unreadable.remove(&found.manifest.id);
        self.entries.insert(
            found.manifest.id.clone(),
            Approval {
                sha256: found.sha256.clone(),
                asked,
                granted,
                enabled: true,
                docker_hosts,
            },
        );
        self.save()
    }

    /// Active ou désactive un plugin déjà accordé.
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> std::io::Result<()> {
        if let Some(approval) = self.entries.get_mut(id) {
            approval.enabled = enabled;
            self.save()?;
        }
        Ok(())
    }

    /// Retire une permission accordée (révocation).
    pub fn revoke(&mut self, id: &str, permission: Permission) -> std::io::Result<()> {
        if let Some(approval) = self.entries.get_mut(id) {
            approval.granted.retain(|p| *p != permission);
            if permission == Permission::Docker {
                approval.docker_hosts.clear();
            }
            self.save()?;
        }
        Ok(())
    }

    /// Permet ou retire Docker sur un hôte (seulement avec la permission `docker`).
    pub fn set_docker_host(&mut self, id: &str, host: u64, on: bool) -> std::io::Result<()> {
        if let Some(approval) = self
            .entries
            .get_mut(id)
            .filter(|a| a.granted.contains(&Permission::Docker))
        {
            approval.docker_hosts.retain(|h| *h != host);
            if on {
                approval.docker_hosts.push(host);
                approval.docker_hosts.sort_unstable();
            }
            self.save()?;
        }
        Ok(())
    }

    /// Hôte supprimé : plus aucun plugin n'y a Docker. Renvoie les plugins concernés.
    pub fn forget_docker_host(&mut self, host: u64) -> std::io::Result<Vec<String>> {
        let mut changed = Vec::new();
        for (id, approval) in &mut self.entries {
            if approval.docker_hosts.contains(&host) {
                approval.docker_hosts.retain(|h| *h != host);
                changed.push(id.clone());
            }
        }
        let mut save = !changed.is_empty();
        for value in self.unreadable.values_mut() {
            if let Some(hosts) = value.get_mut("docker_hosts").and_then(|v| v.as_array_mut()) {
                let before = hosts.len();
                hosts.retain(|h| h.as_integer() != i64::try_from(host).ok());
                save |= hosts.len() != before;
            }
        }
        if save {
            self.save()?;
        }
        Ok(changed)
    }

    /// Hôtes renumérotés (étape 40) : l'accès Docker suit chaque hôte. Un accord que cette
    /// version ne sait pas lire suit aussi, sans être interprété.
    pub fn renumber_docker_hosts(
        &mut self,
        ids: &std::collections::HashMap<u64, u64>,
    ) -> std::io::Result<()> {
        for approval in self.entries.values_mut() {
            for host in &mut approval.docker_hosts {
                *host = ids.get(host).copied().unwrap_or(*host);
            }
            approval.docker_hosts.sort_unstable();
        }
        for value in self.unreadable.values_mut() {
            let hosts = value.get_mut("docker_hosts").and_then(|v| v.as_array_mut());
            for host in hosts.into_iter().flatten() {
                let new = host
                    .as_integer()
                    .and_then(|h| ids.get(&u64::try_from(h).ok()?))
                    .and_then(|&id| i64::try_from(id).ok());
                if let Some(id) = new {
                    *host = toml::Value::Integer(id);
                }
            }
        }
        self.save()
    }

    /// Fichier des accords.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Oublie l'accord (plugin supprimé).
    pub fn forget(&mut self, id: &str) -> std::io::Result<()> {
        if self.entries.remove(id).is_some() | self.unreadable.remove(id).is_some() {
            self.save()?;
        }
        Ok(())
    }

    /// Origine d’un plugin installé depuis GitHub.
    pub fn installed(&self, id: &str) -> Option<&Installed> {
        self.installed.get(id)
    }

    /// Retient l’origine et la clé d’un plugin installé depuis GitHub.
    pub fn set_installed(&mut self, id: &str, installed: Installed) -> std::io::Result<()> {
        self.installed.insert(id.to_owned(), installed);
        self.save()
    }

    /// Plugin désinstallé : accord et origine oubliés (une réinstallation retiendra une
    /// nouvelle clé).
    pub fn uninstalled(&mut self, id: &str) -> std::io::Result<()> {
        self.entries.remove(id);
        self.unreadable.remove(id);
        self.installed.remove(id);
        self.save()
    }

    fn save(&self) -> std::io::Result<()> {
        let mut plugin = self.unreadable.clone();
        for (id, approval) in &self.entries {
            let value = toml::Value::try_from(approval).map_err(std::io::Error::other)?;
            plugin.insert(id.clone(), value);
        }
        let file = File {
            plugin,
            installed: self.installed.clone(),
        };
        let text = toml::to_string(&file).map_err(std::io::Error::other)?;
        crate::files::write_private(&self.path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Manifest;

    fn found(sha: &str, permissions: &str) -> Found {
        let manifest = Manifest::parse(&format!(
            "id = \"hello\"\nname = \"Hello\"\nversion = \"0.1.0\"\napi = \"0.1\"\n\
             permissions = [{permissions}]\n"
        ))
        .unwrap();
        Found {
            dir: PathBuf::from("/nowhere/hello"),
            manifest,
            sha256: sha.into(),
        }
    }

    #[test]
    fn approval_is_tied_to_the_module_and_to_the_asked_permissions() {
        let dir = crate::files::temp_dir();
        let path = dir.join("plugins.toml");
        let mut approvals = Approvals::load(&path).unwrap();
        let plugin = found("aa", "\"hosts.read\", \"storage\"");
        assert_eq!(approvals.status(&plugin), Status::New);

        approvals.approve(&plugin, &[Permission::Storage]).unwrap();
        assert_eq!(
            approvals.status(&plugin),
            Status::Ready(vec![Permission::Storage])
        );
        // Relu depuis le disque.
        let approvals = Approvals::load(&path).unwrap();
        assert_eq!(
            approvals.status(&plugin),
            Status::Ready(vec![Permission::Storage])
        );
        // Autre fichier = nouvel accord.
        assert_eq!(
            approvals.status(&found("bb", "\"hosts.read\", \"storage\"")),
            Status::Changed
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn a_new_permission_is_asked_again_but_a_revoked_one_is_not() {
        let dir = crate::files::temp_dir();
        let mut approvals = Approvals::load(&dir.join("plugins.toml")).unwrap();
        let before = found("aa", "\"storage\"");
        approvals.approve(&before, &[Permission::Storage]).unwrap();
        // La même version qui demanderait plus : redemandé.
        let more = found("aa", "\"storage\", \"hosts.read\"");
        assert_eq!(
            approvals.status(&more),
            Status::MorePermissions(vec![Permission::HostsRead])
        );
        // Révoquée par l'utilisateur : le plugin tourne sans, sans redemander.
        approvals.revoke("hello", Permission::Storage).unwrap();
        assert_eq!(approvals.status(&before), Status::Ready(vec![]));
        approvals.set_enabled("hello", false).unwrap();
        assert_eq!(approvals.status(&before), Status::Disabled);
        // Une permission non demandée ne peut pas être accordée.
        let mut fresh = Approvals::load(&dir.join("other.toml")).unwrap();
        fresh.approve(&before, &[Permission::HostsRead]).unwrap();
        assert_eq!(fresh.status(&before), Status::Ready(vec![]));
    }

    #[test]
    fn docker_hosts_are_chosen_one_by_one_and_follow_the_permission() {
        let dir = crate::files::temp_dir();
        let path = dir.join("plugins.toml");
        let mut approvals = Approvals::load(&path).unwrap();
        let plugin = found("aa", "\"docker\"");
        approvals.approve(&plugin, &[Permission::Docker]).unwrap();
        let hosts = |a: &Approvals| a.get("hello").unwrap().docker_hosts.clone();
        assert!(hosts(&approvals).is_empty(), "aucun hôte sans geste");
        approvals.set_docker_host("hello", 9, true).unwrap();
        approvals.set_docker_host("hello", 3, true).unwrap();
        approvals.set_docker_host("hello", 9, true).unwrap();
        assert_eq!(hosts(&Approvals::load(&path).unwrap()), vec![3, 9]);
        approvals.set_docker_host("hello", 3, false).unwrap();
        assert_eq!(hosts(&approvals), vec![9]);
        // Nouvel accord (mise à jour) avec Docker : les hôtes restent ; sans Docker : oubliés.
        approvals
            .approve(&found("bb", "\"docker\""), &[Permission::Docker])
            .unwrap();
        assert_eq!(hosts(&approvals), vec![9]);
        approvals.revoke("hello", Permission::Docker).unwrap();
        assert!(hosts(&approvals).is_empty());
        approvals.set_docker_host("hello", 9, true).unwrap();
        assert!(
            hosts(&approvals).is_empty(),
            "pas d’hôte sans la permission"
        );
        approvals.approve(&found("cc", "\"docker\""), &[]).unwrap();
        assert!(hosts(&approvals).is_empty());
    }

    #[test]
    fn a_deleted_host_loses_docker_in_every_plugin() {
        let dir = crate::files::temp_dir();
        let path = dir.join("plugins.toml");
        let mut approvals = Approvals::load(&path).unwrap();
        approvals
            .approve(&found("aa", "\"docker\""), &[Permission::Docker])
            .unwrap();
        approvals.set_docker_host("hello", 3, true).unwrap();
        approvals.set_docker_host("hello", 9, true).unwrap();
        assert_eq!(approvals.forget_docker_host(3).unwrap(), ["hello"]);
        assert!(approvals.forget_docker_host(3).unwrap().is_empty());
        let saved = Approvals::load(&path).unwrap();
        assert_eq!(saved.get("hello").unwrap().docker_hosts, [9]);
    }

    #[test]
    fn an_unreadable_file_grants_nothing() {
        let dir = crate::files::temp_dir();
        let path = dir.join("plugins.toml");
        std::fs::write(&path, "[plugin.hello\nsha256 = 12\n").unwrap();
        assert!(Approvals::load(&path).is_err());
    }

    /// Accord écrit par une version suivante de l'app : seul ce plugin est bloqué, et son
    /// accord revient intact avec cette version.
    #[test]
    fn an_unknown_permission_blocks_only_its_plugin_and_is_kept() {
        let dir = crate::files::temp_dir();
        let path = dir.join("plugins.toml");
        let future = "asked = [\"docker\", \"docker.future\"]\n\
                      granted = [\"docker\", \"docker.future\"]\n\
                      enabled = true\ndocker_hosts = [3, 9]\n";
        std::fs::write(
            &path,
            format!(
                "[plugin.docker]\nsha256 = \"dd\"\n{future}\n\
                 [plugin.hello]\nsha256 = \"aa\"\nasked = [\"storage\"]\n\
                 granted = [\"storage\"]\nenabled = true\n\n\
                 [installed.docker]\nrepo = \"a/b\"\nkey = \"K\"\n"
            ),
        )
        .unwrap();
        let mut approvals = Approvals::load(&path).unwrap();
        let hello = found("aa", "\"storage\"");
        assert_eq!(
            approvals.status(&hello),
            Status::Ready(vec![Permission::Storage])
        );
        assert!(approvals.get("docker").is_none(), "rien n'est accordé");
        let mut docker = found("dd", "\"docker\"");
        docker.manifest.id = "docker".into();
        assert_eq!(approvals.status(&docker), Status::New);

        // Un autre accord change, un hôte est supprimé : le reste est réécrit tel quel.
        approvals.set_enabled("hello", false).unwrap();
        assert!(approvals.forget_docker_host(3).unwrap().is_empty());
        let raw = |path: &Path| -> toml::Table {
            toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        };
        let expected: toml::Table =
            toml::from_str(&format!("sha256 = \"dd\"\n{}", future.replace("3, ", ""))).unwrap();
        assert_eq!(raw(&path)["plugin"]["docker"].as_table(), Some(&expected));
        let mut approvals = Approvals::load(&path).unwrap();
        assert_eq!(approvals.status(&hello), Status::Disabled);
        assert!(approvals.installed("docker").is_some());

        // Réautorisé ici, ou oublié : l'ancien accord disparaît.
        approvals.approve(&docker, &[Permission::Docker]).unwrap();
        let mut approvals = Approvals::load(&path).unwrap();
        assert_eq!(
            approvals.get("docker").unwrap().docker_hosts,
            Vec::<u64>::new()
        );
        approvals.uninstalled("docker").unwrap();
        assert!(raw(&path)["plugin"].get("docker").is_none());
    }
}
