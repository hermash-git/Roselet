//! Export et import de la liste d'hôtes (étape 38) : ce qui part vers une autre machine, et
//! la fusion à l'arrivée. Aucun secret ici : la fusion dit seulement sous quel identifiant
//! ranger ceux du trousseau.
//!
//! Rien n'est jamais supprimé. Un élément est « le même » des deux côtés s'il a le même
//! identifiant tiré au hasard (étape 37), ou, pour les petits identifiants d'avant (1, 2, 3…,
//! donnés par chaque machine), si son contenu le dit : même adresse et même nom.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{
    Folder, Host, HostAuth, HostStore, JumpError, LogonAction, MAX_BUTTONS, NEW_IDS,
    SessionPassword, Snippet, new_id, normalize_folder,
};

/// Hôtes, snippets et dossiers tels qu'enregistrés (valeurs propres, jamais résolues).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HostData {
    #[serde(default)]
    pub hosts: Vec<Host>,
    #[serde(default, rename = "snippet", skip_serializing_if = "Vec::is_empty")]
    pub snippets: Vec<Snippet>,
    #[serde(default, rename = "folder", skip_serializing_if = "Vec::is_empty")]
    pub folders: Vec<Folder>,
}

/// Que faire d'un élément présent des deux côtés avec un contenu différent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Conflict {
    #[default]
    KeepMine,
    TakeTheirs,
}

/// Décompte par sorte d'élément.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    pub added: usize,
    /// Déjà là, à l'identique.
    pub same: usize,
    /// Déjà là, avec un contenu différent (gardé ou remplacé selon [`Conflict`]).
    pub different: usize,
}

/// Place d'un secret du fichier dans le trousseau de cette machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Merged {
    pub id: u64,
    /// Remplacer un secret déjà enregistré ici ; sinon seulement combler un manque.
    pub overwrite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MergeReport {
    pub hosts: Counts,
    pub folders: Counts,
    pub snippets: Counts,
    /// Hôtes et dossiers dont le rebond n'a pas été repris (absent du fichier, ou boucle).
    pub dropped_jumps: Vec<String>,
    /// Identifiant d'hôte dans le fichier → ici.
    pub host_ids: HashMap<u64, Merged>,
    /// Identifiant d'action ou de mot de passe à la demande dans le fichier → ici.
    pub secret_ids: HashMap<u64, Merged>,
}

/// Identifiant tiré au hasard : le même des deux côtés désigne le même élément.
pub(super) fn is_unique(id: u64) -> bool {
    NEW_IDS.contains(&id)
}

pub(super) fn same_place(a: &Host, b: &Host) -> bool {
    a.protocol == b.protocol && a.port == b.port && a.address.eq_ignore_ascii_case(&b.address)
}

/// Hôte réduit à ce qui compte pour dire « identique » : ni identifiants de secrets, ni
/// traces d'utilisation.
fn comparable(host: &Host) -> Host {
    let mut host = Host {
        id: 0,
        last_connected: None,
        fingerprint: None,
        ..host.clone()
    };
    clear_ids(&mut host.actions, &mut host.passwords);
    host
}

fn comparable_folder(folder: &Folder) -> Folder {
    let mut folder = folder.clone();
    clear_ids(&mut folder.actions, &mut folder.passwords);
    folder
}

fn clear_ids(actions: &mut [LogonAction], passwords: &mut [SessionPassword]) {
    for id in secret_ids(actions, passwords) {
        *id = 0;
    }
}

/// Actions et mots de passe sans leurs identifiants, pour comparer deux listes.
pub(super) fn comparable_secrets(
    actions: &[LogonAction],
    passwords: &[SessionPassword],
) -> (Vec<LogonAction>, Vec<SessionPassword>) {
    let (mut actions, mut passwords) = (actions.to_vec(), passwords.to_vec());
    clear_ids(&mut actions, &mut passwords);
    (actions, passwords)
}

pub(super) fn secret_ids<'a>(
    actions: &'a mut [LogonAction],
    passwords: &'a mut [SessionPassword],
) -> impl Iterator<Item = &'a mut u64> {
    actions
        .iter_mut()
        .map(|a| &mut a.id)
        .chain(passwords.iter_mut().map(|p| &mut p.id))
}

fn listed_ids(actions: &[LogonAction], passwords: &[SessionPassword]) -> Vec<u64> {
    actions
        .iter()
        .map(|a| a.id)
        .chain(passwords.iter().map(|p| p.id))
        .collect()
}

