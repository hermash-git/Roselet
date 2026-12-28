//! Fusion à trois côtés (étape 40b) : ma liste, celle du serveur, et la dernière version
//! commune (`base`). Contrairement à l'import (voir [`HostStore::merge`]), une suppression
//! compte : c'est la version commune qui la distingue d'un ajout de l'autre côté.
//!
//! Champ par champ : changé d'un seul côté = pris ; changé des deux côtés = le serveur gagne,
//! et ma valeur est rendue dans [`Lost`] au lieu de disparaître. Un élément supprimé d'un côté
//! et modifié de l'autre est gardé. Toutes les machines arrivent donc au même résultat, celui
//! qui est envoyé au serveur.
//!
//! Aucun secret ici ; [`merge_values`] sert aussi à ceux du trousseau.

use std::collections::{BTreeMap, HashSet};
use std::hash::Hash;
use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;
use toml::{Table, Value};

use super::transfer::{is_unique, same_place};
use super::{Folder, Host, HostData, HostStore, Snippet};

/// Champs qui n'ont de sens qu'ensemble : mélanger l'adresse d'un côté et le port de l'autre
/// donnerait un serveur que personne n'a saisi.
const SAME_SERVER: &[&[&str]] = &[&["protocol", "address", "port", "serial"]];

/// Mes valeurs écartées d'un élément.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LostFields {
    pub values: Table,
    /// Champs que j'avais vidés (la valeur du serveur est revenue).
    pub cleared: Vec<String>,
}

impl LostFields {
    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.cleared.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Item {
    Host(u64),
    Snippet(u64),
    Folder(String),
}

/// Élément dont une partie de mes changements a été écartée.
#[derive(Debug, Clone, PartialEq)]
pub struct Lost {
    pub item: Item,
    /// Nom au moment de la fusion, pour l'affichage.
    pub name: String,
    pub fields: LostFields,
}

/// Résultat de [`merge_lists`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Synced {
    pub data: HostData,
    pub lost: Vec<Lost>,
    /// Chaîne de rebonds cassée par la rencontre des deux listes, que reprendre les rebonds du
    /// serveur n'a pas réparée : la connexion est refusée avec un message, jamais directe.
    pub jump_error: bool,
}

/// Une liste contient encore un identifiant d'avant l'étape 37 : la fusion mélangerait deux
/// éléments. Appeler d'abord [`HostStore::renumber`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a list still has identifiers that are not unique")]
pub struct NotUnique;

/// Fusionne deux tables champ par champ. `together` : groupes de champs pris d'un seul bloc.
/// Sans version commune, passer une table vide : un champ présent d'un seul côté est pris.
pub fn merge_fields(
    base: &Table,
    mine: &Table,
    theirs: &Table,
    together: &[&[&str]],
) -> (Table, LostFields) {
    let grouped = |key: &str| together.iter().any(|group| group.contains(&key));
    let mut single: Vec<&str> = [base, mine, theirs]
        .iter()
        .flat_map(|table| table.keys().map(String::as_str))
        .filter(|key| !grouped(key))
        .collect();
    single.sort_unstable();
    single.dedup();
    let groups = single
        .iter()
        .map(std::slice::from_ref)
        .chain(together.iter().copied());

    let mut merged = Table::new();
    let mut lost = LostFields::default();
    for keys in groups {
        let same = |a: &Table, b: &Table| keys.iter().all(|&k| a.get(k) == b.get(k));
        let from = if same(theirs, base) { mine } else { theirs };
        if !same(from, mine) && !same(mine, base) {
            for &key in keys {
                match mine.get(key) {
                    mine if mine == theirs.get(key) => {}
                    Some(value) => {
                        lost.values.insert(key.into(), value.clone());
                    }
                    None => lost.cleared.push(key.into()),
                }
            }
        }
        for &key in keys {
            if let Some(value) = from.get(key) {
                merged.insert(key.into(), value.clone());
            }
        }
    }
    (merged, lost)
}

