//! Préparation de la synchronisation (étape 40), sans écran : l'étape 42 appelle ces fonctions
//! hors du fil de l'interface (elles chiffrent et écrivent, donc sont lentes).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use roselet_core::{
    Folder, HostAuth, HostData, HostStore, Item, LostFields, NewIds, NotUnique, Touched, Zeroizing,
    lost_values, merge_fields, merge_lists, merge_values,
};
use roselet_plugin::Approvals;
use roselet_vault::{Aside, SaveJob, SshKey, Vault};
use serde::Serialize;
use serde::de::DeserializeOwned;
use toml::{Table, Value};

use crate::settings::Settings;
use crate::storage::now_secs;
use crate::transfer::{Bundle, KeyEntry, SecretEntry, needed_format};
use crate::{errors, t};

/// Copie `file` à côté de lui-même, datée ; `None` s'il n'existe pas.
pub(crate) fn backup(file: &Path) -> std::io::Result<Option<PathBuf>> {
    if !file.exists() {
        return Ok(None);
    }
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let stamp = jiff::ZonedDateTime::now().strftime("%Y%m%d-%H%M%S");
    let copy = file.with_file_name(format!("{name}.{stamp}.bak"));
    // `fs::copy` garde les droits (0600).
    std::fs::copy(file, &copy)?;
    Ok(Some(copy))
}

/// Ce que l'app doit reprendre après [`renumber`], à la place de ce qu'elle avait en mémoire.
pub struct Renumbered {
    pub store: HostStore,
    pub vault: Vault,
    pub approvals: Approvals,
    pub ids: NewIds,
    /// Copies des fichiers d'avant.
    pub backups: Vec<PathBuf>,
    /// La liste et les secrets sont bons, mais un ménage a échoué (accès Docker à recocher,
    /// anciens identifiants restés dans le trousseau).
    pub warnings: Vec<String>,
}

/// Donne un identifiant unique à tout ce qui date d'avant l'étape 37, dans la liste d'hôtes,
/// le trousseau et les accès Docker des plugins. `known` : liste déjà synchronisée (voir
/// [`HostStore::renumber`]).
///
/// Le trousseau doit être ouvert : c'est le seul moyen que les secrets suivent. L'ordre des
/// écritures compte : une coupure à n'importe quel moment laisse chaque hôte avec son secret, et
/// au pire des accès Docker à recocher.
pub fn renumber(
    mut store: HostStore,
    vault: &Vault,
    mut approvals: Approvals,
    known: Option<&HostData>,
) -> Result<Renumbered, String> {
    let ids = store.renumber(known);
    let after = vault.renumbered(&ids.hosts, &ids.secrets, false);
    let (mut backups, mut warnings) = (Vec::new(), Vec::new());
    if !ids.is_empty() {
        for file in [store.path(), vault.path(), approvals.path()] {
            let copy = backup(file).map_err(|e| t!("sync-backup-failed", error = e.to_string()))?;
            backups.extend(copy);
        }
        let write = |vault: &Vault| {
            let written = vault.save_job().and_then(|job| job.write());
            written.map_err(|e| errors::vault(&e))
        };
        write(&vault.renumbered(&ids.hosts, &ids.secrets, true))?;
        store.save().map_err(|e| errors::store(&e))?;
        // La liste est écrite : plus de retour en arrière, seulement des avertissements.
        if let Err(e) = approvals.renumber_docker_hosts(&ids.hosts) {
            warnings.push(t!("plugins-save-failed", error = e.to_string()));
        }
        warnings.extend(write(&after).err());
    }
    Ok(Renumbered {
        store,
        vault: after,
        approvals,
        ids,
        backups,
        warnings,
    })
}

/// Résultat de [`merge`] : à envoyer au serveur ET à reprendre ici.
pub struct Merged {
    pub bundle: Bundle,
    /// Mes changements écartés, à ranger dans le trousseau ([`Vault::put_aside`]) AVANT
    /// d'appliquer `bundle`.
    pub aside: Vec<Aside>,
    /// Voir [`roselet_core::Synced::jump_error`].
    pub jump_error: bool,
}

type Secrets = BTreeMap<u64, Zeroizing<String>>;