/// Identifiants des secrets qui arrivent : ceux du fichier, sauf les petits et ceux déjà pris
/// par un AUTRE élément, renumérotés (le secret d'ici ne doit jamais répondre à leur place).
struct Secrets {
    taken: HashSet<u64>,
    map: HashMap<u64, Merged>,
}

impl Secrets {
    fn adopt(
        &mut self,
        actions: &mut [LogonAction],
        passwords: &mut [SessionPassword],
        mine: &[u64],
    ) {
        for id in secret_ids(actions, passwords) {
            let old = *id;
            if !is_unique(old) || (self.taken.contains(&old) && !mine.contains(&old)) {
                *id = new_id(|id| self.taken.contains(&id));
            }
            self.taken.insert(*id);
            self.map.entry(old).or_insert(Merged {
                id: *id,
                overwrite: true,
            });
        }
    }

    /// Élément gardé : ses secrets ne servent qu'à combler un manque. Contenu identique : les
    /// deux listes se correspondent une à une ; sinon seulement par identifiant unique.
    fn keep(&mut self, theirs: &[u64], mine: &[u64], identical: bool, overwrite: bool) {
        for (index, &old) in theirs.iter().enumerate() {
            let here = if identical {
                mine.get(index).copied()
            } else {
                (is_unique(old) && mine.contains(&old)).then_some(old)
            };
            if let Some(id) = here {
                self.map.entry(old).or_insert(Merged { id, overwrite });
            }
        }
    }
}

impl HostStore {
    /// Ce qui part dans un export : ni dernière connexion, ni ancienne empreinte (la clé
    /// d'hôte part avec `known_hosts`, sinon elle sera confirmée à nouveau).
    pub fn export(&self) -> HostData {
        HostData {
            hosts: self
                .raw
                .iter()
                .map(|h| Host {
                    last_connected: None,
                    fingerprint: None,
                    ..h.clone()
                })
                .collect(),
            snippets: self.snippets.clone(),
            folders: self.folders.clone(),
        }
    }

    /// Fusionne `data` dans cette liste (en mémoire : appeler [`save`](Self::save) ensuite,
    /// ou travailler sur une copie pour un aperçu).
    pub fn merge(&mut self, data: HostData, conflict: Conflict) -> MergeReport {
        let mut report = MergeReport::default();
        let theirs_wins = conflict == Conflict::TakeTheirs;
        let mut secrets = Secrets {
            taken: self.secret_ids(),
            map: HashMap::new(),
        };

        let snippets = self.merge_snippets(data.snippets, theirs_wins, &mut report);
        let buttons = |ids: &mut Vec<u64>| {
            *ids = ids
                .iter()
                .filter_map(|b| snippets.get(b).copied())
                .collect();
            ids.truncate(MAX_BUTTONS);
        };

        // Places des hôtes d'abord : un rebond peut nommer un hôte qui vient plus loin.
        let mut places = Vec::new();
        let mut used = HashSet::new();
        for host in &data.hosts {
            let mine = self
                .raw
                .iter()
                .filter(|h| !used.contains(&h.id))
                .find(|h| h.id == host.id && (is_unique(host.id) || same_place(h, host)))
                .or_else(|| {
                    self.raw
                        .iter()
                        .filter(|h| !used.contains(&h.id))
                        .find(|h| h.name == host.name && same_place(h, host))
                })
                .map(|h| h.id);
            let id = mine.unwrap_or_else(|| {
                let taken = |id| used.contains(&id) || self.raw.iter().any(|h| h.id == id);
                if is_unique(host.id) && !taken(host.id) {
                    host.id
                } else {
                    new_id(taken)
                }
            });
            used.insert(id);
            report.host_ids.entry(host.id).or_insert(Merged {
                id,
                overwrite: mine.is_none() || theirs_wins,
            });
            places.push((id, mine.is_some()));
        }

        let mut jumps = Vec::new();
        for (mut host, (id, known)) in data.hosts.into_iter().zip(places) {
            buttons(&mut host.buttons);
            host.id = id;
            host.group = host.group.as_deref().and_then(normalize_folder);
            host.last_connected = None;
            host.fingerprint = None;
            if let Some(jump) = host.jump {
                host.jump = report.host_ids.get(&jump).map(|m| m.id);
                if host.jump.is_none() {
                    report.dropped_jumps.push(host.name.clone());
                }
            }
            let mut mine = Vec::new();
            if known && let Some(local) = self.raw(id) {
                mine = listed_ids(&local.actions, &local.passwords);
                let identical = comparable(local) == comparable(&host);
                if identical {
                    report.hosts.same += 1;
                } else {
                    report.hosts.different += 1;
                }
                if identical || !theirs_wins {
                    let theirs = listed_ids(&host.actions, &host.passwords);
                    secrets.keep(&theirs, &mine, identical, theirs_wins);
                    continue;
                }
                host.last_connected = local.last_connected;
                host.fingerprint = local
                    .fingerprint
                    .clone()
                    .filter(|_| same_place(local, &host));
            } else {
                report.hosts.added += 1;
            }
            secrets.adopt(&mut host.actions, &mut host.passwords, &mine);
            jumps.push(id);
            self.upsert(host);
        }

        let mut new_folders = Vec::new();
        for mut folder in data.folders {
            let Some(path) = normalize_folder(&folder.path) else {
                continue;
            };
            folder.path = path;
            buttons(&mut folder.buttons);
            if folder.auth == Some(HostAuth::Inherit) {
                folder.auth = None;
            }
            if let Some(jump) = folder.jump {
                folder.jump = report.host_ids.get(&jump).map(|m| m.id);
                if folder.jump.is_none() {
                    report.dropped_jumps.push(folder.path.clone());
                }
            }
            let mut mine = Vec::new();
            if let Some(local) = self.folder(&folder.path) {
                mine = listed_ids(&local.actions, &local.passwords);
                let identical = comparable_folder(local) == comparable_folder(&folder);
                if identical {
                    report.folders.same += 1;
                } else {
                    report.folders.different += 1;
                }
                if identical || !theirs_wins {
                    let theirs = listed_ids(&folder.actions, &folder.passwords);
                    secrets.keep(&theirs, &mine, identical, theirs_wins);
                    continue;
                }
            } else {
                report.folders.added += 1;
            }
            secrets.adopt(&mut folder.actions, &mut folder.passwords, &mine);
            new_folders.push(folder.path.clone());
            self.set_folder(folder);
        }

        self.drop_bad_jumps(&jumps, &new_folders, &mut report);
        report.secret_ids = secrets.map;
        report
    }

