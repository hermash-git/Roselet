//! Identifiants d'avant l'étape 37 (étape 40a) : 1, 2, 3… donnés par chaque machine, donc les
//! mêmes pour des éléments différents. Avant de synchroniser, chacun reçoit un identifiant tiré
//! au hasard, et tout ce qui le cite suit. Aucun secret ici : l'appelant déplace ceux du
//! trousseau et les accès Docker avec [`NewIds`].

use std::collections::{HashMap, HashSet};

use super::transfer::{comparable_secrets, is_unique, same_place, secret_ids};
use super::{Folder, Host, HostData, HostStore, LogonAction, SessionPassword, new_id};

/// Ancien identifiant → nouveau, seulement pour ce qui a changé.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewIds {
    pub hosts: HashMap<u64, u64>,
    pub snippets: HashMap<u64, u64>,
    /// Actions à la connexion et mots de passe à la demande (une seule suite).
    pub secrets: HashMap<u64, u64>,
}

impl NewIds {
    pub fn is_empty(&self) -> bool {
        self.hosts.is_empty() && self.snippets.is_empty() && self.secrets.is_empty()
    }
}

/// Identifiants d'une sorte d'éléments : ceux qu'on ne peut plus donner, et les changements.
struct Pool {
    /// D'ici ou d'en face : jamais tirés au hasard.
    known: HashSet<u64>,
    /// Déjà donnés à un élément d'ici.
    used: HashSet<u64>,
    /// D'ici, uniques : réservés à leur élément.
    mine: HashSet<u64>,
    /// Anciens identifiants déjà vus : ce qui les cite désigne le premier qui les portait.
    seen: HashSet<u64>,
    map: HashMap<u64, u64>,
}

impl Pool {
    fn new(mine: impl Iterator<Item = u64>, theirs: impl Iterator<Item = u64>) -> Self {
        let mine: HashSet<u64> = mine.collect();
        Self {
            known: mine.iter().copied().chain(theirs).collect(),
            used: HashSet::new(),
            mine: mine.into_iter().filter(|&id| is_unique(id)).collect(),
            seen: HashSet::new(),
            map: HashMap::new(),
        }
    }

    /// Identifiant `theirs` utilisable par un élément qui porte `old`.
    fn free(&self, old: u64, theirs: u64) -> bool {
        is_unique(theirs)
            && !self.used.contains(&theirs)
            && (theirs == old || !self.mine.contains(&theirs))
    }

    /// Nouvel identifiant de l'élément `old`, dont `theirs` est l'équivalent en face. Un
    /// identifiant en double (fichier modifié à la main) ne reste qu'au premier.
    fn give(&mut self, old: u64, theirs: Option<u64>) -> u64 {
        let id = match theirs.filter(|&id| self.free(old, id)) {
            Some(id) => id,
            None if self.free(old, old) => old,
            None => new_id(|id| self.known.contains(&id) || self.used.contains(&id)),
        };
        self.used.insert(id);
        if self.seen.insert(old) && id != old {
            self.map.insert(old, id);
        }
        id
    }
}

/// Renumérote les secrets d'un hôte ou d'un dossier. Mêmes actions en face, dans le même
/// ordre : ce sont les mêmes, elles prennent leurs identifiants.
fn give_secrets(
    pool: &mut Pool,
    actions: &mut [LogonAction],
    passwords: &mut [SessionPassword],
    theirs: Option<(&[LogonAction], &[SessionPassword])>,
) {
    let theirs: Vec<u64> = theirs
        .filter(|(a, p)| comparable_secrets(a, p) == comparable_secrets(actions, passwords))
        .map(|(a, p)| a.iter().map(|a| a.id).chain(p.iter().map(|p| p.id)))
        .into_iter()
        .flatten()
        .collect();
    for (index, id) in secret_ids(actions, passwords).enumerate() {
        *id = pool.give(*id, theirs.get(index).copied());
    }
}

fn all_secret_ids(hosts: &[Host], folders: &[Folder]) -> Vec<u64> {
    let of = |a: &[LogonAction], p: &[SessionPassword]| {
        let ids = a.iter().map(|a| a.id).chain(p.iter().map(|p| p.id));
        ids.collect::<Vec<_>>()
    };
    hosts
        .iter()
        .flat_map(|h| of(&h.actions, &h.passwords))
        .chain(folders.iter().flat_map(|f| of(&f.actions, &f.passwords)))
        .collect()
}