fn secrets(entries: &[SecretEntry]) -> Secrets {
    entries.iter().map(|e| (e.id, e.secret.clone())).collect()
}

fn entries(secrets: Secrets) -> Vec<SecretEntry> {
    let entry = |(id, secret)| SecretEntry { id, secret };
    secrets.into_iter().map(entry).collect()
}

/// Identifiants dont la valeur a été ajoutée ou changée depuis `base`.
fn changed(base: &Secrets, now: &Secrets) -> HashSet<u64> {
    now.iter()
        .filter(|(id, secret)| base.get(id) != Some(secret))
        .map(|(id, _)| *id)
        .collect()
}

/// Secrets de propriétaires (hôtes ou actions) : renvoie le résultat et mes valeurs écartées.
fn merge_secrets(
    [base, mine, theirs]: [&Secrets; 3],
    [mine_owns, theirs_own, result_owns]: [&HashSet<u64>; 3],
) -> (Secrets, Secrets) {
    // Secret absent d'un côté : « oublié » si ce côté a encore le propriétaire, sinon il a
    // seulement suivi une suppression que la fusion n'a pas retenue, et doit revenir avec lui.
    let mut merged = merge_values(base, mine, theirs, |id| {
        !(mine_owns.contains(id) && theirs_own.contains(id))
    });
    merged.retain(|id, _| result_owns.contains(id));
    let lost = lost_values(base, mine, &merged);
    (merged, lost)
}

fn aside(kind: &str, item: String, name: &str, value: Zeroizing<String>) -> Aside {
    Aside {
        kind: kind.to_owned(),
        item,
        name: name.to_owned(),
        at: now_secs(),
        value,
    }
}

/// Champs écartés en TOML : `cleared = [..]` puis `[values]`.
fn fields_text(fields: LostFields) -> Zeroizing<String> {
    let cleared = fields.cleared.into_iter().map(Value::String).collect();
    let mut table = Table::new();
    table.insert("cleared".into(), Value::Array(cleared));
    table.insert("values".into(), Value::Table(fields.values));
    Zeroizing::new(table.to_string())
}

/// Nom de l'hôte ou du dossier qui a cette action ou ce mot de passe à la demande.
fn owner_name(list: &HostData, id: u64) -> &str {
    let hosts = list
        .hosts
        .iter()
        .map(|h| (&h.name, &h.actions, &h.passwords));
    let folders = list
        .folders
        .iter()
        .map(|f| (&f.path, &f.actions, &f.passwords));
    hosts
        .chain(folders)
        .find(|(_, actions, passwords)| {
            actions.iter().any(|a| a.id == id) || passwords.iter().any(|p| p.id == id)
        })
        .map_or("", |(name, ..)| name)
}