    /// Fusionne les snippets ; renvoie identifiant du fichier → identifiant ici.
    fn merge_snippets(
        &mut self,
        theirs: Vec<Snippet>,
        theirs_wins: bool,
        report: &mut MergeReport,
    ) -> HashMap<u64, u64> {
        let mut map = HashMap::new();
        for mut snippet in theirs {
            let old = snippet.id;
            let mine = self
                .snippets
                .iter()
                .find(|s| s.id == old && (is_unique(old) || s.name == snippet.name))
                .or_else(|| {
                    self.snippets
                        .iter()
                        .find(|s| s.name == snippet.name && s.command == snippet.command)
                });
            if let Some(mine) = mine {
                snippet.id = mine.id;
                if *mine == snippet {
                    report.snippets.same += 1;
                } else {
                    report.snippets.different += 1;
                    if theirs_wins {
                        self.upsert_snippet(snippet.clone());
                    }
                }
            } else {
                report.snippets.added += 1;
                if !is_unique(old) {
                    snippet.id = 0;
                }
                snippet.id = self.upsert_snippet(snippet.clone());
            }
            map.entry(old).or_insert(snippet.id);
        }
        map
    }

    /// Retire les rebonds arrivés qui forment une boucle ou une chaîne trop longue ici (ceux
    /// d'un dossier compris) : jamais un rebond qui était déjà là.
    fn drop_bad_jumps(&mut self, hosts: &[u64], folders: &[String], report: &mut MergeReport) {
        let broken = |store: &Self, id: u64| {
            matches!(
                store.jump_chain(id),
                Err(JumpError::Loop { .. } | JumpError::TooLong { .. })
            )
        };
        for &id in hosts {
            if broken(self, id) && self.raw(id).is_some_and(|h| h.jump.is_some()) {
                self.update(id, |h| h.jump = None);
                report
                    .dropped_jumps
                    .extend(self.raw(id).map(|h| h.name.clone()));
            }
        }
        for path in folders {
            if self.first_jump_error().is_none() {
                break;
            }
            if let Some(mut folder) = self.folder(path).cloned()
                && folder.jump.take().is_some()
            {
                self.set_folder(folder);
                report.dropped_jumps.push(path.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::{HighlightColor, Protocol};

    fn host(id: u64, name: &str, address: &str) -> Host {
        toml::from_str(&format!(
            "id = {id}\nname = \"{name}\"\naddress = \"{address}\"\nuser = \"root\"\nauth = {{ method = \"password\" }}"
        ))
        .unwrap()
    }

    fn password(id: u64, name: &str) -> SessionPassword {
        SessionPassword {
            id,
            name: name.into(),
            prompt: String::new(),
            enter: true,
        }
    }

    fn snippet(id: u64, name: &str, command: &str) -> Snippet {
        toml::from_str(&format!(
            "id = {id}\nname = \"{name}\"\ncommand = \"{command}\""
        ))
        .unwrap()
    }

    fn store() -> HostStore {
        HostStore::empty("/nonexistent/hosts.toml".into())
    }

    const BIG: u64 = 1 << 40;

    #[test]
    fn an_empty_machine_gets_everything_and_a_second_import_changes_nothing() {
        let mut a = store();
        let button = a.upsert_snippet(snippet(0, "disque", "df -h"));
        let bastion = a.upsert(host(0, "bastion", "10.0.0.1"));
        let mut web = host(0, "web", "10.0.0.2");
        web.jump = Some(bastion);
        web.buttons = vec![button];
        web.group = Some("Client/Site".into());
        web.passwords = vec![password(0, "sudo")];
        web.last_connected = Some(12);
        let web = a.upsert(web);
        a.set_folder(Folder {
            path: "Client".into(),
            color: Some(HighlightColor::Red),
            jump: Some(bastion),
            ..Folder::default()
        });
        let data = a.export();
        assert_eq!(data.hosts[1].last_connected, None);

        let mut b = store();
        let report = b.merge(data.clone(), Conflict::KeepMine);
        assert_eq!((report.hosts.added, report.folders.added), (2, 1));
        assert_eq!(report.snippets.added, 1);
        assert_eq!(report.dropped_jumps, Vec::<String>::new());
        assert_eq!(
            b.export(),
            data,
            "tout est arrivé, avec les mêmes identifiants"
        );
        assert_eq!(b.jump_chain(web).unwrap()[0].id, bastion);

        let report = b.merge(data.clone(), Conflict::TakeTheirs);
        assert_eq!((report.hosts.same, report.hosts.added), (2, 0));
        assert_eq!((report.folders.same, report.snippets.same), (1, 1));
        assert_eq!(b.export(), data);
    }

    #[test]
    fn small_identifiers_of_two_machines_are_never_mixed() {
        // Les deux machines ont donné « 1 » à des hôtes, des secrets et des snippets différents.
        let mut b = store();
        let mut mine = host(1, "nas", "10.0.0.9");
        mine.passwords = vec![password(1, "sudo")];
        b.upsert(mine);
        b.upsert_snippet(snippet(1, "à moi", "uptime"));

        let mut theirs = host(1, "web", "10.0.0.2");
        theirs.passwords = vec![password(1, "enable")];
        theirs.buttons = vec![1, 99];
        let mut behind = host(2, "db", "10.0.0.3");
        behind.jump = Some(1);
        let report = b.merge(
            HostData {
                hosts: vec![theirs, behind],
                snippets: vec![snippet(1, "à eux", "reboot")],
                folders: Vec::new(),
            },
            Conflict::TakeTheirs,
        );
        assert_eq!(report.hosts.added, 2);
        assert_eq!(b.raw(1).unwrap().name, "nas", "l'hôte d'ici n'a pas bougé");
        let web = b.raw(report.host_ids[&1].id).unwrap();
        assert!(web.name == "web" && is_unique(web.id));
        assert_eq!(b.raw(report.host_ids[&2].id).unwrap().jump, Some(web.id));
        // Le secret 1 du fichier ne va pas sur le « sudo » du NAS.
        let secret = report.secret_ids[&1];
        assert!(is_unique(secret.id) && secret.overwrite);
        assert_eq!(web.passwords[0].id, secret.id);
        assert_eq!(b.raw(1).unwrap().passwords[0].id, 1);
        // Bouton : le snippet du fichier, et rien pour l'identifiant inconnu.
        assert_eq!(web.buttons.len(), 1);
        assert_eq!(b.snippet(web.buttons[0]).unwrap().command, "reboot");
    }

    #[test]
    fn a_host_changed_on_both_sides_follows_the_choice() {
        let mut mine = host(BIG, "web", "10.0.0.2");
        mine.last_connected = Some(7);
        mine.passwords = vec![password(BIG + 1, "sudo")];
        let mut theirs = mine.clone();
        theirs.address = "web.example".into();
        theirs.passwords.push(password(BIG + 2, "enable"));
        let data = HostData {
            hosts: vec![theirs],
            ..HostData::default()
        };

        let mut keep = store();
        keep.upsert(mine.clone());
        let report = keep.merge(data.clone(), Conflict::KeepMine);
        assert_eq!(report.hosts.different, 1);
        assert_eq!(keep.raw(BIG), Some(&mine));
        let gap = |id| Merged {
            id,
            overwrite: false,
        };
        assert_eq!(report.host_ids[&BIG], gap(BIG));
        assert_eq!(report.secret_ids[&(BIG + 1)], gap(BIG + 1));
        assert_eq!(
            report.secret_ids.get(&(BIG + 2)),
            None,
            "action pas reprise"
        );

        let mut take = store();
        take.upsert(mine);
        let report = take.merge(data, Conflict::TakeTheirs);
        let web = take.raw(BIG).unwrap();
        assert_eq!(web.address, "web.example");
        assert_eq!(web.last_connected, Some(7), "trace d'ici gardée");
        assert_eq!(web.passwords.len(), 2);
        assert!(report.host_ids[&BIG].overwrite);
        assert_eq!(take.hosts().len(), 1);
    }

    #[test]
    fn the_same_server_entered_by_hand_on_both_machines_is_one_host() {
        let mut b = store();
        let mut mine = host(3, "web", "Web.Example");
        mine.passwords = vec![password(4, "sudo")];
        b.upsert(mine);
        let mut theirs = host(8, "web", "web.example");
        theirs.passwords = vec![password(9, "sudo")];
        // Même serveur sous un autre nom : un autre hôte (autre compte, autre usage).
        let other = host(10, "web root", "web.example");
        let report = b.merge(
            HostData {
                hosts: vec![theirs, other],
                ..HostData::default()
            },
            Conflict::KeepMine,
        );
        assert_eq!((report.hosts.different, report.hosts.added), (1, 1));
        assert_eq!(report.host_ids[&8].id, 3);
        assert_eq!(b.hosts().len(), 2);
    }

    #[test]
    fn an_identical_host_can_still_receive_its_missing_secrets() {
        let mut b = store();
        let mut mine = host(1, "web", "10.0.0.2");
        mine.passwords = vec![password(5, "sudo")];
        b.upsert(mine);
        let mut theirs = host(BIG, "web", "10.0.0.2");
        theirs.passwords = vec![password(BIG + 1, "sudo")];
        let report = b.merge(
            HostData {
                hosts: vec![theirs],
                ..HostData::default()
            },
            Conflict::KeepMine,
        );
        assert_eq!(report.hosts.same, 1);
        let gap = |id| Merged {
            id,
            overwrite: false,
        };
        assert_eq!(report.host_ids[&BIG], gap(1));
        assert_eq!(report.secret_ids[&(BIG + 1)], gap(5));
    }

    #[test]
    fn broken_jumps_are_dropped_and_reported() {
        let mut a = host(BIG, "a", "10.0.0.1");
        a.jump = Some(BIG + 1);
        let mut b = host(BIG + 1, "b", "10.0.0.2");
        b.jump = Some(BIG);
        let mut lost = host(BIG + 2, "perdu", "10.0.0.3");
        lost.jump = Some(BIG + 77);
        let mut telnet = host(BIG + 3, "sw", "10.0.0.4");
        telnet.protocol = Protocol::Telnet;
        let mut here = store();
        let report = here.merge(
            HostData {
                hosts: vec![a, b, lost, telnet],
                ..HostData::default()
            },
            Conflict::KeepMine,
        );
        assert_eq!(here.first_jump_error(), None);
        assert_eq!(report.dropped_jumps, ["perdu", "a"]);
        assert_eq!(here.raw(BIG + 1).unwrap().jump, Some(BIG));
    }

    #[test]
    fn a_file_with_repeated_identifiers_loses_nothing() {
        let mut here = store();
        let mut one = host(BIG, "un", "10.0.0.1");
        one.passwords = vec![password(BIG + 9, "sudo")];
        let mut two = host(BIG, "deux", "10.0.0.2");
        two.passwords = vec![password(BIG + 9, "sudo")];
        here.merge(
            HostData {
                hosts: vec![one, two],
                ..HostData::default()
            },
            Conflict::KeepMine,
        );
        let ids: HashSet<u64> = here.hosts().iter().map(|h| h.id).collect();
        assert_eq!(ids.len(), 2);
        assert_eq!(here.secret_ids().len(), 2);
    }
}