impl HostStore {
    /// Donne un identifiant unique à chaque élément qui n'en a pas (en mémoire : appeler
    /// [`save`](Self::save) ensuite). Rebonds et boutons suivent.
    ///
    /// `known` : liste déjà synchronisée par une autre machine. Le même serveur (même nom,
    /// même adresse) ou le même snippet, saisi des deux côtés, prend l'identifiant de là-bas :
    /// la fusion y verra un seul élément.
    pub fn renumber(&mut self, known: Option<&HostData>) -> NewIds {
        let none = HostData::default();
        let known = known.unwrap_or(&none);
        let mut hosts = Pool::new(
            self.raw.iter().map(|h| h.id),
            known.hosts.iter().map(|h| h.id),
        );
        let mut snippets = Pool::new(
            self.snippets.iter().map(|s| s.id),
            known.snippets.iter().map(|s| s.id),
        );
        let mut secrets = Pool::new(
            all_secret_ids(&self.raw, &self.folders).into_iter(),
            all_secret_ids(&known.hosts, &known.folders).into_iter(),
        );

        for snippet in &mut self.snippets {
            let old = snippet.id;
            let same = known.snippets.iter().find(|s| {
                s.name == snippet.name && s.command == snippet.command && snippets.free(old, s.id)
            });
            let by_id = is_unique(old) && known.snippets.iter().any(|s| s.id == old);
            snippet.id = snippets.give(old, same.filter(|_| !by_id).map(|s| s.id));
        }
        for host in &mut self.raw {
            let old = host.id;
            let theirs = known
                .hosts
                .iter()
                .find(|h| is_unique(old) && h.id == old)
                .or_else(|| {
                    known.hosts.iter().find(|h| {
                        h.name == host.name && same_place(h, host) && hosts.free(old, h.id)
                    })
                });
            host.id = hosts.give(old, theirs.map(|h| h.id));
            let theirs = theirs
                .filter(|h| h.id == host.id)
                .map(|h| (h.actions.as_slice(), h.passwords.as_slice()));
            give_secrets(&mut secrets, &mut host.actions, &mut host.passwords, theirs);
        }
        for folder in &mut self.folders {
            let theirs = known
                .folders
                .iter()
                .find(|f| f.path == folder.path)
                .map(|f| (f.actions.as_slice(), f.passwords.as_slice()));
            give_secrets(
                &mut secrets,
                &mut folder.actions,
                &mut folder.passwords,
                theirs,
            );
        }

        let follow = |jump: &mut Option<u64>, buttons: &mut Vec<u64>| {
            if let Some(id) = jump.as_mut().and_then(|j| hosts.map.get(j).map(|n| (j, n))) {
                *id.0 = *id.1;
            }
            for button in buttons {
                if let Some(id) = snippets.map.get(button) {
                    *button = *id;
                }
            }
        };
        for host in &mut self.raw {
            follow(&mut host.jump, &mut host.buttons);
        }
        for folder in &mut self.folders {
            follow(&mut folder.jump, &mut folder.buttons);
        }
        self.resolve();
        NewIds {
            hosts: hosts.map,
            snippets: snippets.map,
            secrets: secrets.map,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::tests::{host as named, temp_dir};
    use crate::{HostAuth, Snippet};

    fn host(id: u64, name: &str) -> Host {
        Host {
            id,
            address: format!("{name}.lan"),
            ..named(name)
        }
    }

    fn password(id: u64, name: &str) -> SessionPassword {
        SessionPassword {
            id,
            name: name.into(),
            prompt: String::new(),
            enter: true,
        }
    }

    fn snippet(id: u64, name: &str) -> Snippet {
        Snippet {
            id,
            name: name.into(),
            command: format!("run {name}"),
            run: true,
        }
    }

    fn old_machine() -> HostStore {
        let mut store = HostStore::load(temp_dir().join("hosts.toml")).unwrap();
        store.upsert_snippet(snippet(1, "df"));
        store.upsert(host(1, "bastion"));
        store.upsert(Host {
            jump: Some(1),
            buttons: vec![1],
            passwords: vec![password(1, "sudo")],
            ..host(2, "web")
        });
        store.set_folder(Folder {
            path: "Client".into(),
            jump: Some(1),
            buttons: vec![1],
            passwords: vec![password(2, "su")],
            ..Folder::default()
        });
        store
    }

    #[test]
    fn everything_that_names_an_element_follows_its_new_id() {
        let mut store = old_machine();
        let new = store.renumber(None);
        assert_eq!((new.hosts.len(), new.snippets.len()), (2, 1));
        assert_eq!(new.secrets.len(), 2);
        let (bastion, web) = (new.hosts[&1], new.hosts[&2]);
        assert!(is_unique(bastion) && is_unique(web) && bastion != web);
        let raw = store.raw(web).unwrap();
        assert_eq!((raw.name.as_str(), raw.jump), ("web", Some(bastion)));
        assert_eq!(raw.buttons, [new.snippets[&1]]);
        assert_eq!(raw.passwords[0].id, new.secrets[&1]);
        let folder = store.folder("Client").unwrap();
        assert_eq!(folder.jump, Some(bastion));
        assert_eq!(folder.buttons, [new.snippets[&1]]);
        assert_eq!(folder.passwords[0].id, new.secrets[&2]);
        assert_eq!(store.jump_chain(web).unwrap()[0].name, "bastion");
        // Une seconde fois : plus rien à faire.
        let before = store.export();
        assert!(store.renumber(None).is_empty());
        assert_eq!(store.export(), before);
    }

    #[test]
    fn the_same_server_on_two_machines_takes_the_synchronised_ids() {
        let mut first = old_machine();
        first.renumber(None);
        let shared = first.export();
        // Même contenu, mais les numéros 1 et 2 désignent l'inverse.
        let mut second = HostStore::load(temp_dir().join("hosts.toml")).unwrap();
        second.upsert_snippet(snippet(4, "df"));
        second.upsert(Host {
            jump: Some(2),
            buttons: vec![4],
            passwords: vec![password(9, "sudo")],
            ..host(1, "web")
        });
        second.upsert(host(2, "bastion"));
        second.upsert(host(3, "db"));
        let new = second.renumber(Some(&shared));
        let id = |data: &HostData, name: &str| {
            let found = data.hosts.iter().find(|h| h.name == name);
            found.unwrap().clone()
        };
        let mine = second.export();
        assert_eq!(id(&mine, "web"), id(&shared, "web"));
        assert_eq!(id(&mine, "bastion"), id(&shared, "bastion"));
        assert!(shared.hosts.iter().all(|h| h.id != new.hosts[&3]));
        assert_eq!(mine.snippets, shared.snippets);
        assert_eq!(new.secrets[&9], id(&shared, "web").passwords[0].id);
    }

    #[test]
    fn a_changed_list_of_passwords_keeps_its_own_ids() {
        // Même hôte, autre liste : « su » d'ici ne doit pas répondre pour « sudo » d'en face.
        let mut first = old_machine();
        first.renumber(None);
        let shared = first.export();
        let mut second = HostStore::load(temp_dir().join("hosts.toml")).unwrap();
        second.upsert(Host {
            auth: HostAuth::Agent,
            passwords: vec![password(1, "su")],
            ..host(1, "web")
        });
        let new = second.renumber(Some(&shared));
        let theirs = shared.hosts.iter().find(|h| h.name == "web").unwrap();
        assert_eq!(new.hosts[&1], theirs.id);
        assert_ne!(new.secrets[&1], theirs.passwords[0].id);
    }

    #[test]
    fn repeated_ids_of_an_edited_file_are_told_apart() {
        let mut store = HostStore::load(temp_dir().join("hosts.toml")).unwrap();
        store.raw = vec![host(1, "a"), host(1, "b"), host(1 << 40, "c")];
        store.raw.push(host(1 << 40, "d"));
        let new = store.renumber(None);
        let ids: HashSet<u64> = store.raw.iter().map(|h| h.id).collect();
        assert_eq!(ids.len(), 4);
        // Le secret du numéro 1 va au premier ; « c » garde le sien.
        assert_eq!(new.hosts[&1], store.raw[0].id);
        assert_eq!(store.raw[2].id, 1 << 40);
        assert_eq!(new.hosts.get(&(1 << 40)), None);
    }
}