/// Fusionne des valeurs d'un seul bloc (secrets). `keep` : valeur à garder même si un côté l'a
/// supprimée. Mes changements écartés : voir [`lost_values`].
pub fn merge_values<K: Ord + Clone, V: PartialEq + Clone>(
    base: &BTreeMap<K, V>,
    mine: &BTreeMap<K, V>,
    theirs: &BTreeMap<K, V>,
    keep: impl Fn(&K) -> bool,
) -> BTreeMap<K, V> {
    let mut merged = BTreeMap::new();
    for key in mine.keys().chain(theirs.keys()) {
        let (b, m, t) = (base.get(key), mine.get(key), theirs.get(key));
        let value = match (m, t) {
            // Supprimé d'un côté : gardé seulement s'il a changé de l'autre.
            (Some(only), None) | (None, Some(only)) => {
                (b != Some(only) || keep(key)).then_some(only)
            }
            _ if t == b => m,
            _ => t,
        };
        if let Some(value) = value {
            merged.insert(key.clone(), value.clone());
        }
    }
    merged
}

/// Valeurs que j'avais changées depuis `base` et qui ne sont pas dans `merged` : à mettre de
/// côté. À appeler sur le résultat définitif, une fois retirées les valeurs sans propriétaire.
pub fn lost_values<K: Ord + Clone, V: PartialEq + Clone>(
    base: &BTreeMap<K, V>,
    mine: &BTreeMap<K, V>,
    merged: &BTreeMap<K, V>,
) -> BTreeMap<K, V> {
    mine.iter()
        .filter(|(key, value)| base.get(key) != Some(value) && merged.get(key) != Some(value))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

trait Element: Clone + PartialEq + Serialize + DeserializeOwned {
    type Key: PartialEq + Eq + Hash + Clone;
    const TOGETHER: &'static [&'static [&'static str]] = &[];
    fn key(&self) -> Self::Key;
    fn item(&self) -> Item;
    fn name(&self) -> &str;
    /// Un secret de l'élément a changé : c'est aussi une modification.
    fn has_secret(&self, _changed: &Touched) -> bool {
        false
    }
}

impl Element for Host {
    type Key = u64;
    const TOGETHER: &'static [&'static [&'static str]] = SAME_SERVER;
    fn key(&self) -> u64 {
        self.id
    }
    fn item(&self) -> Item {
        Item::Host(self.id)
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn has_secret(&self, changed: &Touched) -> bool {
        changed.hosts.contains(&self.id)
            || self.actions.iter().any(|a| changed.secrets.contains(&a.id))
            || self
                .passwords
                .iter()
                .any(|p| changed.secrets.contains(&p.id))
    }
}

impl Element for Folder {
    type Key = String;
    fn key(&self) -> String {
        self.path.clone()
    }
    fn item(&self) -> Item {
        Item::Folder(self.path.clone())
    }
    fn name(&self) -> &str {
        &self.path
    }
    fn has_secret(&self, changed: &Touched) -> bool {
        self.actions.iter().any(|a| changed.secrets.contains(&a.id))
            || self
                .passwords
                .iter()
                .any(|p| changed.secrets.contains(&p.id))
    }
}

impl Element for Snippet {
    type Key = u64;
    fn key(&self) -> u64 {
        self.id
    }
    fn item(&self) -> Item {
        Item::Snippet(self.id)
    }
    fn name(&self) -> &str {
        &self.name
    }
}

/// Éléments dont un secret a changé d'un côté depuis la version commune : les supprimer de
/// l'autre côté perdrait ce changement.
#[derive(Debug, Clone, Default)]
pub struct Touched {
    pub hosts: HashSet<u64>,
    /// Actions et mots de passe à la demande.
    pub secrets: HashSet<u64>,
}

fn table<T: Serialize>(element: Option<&T>) -> Table {
    element
        .and_then(|e| Table::try_from(e).ok())
        .unwrap_or_default()
}

fn merge_elements<T: Element>(
    base: &[T],
    mine: (&[T], &Touched),
    theirs: (&[T], &Touched),
    out: &mut Synced,
) -> Vec<T> {
    fn find<T: Element>(list: &[T], key: &T::Key) -> Option<usize> {
        list.iter().position(|e| e.key() == *key)
    }
    let base_of = |key: &T::Key| find(base, key).map(|i| &base[i]);
    let ((mine, mine_changed), (theirs, theirs_changed)) = (mine, theirs);
    // Présent d'un seul côté : un ajout, ou une suppression de l'autre.
    let alone = |element: &T, changed: &Touched| {
        base_of(&element.key()).is_none_or(|old| old != element || element.has_secret(changed))
    };
    let mut merged = Vec::new();
    for t in theirs {
        let Some(index) = find(mine, &t.key()) else {
            if alone(t, theirs_changed) {
                merged.push(t.clone());
            }
            continue;
        };
        let m = &mine[index];
        let (fields, mut lost) = merge_fields(
            &table(base_of(&t.key())),
            &table(Some(m)),
            &table(Some(t)),
            T::TOGETHER,
        );
        // Chaque champ vient tel quel d'un des deux côtés : la relecture ne peut échouer que
        // sur un défaut du programme. Même alors, rien n'est perdu.
        let element = Value::Table(fields).try_into().unwrap_or_else(|_| {
            lost.values = table(Some(m));
            t.clone()
        });
        if !lost.is_empty() {
            out.lost.push(Lost {
                item: m.item(),
                name: m.name().to_owned(),
                fields: lost,
            });
        }
        merged.push(element);
    }
    for m in mine {
        if find(theirs, &m.key()).is_none() && alone(m, mine_changed) {
            merged.push(m.clone());
        }
    }
    merged
}

impl HostStore {
    /// Prend le résultat d'une synchronisation à la place de cette liste (en mémoire : appeler
    /// [`save`](Self::save) ensuite). La dernière connexion et l'ancienne empreinte, propres à
    /// cette machine, restent ; l'empreinte seulement si c'est encore le même serveur.
    pub fn adopt(&mut self, data: HostData) {
        let old = std::mem::replace(&mut self.raw, data.hosts);
        for host in &mut self.raw {
            let mine = old.iter().find(|h| h.id == host.id);
            host.last_connected = mine.and_then(|h| h.last_connected);
            host.fingerprint = mine
                .filter(|h| same_place(h, host))
                .and_then(|h| h.fingerprint.clone());
        }
        self.snippets = data.snippets;
        self.folders = data.folders;
        self.resolve();
    }
}

impl HostData {
    /// Identifiants des actions et des mots de passe à la demande (hôtes et dossiers) : ceux
    /// qui peuvent avoir un secret dans le trousseau.
    pub fn secret_ids(&self) -> HashSet<u64> {
        let hosts = self.hosts.iter().map(|h| (&h.actions, &h.passwords));
        let folders = self.folders.iter().map(|f| (&f.actions, &f.passwords));
        hosts
            .chain(folders)
            .flat_map(|(actions, passwords)| {
                let actions = actions.iter().map(|a| a.id);
                actions.chain(passwords.iter().map(|p| p.id))
            })
            .collect()
    }
}

fn is_ready(data: &HostData) -> bool {
    let hosts = data.hosts.iter().map(|h| h.id);
    let snippets = data.snippets.iter().map(|s| s.id);
    hosts
        .chain(snippets)
        .chain(data.secret_ids())
        .all(is_unique)
}

fn has_jump_error(data: &HostData) -> bool {
    let mut store = HostStore::empty(PathBuf::new());
    store.raw.clone_from(&data.hosts);
    store.folders.clone_from(&data.folders);
    store.resolve();
    store.first_jump_error().is_some()
}

/// Remet le rebond du serveur, et note le mien s'il est écarté.
fn take_their_jump<T: Element>(
    element: &T,
    mine: &mut Option<u64>,
    theirs: Option<u64>,
    lost: &mut Vec<Lost>,
) {
    if *mine == theirs {
        return;
    }
    let old = std::mem::replace(mine, theirs);
    let index = lost.iter().position(|l| l.item == element.item());
    let index = index.unwrap_or_else(|| {
        lost.push(Lost {
            item: element.item(),
            name: element.name().to_owned(),
            fields: LostFields::default(),
        });
        lost.len() - 1
    });
    let fields = &mut lost[index].fields;
    match old.and_then(|id| i64::try_from(id).ok()) {
        Some(id) => {
            fields.values.insert("jump".into(), Value::Integer(id));
        }
        None => fields.cleared.push("jump".into()),
    }
}

/// Fusionne la liste d'hôtes. Les trois viennent de [`HostStore::export`] ; `base` = `None` à la
/// première synchronisation. `*_changed` : éléments dont un secret a changé de ce côté.
pub fn merge_lists(
    base: Option<&HostData>,
    mine: &HostData,
    mine_changed: &Touched,
    theirs: &HostData,
    theirs_changed: &Touched,
) -> Result<Synced, NotUnique> {
    let none = HostData::default();
    let base = base.unwrap_or(&none);
    if ![base, mine, theirs].into_iter().all(is_ready) {
        return Err(NotUnique);
    }
    let mut out = Synced::default();
    let snippets = merge_elements(
        &base.snippets,
        (&mine.snippets, mine_changed),
        (&theirs.snippets, theirs_changed),
        &mut out,
    );
    let mut hosts = merge_elements(
        &base.hosts,
        (&mine.hosts, mine_changed),
        (&theirs.hosts, theirs_changed),
        &mut out,
    );
    let mut folders = merge_elements(
        &base.folders,
        (&mine.folders, mine_changed),
        (&theirs.folders, theirs_changed),
        &mut out,
    );
    // Un snippet supprimé d'un côté peut rester dans une barre modifiée de l'autre.
    let exists: HashSet<u64> = snippets.iter().map(|s| s.id).collect();
    let bars = hosts.iter_mut().map(|h| &mut h.buttons);
    for buttons in bars.chain(folders.iter_mut().map(|f| &mut f.buttons)) {
        buttons.retain(|id| exists.contains(id));
    }
    folders.retain(|f| !f.is_empty());
    out.data = HostData {
        hosts,
        snippets,
        folders,
    };
    // A → B d'un côté, B → A de l'autre : les rebonds du serveur, pris ensemble, sont sains.
    if has_jump_error(&out.data) {
        for host in &mut out.data.hosts {
            if let Some(t) = theirs.hosts.iter().find(|t| t.id == host.id) {
                let mut jump = host.jump;
                take_their_jump(host, &mut jump, t.jump, &mut out.lost);
                host.jump = jump;
            }
        }
        for folder in &mut out.data.folders {
            if let Some(t) = theirs.folders.iter().find(|t| t.path == folder.path) {
                let mut jump = folder.jump;
                take_their_jump(folder, &mut jump, t.jump, &mut out.lost);
                folder.jump = jump;
            }
        }
        out.data.folders.retain(|f| !f.is_empty());
        out.jump_error = has_jump_error(&out.data);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::tests::host as named;
    use crate::{HostAuth, SessionPassword};

    const ID: u64 = 1 << 40;

    fn host(n: u64, name: &str) -> Host {
        // Comme dans un export : pas d'empreinte.
        Host {
            id: ID + n,
            port: 22,
            tags: Vec::new(),
            fingerprint: None,
            ..named(name)
        }
    }

    fn list(hosts: &[Host]) -> HostData {
        HostData {
            hosts: hosts.to_vec(),
            ..HostData::default()
        }
    }

    fn merge(base: Option<&HostData>, mine: &HostData, theirs: &HostData) -> Synced {
        let no = Touched::default();
        merge_lists(base, mine, &no, theirs, &no).unwrap()
    }

    /// Le résultat envoyé au serveur ne bouge plus : l'autre machine le prend tel quel, et une
    /// synchronisation de plus ne change rien.
    fn settles(result: &HostData, other: &HostData) {
        let again = merge(Some(other), other, result);
        assert_eq!((&again.data, again.lost.len()), (result, 0));
        let idle = merge(Some(result), result, result);
        assert_eq!((&idle.data, idle.lost.len()), (result, 0));
    }

    #[test]
    fn changes_to_different_fields_are_both_kept() {
        let base = list(&[host(1, "web")]);
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        mine.hosts[0].port = 2222;
        theirs.hosts[0].tags = vec!["prod".into()];
        theirs.hosts[0].auth = HostAuth::Agent;
        let merged = merge(Some(&base), &mine, &theirs);
        let web = &merged.data.hosts[0];
        assert_eq!(web.port, 2222);
        assert_eq!(web.tags, ["prod"]);
        assert_eq!(web.auth, HostAuth::Agent);
        assert!(merged.lost.is_empty());
        settles(&merged.data, &theirs);
    }

    #[test]
    fn the_server_wins_the_same_field_and_mine_is_set_aside() {
        let mut base = list(&[host(1, "web")]);
        base.hosts[0].tags = vec!["a".into()];
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        mine.hosts[0].name = "web-moi".into();
        mine.hosts[0].tags.clear();
        mine.hosts[0].log = true;
        theirs.hosts[0].name = "web-eux".into();
        theirs.hosts[0].tags = vec!["b".into()];
        let merged = merge(Some(&base), &mine, &theirs);
        let web = &merged.data.hosts[0];
        assert_eq!((web.name.as_str(), web.log), ("web-eux", true));
        assert_eq!(web.tags, ["b"]);
        assert_eq!(merged.lost.len(), 1);
        let lost = &merged.lost[0];
        assert_eq!(lost.item, Item::Host(ID + 1));
        assert_eq!(lost.fields.values["name"].as_str(), Some("web-moi"));
        assert_eq!(lost.fields.values.len(), 1);
        assert_eq!(lost.fields.cleared, ["tags"]);
        settles(&merged.data, &theirs);
        // Le même changement des deux côtés n'est pas un conflit.
        assert!(merge(Some(&base), &theirs, &theirs).lost.is_empty());
    }

    #[test]
    fn address_and_port_are_never_mixed() {
        let base = list(&[host(1, "web")]);
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        mine.hosts[0].address = "10.0.0.1".into();
        theirs.hosts[0].port = 2222;
        let merged = merge(Some(&base), &mine, &theirs);
        let web = &merged.data.hosts[0];
        assert_eq!(web.address, base.hosts[0].address);
        assert_eq!(web.port, 2222);
        let lost = &merged.lost[0].fields.values;
        assert_eq!(lost["address"].as_str(), Some("10.0.0.1"));
        assert_eq!(lost["port"].as_integer(), Some(22));
    }

    #[test]
    fn a_deletion_wins_only_over_an_unchanged_element() {
        let base = list(&[host(1, "a"), host(2, "b"), host(3, "c"), host(4, "d")]);
        let mine = list(&[host(1, "a"), host(2, "b2"), host(5, "nouveau-moi")]);
        let theirs = list(&[host(3, "c2"), host(4, "d"), host(6, "nouveau-eux")]);
        let merged = merge(Some(&base), &mine, &theirs);
        let mut names: Vec<&str> = merged.data.hosts.iter().map(|h| h.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["b2", "c2", "nouveau-eux", "nouveau-moi"]);
        settles(&merged.data, &theirs);
    }

    #[test]
    fn a_new_password_protects_its_host_from_a_deletion() {
        let mut base = list(&[host(1, "web")]);
        base.hosts[0].passwords = vec![SessionPassword {
            id: ID + 9,
            name: "sudo".into(),
            prompt: String::new(),
            enter: true,
        }];
        let empty = HostData::default();
        let no = Touched::default();
        for touched in [
            Touched {
                hosts: [ID + 1].into(),
                ..Touched::default()
            },
            Touched {
                secrets: [ID + 9].into(),
                ..Touched::default()
            },
        ] {
            let merged = merge_lists(Some(&base), &empty, &no, &base, &touched).unwrap();
            assert_eq!(merged.data, base);
            let merged = merge_lists(Some(&base), &base, &touched, &empty, &no).unwrap();
            assert_eq!(merged.data, base);
        }
        assert_eq!(merge(Some(&base), &base, &empty).data, empty);
    }

    #[test]
    fn a_first_synchronisation_deletes_nothing() {
        let mut mine = list(&[host(1, "web"), host(2, "ici")]);
        let mut theirs = list(&[host(1, "web"), host(3, "ailleurs")]);
        mine.hosts[0].tags = vec!["moi".into()];
        theirs.hosts[0].color = Some(crate::HighlightColor::Red);
        let merged = merge(None, &mine, &theirs);
        assert_eq!(merged.data.hosts.len(), 3);
        assert_eq!(merged.data.hosts[0].tags, ["moi"]);
        assert!(merged.data.hosts[0].color.is_some());
        assert!(merged.lost.is_empty());
    }

    #[test]
    fn a_loop_made_by_two_sides_takes_the_jumps_of_the_server() {
        let base = list(&[host(1, "a"), host(2, "b"), host(3, "c")]);
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        mine.hosts[0].jump = Some(ID + 2);
        mine.hosts[2].jump = Some(ID + 1);
        theirs.hosts[1].jump = Some(ID + 1);
        let merged = merge(Some(&base), &mine, &theirs);
        assert!(!merged.jump_error);
        let jumps: Vec<_> = merged.data.hosts.iter().map(|h| h.jump).collect();
        assert_eq!(jumps, [None, Some(ID + 1), None]);
        let lost: Vec<_> = merged.lost.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(lost, ["a", "c"]);
        settles(&merged.data, &theirs);
    }

    #[test]
    fn a_deleted_snippet_leaves_every_bar() {
        let snippet = Snippet {
            id: ID + 7,
            name: "df".into(),
            command: "df -h".into(),
            run: true,
        };
        let base = HostData {
            snippets: vec![snippet],
            ..list(&[host(1, "web")])
        };
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        mine.hosts[0].buttons = vec![ID + 7];
        mine.folders.push(Folder {
            path: "Client".into(),
            buttons: vec![ID + 7],
            ..Folder::default()
        });
        theirs.snippets.clear();
        let merged = merge(Some(&base), &mine, &theirs);
        assert!(merged.data.snippets.is_empty());
        assert!(merged.data.hosts[0].buttons.is_empty());
        assert!(merged.data.folders.is_empty());
    }

    #[test]
    fn old_identifiers_are_refused() {
        let old = list(&[Host {
            id: 1,
            ..named("web")
        }]);
        let no = Touched::default();
        let new = HostData::default();
        assert_eq!(merge_lists(None, &old, &no, &new, &no), Err(NotUnique));
        assert_eq!(merge_lists(None, &new, &no, &old, &no), Err(NotUnique));
    }

    #[test]
    fn adopting_a_list_keeps_what_belongs_to_this_machine() {
        let mut store = HostStore::empty(PathBuf::new());
        let (a, b, c) = (ID + 1, ID + 2, ID + 3);
        for (n, id, name) in [(1, a, "a"), (2, b, "b"), (3, c, "c")] {
            store.upsert(host(n, name));
            store.touch(id, 7);
            store.update(id, |h| h.fingerprint = Some("SHA256:x".into()));
        }
        let mut data = store.export();
        assert!(data.hosts.iter().all(|h| h.last_connected.is_none()));
        data.hosts.remove(2);
        data.hosts[1].address = "ailleurs".into();
        data.hosts.push(host(4, "d"));
        store.adopt(data.clone());
        assert_eq!(store.export(), data);
        let mine = |id| {
            let host = store.get(id).unwrap();
            (host.last_connected, host.fingerprint.is_some())
        };
        assert_eq!(mine(a), (Some(7), true));
        assert_eq!(mine(b), (Some(7), false), "autre serveur");
        assert_eq!(mine(ID + 4), (None, false));
        assert!(store.get(c).is_none());
    }

    #[test]
    fn values_follow_the_same_rules() {
        let map = |pairs: &[(u64, &'static str)]| pairs.iter().copied().collect::<BTreeMap<_, _>>();
        let base = map(&[(1, "a"), (2, "b"), (3, "c"), (4, "d"), (5, "e")]);
        let mine = map(&[(1, "a"), (2, "moi"), (3, "moi"), (5, "e"), (6, "n")]);
        let theirs = map(&[(1, "eux"), (2, "b"), (3, "eux"), (4, "d")]);
        let merged = merge_values(&base, &mine, &theirs, |_| false);
        let lost = lost_values(&base, &mine, &merged);
        assert_eq!(merged, map(&[(1, "eux"), (2, "moi"), (3, "eux"), (6, "n")]));
        assert_eq!(lost, map(&[(3, "moi")]));
        // Le propriétaire de 4 et 5 a été gardé : leurs valeurs aussi.
        let merged = merge_values(&base, &mine, &theirs, |k| *k >= 4);
        assert_eq!((merged[&4], merged[&5]), ("d", "e"));
    }
}