/// Fusion à trois côtés de tout ce qui se synchronise. `base` : dernière version commune,
/// `None` à la première synchronisation.
///
/// `mine` doit avoir été fait trousseau OUVERT : sans ses secrets, ils paraîtraient tous
/// supprimés ici.
pub fn merge(base: Option<&Bundle>, mine: &Bundle, theirs: &Bundle) -> Result<Merged, NotUnique> {
    let side = |bundle: &Bundle| {
        (
            secrets(&bundle.host_secrets),
            secrets(&bundle.action_secrets),
        )
    };
    let (base_hosts, base_actions) = base.map(side).unwrap_or_default();
    let (my_hosts, my_actions) = side(mine);
    let (their_hosts, their_actions) = side(theirs);
    let touched = |hosts: &Secrets, actions: &Secrets| Touched {
        hosts: changed(&base_hosts, hosts),
        secrets: changed(&base_actions, actions),
    };
    let synced = merge_lists(
        base.map(|b| &b.list),
        &mine.list,
        &touched(&my_hosts, &my_actions),
        &theirs.list,
        &touched(&their_hosts, &their_actions),
    )?;
    let list = synced.data;

    let host_ids = |list: &HostData| list.hosts.iter().map(|h| h.id).collect::<HashSet<_>>();
    let (host_secrets, lost_hosts) = merge_secrets(
        [&base_hosts, &my_hosts, &their_hosts],
        [&mine.list, &theirs.list, &list].map(host_ids).each_ref(),
    );
    let (action_secrets, lost_actions) = merge_secrets(
        [&base_actions, &my_actions, &their_actions],
        [&mine.list, &theirs.list, &list]
            .map(HostData::secret_ids)
            .each_ref(),
    );

    let keys = |bundle: &Bundle| -> BTreeMap<u64, (String, Zeroizing<String>)> {
        let key = |k: &KeyEntry| (k.id, (k.name.clone(), k.private.clone()));
        bundle.ssh_keys.iter().map(key).collect()
    };
    let (base_keys, my_keys) = (base.map(keys).unwrap_or_default(), keys(mine));
    // Une clé supprimée d'un côté reste si l'autre s'est mis à l'utiliser.
    let used: HashSet<u64> = {
        let folders = list.folders.iter().filter_map(|f| f.auth.as_ref());
        let auths = list.hosts.iter().map(|h| &h.auth).chain(folders);
        auths
            .filter_map(|auth| match auth {
                HostAuth::StoredKey { id } => Some(*id),
                _ => None,
            })
            .collect()
    };
    let ssh_keys = merge_values(&base_keys, &my_keys, &keys(theirs), |id| used.contains(id));
    let lost_keys = lost_values(&base_keys, &my_keys, &ssh_keys);

    let table = |settings: &Settings| Table::try_from(settings.portable()).unwrap_or_default();
    let (settings, lost_settings) = merge_fields(
        // Première fois : un réglage jamais touché ne doit ni gagner, ni passer pour un
        // changement écarté.
        &base.map_or_else(|| table(&Settings::default()), |b| table(&b.settings)),
        &table(&mine.settings),
        &table(&theirs.settings),
        &[],
    );
    let settings: Settings = Value::Table(settings)
        .try_into()
        .unwrap_or_else(|_| theirs.settings.clone());

    // Une clé de serveur n'est jamais remplacée ni retirée : la mienne ne s'ajoute que pour un
    // serveur sans aucune clé là-bas.
    let mut server_keys = theirs.server_keys.clone();
    let known = |k: &&crate::transfer::ServerKey| {
        let same = |t: &crate::transfer::ServerKey| t.address == k.address && t.port == k.port;
        theirs.server_keys.iter().any(same)
    };
    server_keys.extend(mine.server_keys.iter().filter(|k| !known(k)).cloned());

    let mut set_aside = Vec::new();
    for lost in synced.lost {
        let (kind, item) = match lost.item {
            Item::Host(id) => ("host", id.to_string()),
            Item::Snippet(id) => ("snippet", id.to_string()),
            Item::Folder(path) => ("folder", path),
        };
        set_aside.push(aside(kind, item, &lost.name, fields_text(lost.fields)));
    }
    for (id, secret) in lost_hosts {
        let host = mine.list.hosts.iter().find(|h| h.id == id);
        let name = host.map_or("", |h| &h.name);
        set_aside.push(aside("host-secret", id.to_string(), name, secret));
    }
    for (id, secret) in lost_actions {
        let name = owner_name(&mine.list, id);
        set_aside.push(aside("action-secret", id.to_string(), name, secret));
    }
    for (id, (name, private)) in lost_keys {
        set_aside.push(aside("ssh-key", id.to_string(), &name, private));
    }
    if !lost_settings.is_empty() {
        let value = fields_text(lost_settings);
        set_aside.push(aside("settings", String::new(), "", value));
    }

    let key = |(id, (name, private))| KeyEntry { id, name, private };
    Ok(Merged {
        bundle: Bundle {
            format: needed_format(&list),
            app: env!("CARGO_PKG_VERSION").to_owned(),
            exported_at: now_secs(),
            sync_version: 0,
            settings: settings.portable(),
            list,
            server_keys,
            host_secrets: entries(host_secrets),
            action_secrets: entries(action_secrets),
            ssh_keys: ssh_keys.into_iter().map(key).collect(),
        },
        aside: set_aside,
        jump_error: synced.jump_error,
    })
}

/// Prend `bundle` à la place de la liste et des secrets d'ici, en mémoire, et met `aside` de
/// côté. Renvoie l'écriture du trousseau, à finir AVANT `store.save()` : sinon une coupure
/// entre les deux perdrait mes valeurs écartées.
pub fn adopt(
    bundle: &Bundle,
    aside: Vec<Aside>,
    store: &mut HostStore,
    vault: &mut Vault,
) -> roselet_vault::Result<SaveJob> {
    let map = |entries: &[SecretEntry]| entries.iter().map(|e| (e.id, e.secret.clone())).collect();
    let mut keys = HashMap::new();
    for entry in &bundle.ssh_keys {
        let mine = vault.ssh_key(entry.id);
        let public = match mine.filter(|key| key.private == entry.private) {
            Some(key) => key.public.clone(),
            // Illisible ici : gardée quand même, sinon elle paraîtrait supprimée partout.
            None => roselet_core::read_stored_key(&entry.private)
                .map(|key| key.public)
                .unwrap_or_default(),
        };
        let (name, private) = (entry.name.clone(), entry.private.clone());
        let key = SshKey {
            name,
            public,
            private,
        };
        keys.insert(entry.id, key);
    }
    let job = vault.adopt(
        map(&bundle.host_secrets),
        map(&bundle.action_secrets),
        keys,
        aside,
    )?;
    store.adopt(bundle.list.clone());
    Ok(job)
}

/// Champs d'une valeur mise de côté (voir [`fields_text`]).
fn lost_fields(value: &str) -> Option<LostFields> {
    let mut table: Table = value.parse().ok()?;
    let cleared = table.remove("cleared")?.try_into().ok()?;
    let values = table.remove("values")?.try_into().ok()?;
    Some(LostFields { values, cleared })
}

/// `current` avec les champs mis de côté ; `None` si le résultat n'a pas de sens.
pub(crate) fn restore<T: Serialize + DeserializeOwned>(current: &T, value: &str) -> Option<T> {
    let lost = lost_fields(value)?;
    let mut table = Table::try_from(current).ok()?;
    for field in &lost.cleared {
        table.remove(field);
    }
    table.extend(lost.values);
    table.try_into().ok()
}

/// Remet une valeur mise de côté en place, en mémoire. Vrai si elle est dans le trousseau,
/// faux si elle est dans la liste d'hôtes.
pub(crate) fn put_back(
    aside: &Aside,
    store: &mut HostStore,
    vault: &mut Vault,
) -> Result<bool, String> {
    let gone = || t!("sync-aside-gone", name = aside.name.as_str());
    let unreadable = || t!("sync-aside-unreadable");
    let id = || aside.item.parse::<u64>().map_err(|_| unreadable());
    let vault_error = |e| errors::vault(&e);
    match aside.kind.as_str() {
        "host" => {
            let host = store.raw(id()?).ok_or_else(gone)?;
            let host = restore(host, &aside.value).ok_or_else(unreadable)?;
            store.upsert(host);
            return Ok(false);
        }
        "snippet" => {
            let id = id()?;
            let found = store.snippets().iter().find(|s| s.id == id);
            let found = restore(found.ok_or_else(gone)?, &aside.value);
            store.upsert_snippet(found.ok_or_else(unreadable)?);
            return Ok(false);
        }
        "folder" => {
            let folder = store.folder(&aside.item).cloned().unwrap_or(Folder {
                path: aside.item.clone(),
                ..Folder::default()
            });
            store.set_folder(restore(&folder, &aside.value).ok_or_else(unreadable)?);
            return Ok(false);
        }
        "host-secret" => {
            let id = id()?;
            store.raw(id).ok_or_else(gone)?;
            let _ = vault.set(id, aside.value.clone()).map_err(vault_error)?;
        }
        "action-secret" => {
            let id = id()?;
            if !store.secret_ids().contains(&id) {
                return Err(gone());
            }
            let _ = vault
                .set_action(id, aside.value.clone())
                .map_err(vault_error)?;
        }
        "ssh-key" => {
            let key = roselet_core::read_stored_key(&aside.value).map_err(|_| unreadable())?;
            let key = SshKey {
                name: aside.name.clone(),
                public: key.public,
                private: key.private,
            };
            let _ = vault.set_ssh_key(id()?, key).map_err(vault_error)?;
        }
        _ => return Err(unreadable()),
    }
    Ok(true)
}

/// Champs à montrer : nom et valeur, `None` pour un champ vidé. Rien pour un secret.
pub(crate) fn describe(aside: &Aside) -> Vec<(String, Option<String>)> {
    if !matches!(
        aside.kind.as_str(),
        "host" | "folder" | "snippet" | "settings"
    ) {
        return Vec::new();
    }
    let Some(lost) = lost_fields(&aside.value) else {
        return Vec::new();
    };
    let shown = |value: Value| {
        let text = match value {
            Value::String(text) => text,
            value => value.to_string(),
        };
        let line: String = text.chars().take(MAX_SHOWN).collect();
        line.replace(['\r', '\n'], " ")
    };
    let values = lost.values.into_iter().map(|(k, v)| (k, Some(shown(v))));
    let cleared = lost.cleared.into_iter().map(|field| (field, None));
    values.chain(cleared).collect()
}

/// Longueur d'une valeur montrée dans la liste.
const MAX_SHOWN: usize = 120;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use roselet_core::{Host, LogonAction, Snippet};
    use roselet_plugin::api::Permission;
    use roselet_vault::secrecy::SecretString;

    use crate::transfer::ServerKey;

    pub(crate) const ID: u64 = 1 << 40;

    pub(crate) fn host(id: u64, name: &str) -> Host {
        let text = format!(
            "id = {id}\nname = \"{name}\"\naddress = \"{name}\"\nport = 22\nuser = \"u\"\n\
             auth = {{ method = \"password\" }}\n"
        );
        toml::from_str(&text).unwrap()
    }

    pub(crate) fn action(id: u64) -> LogonAction {
        toml::from_str(&format!(
            "id = {id}\nexpect = \"Password:\"\nsend = \"\"\nsecret = true\n"
        ))
        .unwrap()
    }

    pub(crate) fn secret(id: u64, value: &str) -> SecretEntry {
        SecretEntry {
            id,
            secret: Zeroizing::new(value.to_owned()),
        }
    }

    pub(crate) fn bundle(hosts: Vec<Host>) -> Bundle {
        Bundle {
            format: 1,
            app: String::new(),
            exported_at: 0,
            sync_version: 0,
            settings: Settings::default().portable(),
            list: HostData {
                hosts,
                ..HostData::default()
            },
            server_keys: Vec::new(),
            host_secrets: Vec::new(),
            action_secrets: Vec::new(),
            ssh_keys: Vec::new(),
        }
    }

    /// Contenu comparable, sans la date ni la version.
    fn text(bundle: &Bundle) -> String {
        let mut bundle = bundle.clone();
        bundle.exported_at = 0;
        bundle.app.clear();
        bundle.to_text().unwrap().to_string()
    }

    fn values(entries: &[SecretEntry]) -> Vec<(u64, &str)> {
        entries.iter().map(|e| (e.id - ID, &**e.secret)).collect()
    }

    fn asides(merged: &Merged) -> Vec<(&str, &str, &str)> {
        let aside = merged.aside.iter();
        aside
            .map(|a| (a.kind.as_str(), a.name.as_str(), a.value.as_str()))
            .collect()
    }

    /// Tout suit les nouveaux identifiants, les fichiers d'avant sont copiés, et la seconde
    /// fois il n'y a plus rien à faire.
    #[test]
    fn everything_follows_the_new_identifiers() {
        let root = crate::plugins::tests::temp_dir();
        let hosts_file = root.join("hosts.toml");
        let auth = "port = 22\nuser = \"u\"\nauth = { method = \"password\" }\n";
        std::fs::write(
            &hosts_file,
            format!(
                "version = 1\n\
                 [[hosts]]\nid = 1\nname = \"rebond\"\naddress = \"a\"\n{auth}\
                 [[hosts]]\nid = 2\nname = \"web\"\naddress = \"b\"\njump = 1\nbuttons = [1]\n{auth}\
                 [[hosts.action]]\nid = 1\nexpect = \"Password:\"\nsend = \"\"\nsecret = true\n\
                 [[snippet]]\nid = 1\nname = \"df\"\ncommand = \"df -h\"\nrun = true\n"
            ),
        )
        .unwrap();
        let master = || SecretString::from("maitre-de-test");
        let vault_file = root.join("vault.age");
        let mut vault = Vault::create(vault_file.clone(), master()).unwrap();
        for id in [1, 2] {
            let _ = vault.set(id, Zeroizing::new(format!("hôte-{id}"))).unwrap();
        }
        let job = vault.set_action(1, Zeroizing::new("action-1".into()));
        job.unwrap().write().unwrap();
        let mut plugins = crate::plugins::tests::install(&root, "\"docker\"");
        let found = plugins.entries[0].found.clone();
        let approvals = plugins.approvals.as_mut().unwrap();
        approvals.approve(&found, &[Permission::Docker]).unwrap();
        approvals.set_docker_host("hello", 2, true).unwrap();

        let store = HostStore::load(&hosts_file).unwrap();
        let approvals = plugins.approvals.unwrap();
        let done = renumber(store, &vault, approvals, None).unwrap();
        assert!(done.warnings.is_empty(), "{:?}", done.warnings);
        assert_eq!(done.backups.len(), 3);
        #[cfg(unix)]
        for copy in &done.backups[1..] {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(copy).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }

        // Relu du disque, comme au prochain lancement.
        let store = HostStore::load(&hosts_file).unwrap();
        let vault = Vault::unlock(&vault_file, master()).unwrap();
        let approvals = Approvals::load(&root.join("plugins.toml")).unwrap();
        let find = |name: &str| store.hosts().iter().find(|h| h.name == name).unwrap();
        let (jump, web) = (find("rebond"), find("web"));
        assert!(jump.id > u64::from(u32::MAX) && web.id > u64::from(u32::MAX));
        assert_eq!(web.jump, Some(jump.id));
        assert_eq!(web.buttons, [store.snippets()[0].id]);
        assert_eq!(vault.get(jump.id).unwrap().as_str(), "hôte-1");
        assert_eq!(vault.get(web.id).unwrap().as_str(), "hôte-2");
        let secret = vault.action(web.actions[0].id).unwrap();
        assert_eq!(secret.as_str(), "action-1");
        assert_eq!(vault.len(), 3, "les anciens identifiants sont partis");
        assert_eq!(approvals.get("hello").unwrap().docker_hosts, [web.id]);

        let before = std::fs::read(&hosts_file).unwrap();
        let again = renumber(store, &vault, approvals, None).unwrap();
        assert!(again.ids.is_empty() && again.backups.is_empty());
        assert_eq!(std::fs::read(&hosts_file).unwrap(), before);
    }

    /// Un échec avant l'écriture de la liste ne change rien à ce que l'app relira.
    #[test]
    fn a_failed_backup_changes_nothing() {
        let root = crate::plugins::tests::temp_dir();
        let hosts_file = root.join("hosts.toml");
        let mut store = HostStore::load(&hosts_file).unwrap();
        store.upsert(host(1, "web"));
        store.save().unwrap();
        // Un dossier à la place du fichier d'accords : sa copie échoue.
        let plugins = root.join("plugins.toml");
        let approvals = Approvals::load(&plugins).unwrap();
        std::fs::create_dir_all(&plugins).unwrap();
        let vault =
            Vault::create(root.join("vault.age"), SecretString::from("maitre-de-test")).unwrap();
        let before = std::fs::read(&hosts_file).unwrap();
        assert!(renumber(store, &vault, approvals, None).is_err());
        assert_eq!(std::fs::read(&hosts_file).unwrap(), before);
    }

    #[test]
    fn secrets_follow_their_owner_and_mine_are_set_aside() {
        let mut base = bundle(vec![
            host(ID + 1, "a"),
            host(ID + 2, "b"),
            host(ID + 3, "c"),
        ]);
        base.list.hosts[2].actions = vec![action(ID + 9)];
        base.host_secrets = vec![secret(ID + 1, "a0"), secret(ID + 2, "b0")];
        base.action_secrets = vec![secret(ID + 9, "act0")];
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        // Même secret changé des deux côtés.
        mine.host_secrets[0] = secret(ID + 1, "a-moi");
        theirs.host_secrets[0] = secret(ID + 1, "a-eux");
        // Supprimé ici avec son secret, renommé là-bas : revient ENTIER.
        mine.list.hosts.remove(1);
        mine.host_secrets.remove(1);
        theirs.list.hosts[1].name = "b2".into();
        // Actions changées des deux côtés : ma nouvelle action part, son secret est gardé.
        mine.list.hosts[1].actions = vec![action(ID + 10)];
        mine.action_secrets = vec![secret(ID + 10, "act-moi")];
        theirs.list.hosts[2].actions[0].expect = "Mot de passe :".into();

        let merged = merge(Some(&base), &mine, &theirs).unwrap();
        let result = &merged.bundle;
        assert_eq!(values(&result.host_secrets), [(1, "a-eux"), (2, "b0")]);
        assert_eq!(values(&result.action_secrets), [(9, "act0")]);
        let aside = asides(&merged);
        assert_eq!(aside.len(), 3);
        assert_eq!((aside[0].0, aside[0].1), ("host", "c"));
        assert!(aside[0].2.contains("Password:"));
        assert_eq!(aside[1], ("host-secret", "a", "a-moi"));
        assert_eq!(aside[2], ("action-secret", "c", "act-moi"));

        // Un secret oublié volontairement reste oublié.
        let mut mine = base.clone();
        mine.host_secrets.remove(0);
        let merged = merge(Some(&base), &mine, &base).unwrap();
        assert_eq!(values(&merged.bundle.host_secrets), [(2, "b0")]);
        assert!(merged.aside.is_empty());
    }

    #[test]
    fn a_used_key_stays_and_a_server_key_is_never_replaced() {
        let key = |id: u64, name: &str, private: &str| KeyEntry {
            id,
            name: name.into(),
            private: Zeroizing::new(private.into()),
        };
        let server = |address: &str, key: &str| ServerKey {
            address: address.into(),
            port: 22,
            key: key.into(),
        };
        let mut base = bundle(vec![host(ID + 1, "a")]);
        base.ssh_keys = vec![key(ID + 5, "perso", "p0"), key(ID + 6, "vieille", "v0")];
        base.server_keys = vec![server("a", "K1")];
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        // Supprimées ici ; là-bas, un hôte s'est mis à utiliser la première.
        mine.ssh_keys.clear();
        theirs.list.hosts[0].auth = HostAuth::StoredKey { id: ID + 5 };
        mine.server_keys = vec![server("a", "K2"), server("b", "K3")];
        mine.settings.terminal_font_size = 15;
        theirs.settings.terminal_font_size = 16;
        theirs.settings.log_all = true;

        let merged = merge(Some(&base), &mine, &theirs).unwrap();
        let result = &merged.bundle;
        assert_eq!(result.ssh_keys.len(), 1);
        assert_eq!(result.ssh_keys[0].name, "perso");
        let keys: Vec<_> = result.server_keys.iter().map(|k| k.key.as_str()).collect();
        assert_eq!(keys, ["K1", "K3"]);
        assert!(result.settings.log_all);
        assert_eq!(result.settings.terminal_font_size, 16);
        let aside = asides(&merged);
        assert_eq!(aside.len(), 1);
        assert_eq!(aside[0].0, "settings");
        assert!(aside[0].2.contains("terminal_font_size = 15"));
    }

    /// Une machine de l'essai au hasard.
    struct Machine {
        state: Bundle,
        base: Option<Bundle>,
    }

    /// Générateur minimal, pour rejouer un échec à partir de son numéro.
    struct Random(u64);

    impl Random {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 >> 33).unwrap() % n
        }
    }

    fn edit(state: &mut Bundle, random: &mut Random, next: &mut u64) {
        *next += 1;
        let (id, fresh) = (ID + *next, format!("v{next}"));
        let hosts = state.list.hosts.len();
        if hosts == 0 || random.below(6) == 0 {
            state.list.hosts.push(host(id, &fresh));
            state.host_secrets.push(secret(id, &fresh));
            return;
        }
        let index = random.below(hosts);
        let target = state.list.hosts[index].id;
        match random.below(11) {
            0 => state.list.hosts[index].name = fresh,
            1 => state.list.hosts[index].port = u16::try_from(*next % 60_000 + 1).unwrap(),
            2 => state.list.hosts[index].tags = vec![fresh],
            3 => {
                let gone = state.list.hosts.remove(index);
                state.host_secrets.retain(|s| s.id != target);
                let of_host = |s: &SecretEntry| gone.actions.iter().any(|a| a.id == s.id);
                state.action_secrets.retain(|s| !of_host(s));
            }
            4 | 5 => {
                state.host_secrets.retain(|s| s.id != target);
                state.host_secrets.push(secret(target, &fresh));
            }
            6 => state.host_secrets.retain(|s| s.id != target),
            7 => {
                state.list.hosts[index].actions.push(action(id));
                state.action_secrets.push(secret(id, &fresh));
            }
            8 => {
                // Toujours vers un hôte plus ancien : pas de boucle sur UNE machine.
                let other = state.list.hosts[random.below(hosts)].id;
                state.list.hosts[index].jump = (other < target).then_some(other);
            }
            9 => {
                state.list.snippets.push(Snippet {
                    id,
                    name: fresh,
                    command: "df".into(),
                    run: true,
                });
                state.list.hosts[index].buttons.push(id);
            }
            _ => {
                if let Some(snippet) = state.list.snippets.pop() {
                    for host in &mut state.list.hosts {
                        host.buttons.retain(|&b| b != snippet.id);
                    }
                }
            }
        }
    }

    fn sync(machine: &mut Machine, server: &mut Option<Bundle>) {
        let merged = match &*server {
            None => machine.state.clone(),
            Some(theirs) => {
                let (base, mine) = (machine.base.as_ref(), &machine.state);
                let merged = merge(base, mine, theirs).unwrap();
                assert!(!merged.jump_error);
                nothing_vanished(base, mine, &merged);
                merged.bundle
            }
        };
        machine.state = merged.clone();
        machine.base = Some(merged.clone());
        *server = Some(merged);
    }

    /// Chaque nom et chaque secret changés ici sont dans le résultat ou mis de côté, et aucun
    /// secret n'est resté sans propriétaire.
    fn nothing_vanished(base: Option<&Bundle>, mine: &Bundle, merged: &Merged) {
        let result = text(&merged.bundle);
        let kept = |value: &str| {
            result.contains(&format!("\"{value}\""))
                || merged
                    .aside
                    .iter()
                    .any(|a| a.value.as_str() == value || a.value.contains(&format!("\"{value}\"")))
        };
        let old = base.map(text).unwrap_or_default();
        let names = mine.list.hosts.iter().map(|h| h.name.as_str());
        let secrets = mine.host_secrets.iter().chain(&mine.action_secrets);
        for value in names.chain(secrets.map(|s| s.secret.as_str())) {
            assert!(
                old.contains(&format!("\"{value}\"")) || kept(value),
                "{value}"
            );
        }
        let list = &merged.bundle.list;
        let owners = list.secret_ids();
        assert!(
            merged
                .bundle
                .action_secrets
                .iter()
                .all(|s| owners.contains(&s.id))
        );
        let owned = |s: &SecretEntry| list.hosts.iter().any(|h| h.id == s.id);
        assert!(merged.bundle.host_secrets.iter().all(owned));
    }

    /// Trois machines modifiées au hasard finissent toujours identiques.
    #[test]
    fn machines_always_end_up_the_same() {
        for seed in 1..=300u64 {
            let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut next = 0;
            let mut server = None;
            let machine = || Machine {
                state: bundle(Vec::new()),
                base: None,
            };
            let mut machines = [machine(), machine(), machine()];
            for _ in 0..12 {
                let one = &mut machines[random.below(3)];
                for _ in 0..random.below(6) {
                    edit(&mut one.state, &mut random, &mut next);
                }
                if random.below(3) > 0 {
                    sync(one, &mut server);
                }
            }
            for _ in 0..2 {
                for one in &mut machines {
                    sync(one, &mut server);
                }
            }
            let expected = text(server.as_ref().unwrap());
            for one in &machines {
                assert_eq!(text(&one.state), expected, "essai {seed}");
            }
        }
    }
}
