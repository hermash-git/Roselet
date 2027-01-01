//! Une synchronisation complète (étape 42), sans écran : lire le serveur, fusionner
//! ([`crate::sync::merge`]), envoyer. Bloquant, à lancer hors du fil de l'interface.
//!
//! Rien n'est écrit ici. L'app applique ensuite le résultat dans cet ordre, le seul qui ne perd
//! rien si tout s'arrête au milieu : trousseau (avec mes valeurs écartées), liste d'hôtes,
//! réglages, puis SEULEMENT ALORS la version commune ([`write_base`]). Une version commune en
//! avance sur la liste ferait passer les changements des autres pour des suppressions d'ici ;
//! en retard, elle fait seulement refaire la même fusion.

use std::path::Path;

use roselet_core::{NotUnique, Zeroizing};
use roselet_vault::{SyncCode, VaultError, write_private};

use crate::sync::{Merged, merge};
use crate::sync_client::{MAX_SIZE, Put, Remote, ServerError};
use crate::transfer::{Bundle, BundleProblem};

/// Envois de suite dépassés par une autre machine avant d'abandonner jusqu'à la prochaine fois.
const ATTEMPTS: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncError {
    Server(ServerError),
    /// Fichier fait avec un autre code de synchronisation.
    WrongCode,
    /// Contenu modifié ou abîmé (détail technique, sans contenu).
    Damaged(String),
    /// Fait par une version plus récente de Roselet : ne rien envoyer par-dessus.
    Newer,
    /// Le serveur est revenu à une version plus ancienne que celle déjà vue ici.
    WentBack {
        seen: u64,
        found: u64,
    },
    /// Le numéro donné par le serveur n'est pas celui du contenu.
    WrongNumber {
        announced: u64,
        inside: u64,
    },
    /// Version trop ancienne : le serveur ne la garde plus.
    VersionGone,
    /// Un élément a encore un petit identifiant : passer [`crate::sync::renumber`].
    NotUnique,
    /// Trop de machines à la fois : on réessaiera.
    Crowded,
    /// Souci sur cette machine (texte déjà traduit).
    Local(String),
}

impl SyncError {
    /// Peut se résoudre seul : on réessaie. Le reste demande un geste de l'utilisateur.
    pub fn is_passing(&self) -> bool {
        match self {
            Self::Server(error) => !matches!(error, ServerError::Refused | ServerError::TooBig),
            Self::Crowded | Self::Local(_) => true,
            _ => false,
        }
    }
}

impl From<ServerError> for SyncError {
    fn from(error: ServerError) -> Self {
        Self::Server(error)
    }
}

impl From<NotUnique> for SyncError {
    fn from(_: NotUnique) -> Self {
        Self::NotUnique
    }
}

/// Résultat à appliquer ici.
pub struct Synced {
    pub merged: Merged,
    /// Nouvelle version commune, telle que sur le serveur ; `None` si elle n'a pas changé.
    pub base: Option<Vec<u8>>,
    /// Une version a été envoyée.
    pub sent: bool,
}

/// Contenu comparable : sans la date, la version de l'app ni le numéro, et rangé.
fn canonical(bundle: &Bundle, server_keys: bool) -> Zeroizing<String> {
    let mut bundle = bundle.clone();
    bundle.app.clear();
    bundle.exported_at = 0;
    bundle.sync_version = 0;
    bundle.list.hosts.sort_by_key(|h| h.id);
    bundle.list.snippets.sort_by_key(|s| s.id);
    bundle.list.folders.sort_by(|a, b| a.path.cmp(&b.path));
    bundle.host_secrets.sort_by_key(|s| s.id);
    bundle.action_secrets.sort_by_key(|s| s.id);
    bundle.ssh_keys.sort_by_key(|k| k.id);
    if server_keys {
        let place = |k: &crate::transfer::ServerKey| (k.address.clone(), k.port, k.key.clone());
        bundle.server_keys.sort_by_key(place);
    } else {
        bundle.server_keys.clear();
    }
    // Un contenu impossible à écrire ne partirait pas non plus : l'envoi donnera l'erreur.
    bundle.to_text().unwrap_or_default()
}

/// Même contenu, clés de serveur comprises.
pub fn same(a: &Bundle, b: &Bundle) -> bool {
    canonical(a, true) == canonical(b, true)
}

/// Même contenu, clés de serveur mises à part : elles s'ajoutent sans rien changer d'autre, et
/// une clé différente ici reste ici.
pub fn same_but_server_keys(a: &Bundle, b: &Bundle) -> bool {
    canonical(a, false) == canonical(b, false)
}

fn seal(code: &SyncCode, bundle: &Bundle) -> Result<Vec<u8>, SyncError> {
    let text = bundle.to_text().map_err(SyncError::Damaged)?;
    let sealed = code
        .seal(text.as_bytes())
        .map_err(|e| SyncError::Damaged(e.to_string()))?;
    if sealed.len() > MAX_SIZE {
        return Err(ServerError::TooBig.into());
    }
    Ok(sealed)
}

/// Déchiffre une version du serveur (ou la version commune).
pub fn open(code: &SyncCode, bytes: &[u8]) -> Result<Bundle, SyncError> {
    let plain = code.open(bytes).map_err(|e| match e {
        VaultError::WrongPassword => SyncError::WrongCode,
        other => SyncError::Damaged(other.to_string()),
    })?;
    Bundle::parse(&plain).map_err(|problem| match problem {
        BundleProblem::Newer => SyncError::Newer,
        BundleProblem::Invalid(detail) => SyncError::Damaged(detail),
    })
}

/// Lit une version du serveur et vérifie qu'il n'a pas menti sur son numéro.
pub fn fetch(
    remote: &impl Remote,
    code: &SyncCode,
    version: Option<u64>,
) -> Result<Option<(Bundle, Vec<u8>)>, SyncError> {
    let Some((announced, bytes)) = remote.get(version)? else {
        return Ok(None);
    };
    let bundle = open(code, &bytes)?;
    let inside = bundle.sync_version;
    if inside != announced || version.is_some_and(|v| v != inside) {
        return Err(SyncError::WrongNumber { announced, inside });
    }
    Ok(Some((bundle, bytes)))
}

/// Synchronise `mine`, réuni trousseau OUVERT. `base` : dernière version commune
/// ([`read_base`]), `None` la première fois. `Ok(None)` : rien n'a changé nulle part.
pub fn sync(
    remote: &impl Remote,
    code: &SyncCode,
    base: Option<&Bundle>,
    mine: &Bundle,
) -> Result<Option<Synced>, SyncError> {
    let seen = base.map_or(0, |b| b.sync_version);
    let unchanged = base.is_some_and(|b| same(b, mine));
    for _ in 0..ATTEMPTS {
        let versions = remote.versions()?;
        let current = versions.first().map_or(0, |v| v.version);
        let back = |found| SyncError::WentBack { seen, found };
        if current < seen {
            return Err(back(current));
        }
        let (theirs, bytes) = match base {
            Some(_) if current == seen && unchanged => return Ok(None),
            Some(base) if current == seen => (Some(base.clone()), None),
            _ if current == 0 => (None, None),
            _ => {
                let (bundle, bytes) = fetch(remote, code, None)?.ok_or(back(0))?;
                if bundle.sync_version < current {
                    return Err(back(bundle.sync_version));
                }
                (Some(bundle), Some(bytes))
            }
        };
        // Serveur vide : fusionner avec soi-même ne fait que vérifier les identifiants.
        let mut merged = merge(base, mine, theirs.as_ref().unwrap_or(mine))?;
        let from = theirs.as_ref().map_or(0, |t| t.sync_version);
        if theirs.is_some_and(|theirs| same(&merged.bundle, &theirs)) {
            merged.bundle.sync_version = from;
            return Ok(Some(Synced {
                merged,
                base: bytes,
                sent: false,
            }));
        }
        merged.bundle.sync_version = from + 1;
        let sealed = seal(code, &merged.bundle)?;
        match remote.put(from, &sealed)? {
            Put::Saved(announced) if announced == from + 1 => {
                return Ok(Some(Synced {
                    merged,
                    base: Some(sealed),
                    sent: true,
                }));
            }
            Put::Saved(announced) => {
                return Err(SyncError::WrongNumber {
                    announced,
                    inside: from + 1,
                });
            }
            Put::Behind => {}
        }
    }
    Err(SyncError::Crowded)
}

/// Renvoie une ancienne version comme la plus récente ; la synchronisation suivante l'applique
/// ici comme sur les autres machines. `seen` : dernier numéro vu ici.
pub fn revert(
    remote: &impl Remote,
    code: &SyncCode,
    version: u64,
    seen: u64,
) -> Result<(), SyncError> {
    let current = remote.versions()?.first().map_or(0, |v| v.version);
    if current < seen {
        let found = current;
        return Err(SyncError::WentBack { seen, found });
    }
    let found = fetch(remote, code, Some(version))?;
    let (mut bundle, _) = found.ok_or(SyncError::VersionGone)?;
    bundle.sync_version = current + 1;
    match remote.put(current, &seal(code, &bundle)?)? {
        Put::Saved(announced) if announced == current + 1 => Ok(()),
        Put::Saved(announced) => Err(SyncError::WrongNumber {
            announced,
            inside: current + 1,
        }),
        Put::Behind => Err(SyncError::Crowded),
    }
}

/// Reporte sur `merged` ce qui a changé ici PENDANT la synchronisation : `then` a été
/// synchronisé, `now` est l'état au moment d'appliquer. Partira la prochaine fois.
pub fn catch_up(then: &Bundle, now: &Bundle, merged: Merged) -> Result<Merged, SyncError> {
    if same(then, now) {
        return Ok(merged);
    }
    let mut late = merge(Some(then), now, &merged.bundle)?;
    late.bundle.sync_version = merged.bundle.sync_version;
    late.aside.splice(0..0, merged.aside);
    late.jump_error |= merged.jump_error;
    Ok(late)
}

/// Version commune gardée sur cette machine, telle que reçue ou envoyée, donc chiffrée. `None`
/// si le fichier n'existe pas ou n'est pas lisible avec ce code : la fusion se fait alors comme
/// la première fois, où rien ne peut être supprimé.
pub fn read_base(file: &Path, code: &SyncCode) -> std::io::Result<Option<Bundle>> {
    match std::fs::read(file) {
        Ok(bytes) => Ok(open(code, &bytes).ok().filter(|b| b.sync_version > 0)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// À appeler en DERNIER, une fois le reste sur le disque (voir en haut de ce fichier).
pub fn write_base(file: &Path, sealed: &[u8]) -> roselet_vault::Result<()> {
    write_private(file, sealed)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;

    use super::*;
    use crate::settings::Settings;
    use crate::sync::tests::{ID, bundle, host, secret};
    use crate::sync_client::{Client, Version};
    use crate::transfer::KeyEntry;
    use roselet_core::{HostAuth, HostStore, KnownHosts, PublicKey};
    use roselet_vault::Vault;
    use roselet_vault::secrecy::SecretString;

    /// Serveur en mémoire, avec de quoi jouer une machine qui passe devant ou un serveur menteur.
    #[derive(Default)]
    pub(crate) struct Memory {
        versions: RefCell<Vec<Vec<u8>>>,
        /// Versions envoyées par une autre machine juste avant chacun de nos envois.
        race: RefCell<Vec<Vec<u8>>>,
        /// Numéro annoncé à la place du vrai.
        lie: Cell<Option<u64>>,
        gets: Cell<usize>,
    }

    impl Memory {
        fn last(&self) -> Bundle {
            let versions = self.versions.borrow();
            Bundle::parse(&code().open(versions.last().unwrap()).unwrap()).unwrap()
        }

        pub(crate) fn count(&self) -> u64 {
            self.versions.borrow().len() as u64
        }
    }

    impl Remote for Memory {
        fn versions(&self) -> Result<Vec<Version>, ServerError> {
            let version = |version| Version {
                version,
                machine: "pc".into(),
                at: 0,
                size: 0,
            };
            let last = self.lie.get().unwrap_or(self.count());
            Ok((1..=last).rev().map(version).collect())
        }

        fn get(&self, version: Option<u64>) -> Result<Option<(u64, Vec<u8>)>, ServerError> {
            self.gets.set(self.gets.get() + 1);
            let number = version.unwrap_or(self.count());
            let versions = self.versions.borrow();
            let found = usize::try_from(number)
                .unwrap()
                .checked_sub(1)
                .and_then(|i| versions.get(i));
            Ok(found.map(|bytes| (self.lie.get().unwrap_or(number), bytes.clone())))
        }

        fn put(&self, base: u64, bytes: &[u8]) -> Result<Put, ServerError> {
            if let Some(other) = self.race.borrow_mut().pop() {
                self.versions.borrow_mut().push(other);
            }
            if base != self.count() {
                return Ok(Put::Behind);
            }
            self.versions.borrow_mut().push(bytes.to_vec());
            Ok(Put::Saved(base + 1))
        }
    }

    fn code() -> SyncCode {
        // 128 zéros : le contrôle vaut zéro.
        SyncCode::parse(&"0".repeat(28)).unwrap()
    }

    fn sealed(mut content: Bundle, version: u64) -> Vec<u8> {
        content.sync_version = version;
        seal(&code(), &content).unwrap()
    }

    fn names(bundle: &Bundle) -> Vec<&str> {
        let mut names: Vec<_> = bundle.list.hosts.iter().map(|h| h.name.as_str()).collect();
        names.sort_unstable();
        names
    }

    fn go(server: &Memory, base: Option<&Bundle>, mine: &Bundle) -> Option<Synced> {
        sync(server, &code(), base, mine).unwrap()
    }

    #[test]
    fn the_first_machine_sends_and_the_second_joins() {
        let server = Memory::default();
        let mut mine = bundle(vec![host(ID + 1, "a")]);
        mine.host_secrets = vec![secret(ID + 1, "s")];
        let first = go(&server, None, &mine).unwrap();
        assert!(first.sent && first.merged.aside.is_empty());
        let base = open(&code(), &first.base.unwrap()).unwrap();
        assert_eq!(base.sync_version, 1);
        assert!(same(&base, &mine));
        // Rien de lisible sur le serveur.
        let stored = String::from_utf8_lossy(&server.versions.borrow()[0]).into_owned();
        assert!(!stored.contains("hosts") && stored.starts_with("age-encryption.org"));

        // Rien de neuf : ni envoi, ni téléchargement.
        assert!(go(&server, Some(&base), &mine).is_none());
        assert_eq!((server.count(), server.gets.get()), (1, 0));

        let other = bundle(vec![host(ID + 2, "b")]);
        let second = go(&server, None, &other).unwrap();
        assert_eq!(names(&second.merged.bundle), ["a", "b"]);
        assert_eq!(server.last().sync_version, 2);
        // La première reprend le tout sans rien renvoyer.
        let back = go(&server, Some(&base), &mine).unwrap();
        assert!(!back.sent && back.base.is_some());
        assert!(same(&back.merged.bundle, &server.last()));
        assert_eq!(server.count(), 2);
    }

    #[test]
    fn a_machine_that_was_faster_is_merged_not_overwritten() {
        let server = Memory::default();
        let start = bundle(vec![host(ID + 1, "a")]);
        let base = open(&code(), &go(&server, None, &start).unwrap().base.unwrap()).unwrap();
        let (mut mine, mut fast) = (base.clone(), base.clone());
        mine.list.hosts[0].port = 2222;
        fast.list.hosts.push(host(ID + 2, "b"));
        server.race.borrow_mut().push(sealed(fast, 2));
        let done = go(&server, Some(&base), &mine).unwrap();
        assert_eq!(done.merged.bundle.sync_version, 3);
        assert_eq!(names(&server.last()), ["a", "b"]);
        let a = |b: &Bundle| b.list.hosts.iter().find(|h| h.name == "a").unwrap().port;
        assert_eq!(a(&server.last()), 2222);

        // Toujours dépassé : on abandonne sans boucler.
        for version in (4..20).rev() {
            let mut other = server.last();
            other.list.hosts[0].name = format!("v{version}");
            server.race.borrow_mut().push(sealed(other, version));
        }
        mine.list.hosts[0].tags = vec!["prod".into()];
        let late = sync(&server, &code(), Some(&base), &mine);
        assert_eq!(late.err(), Some(SyncError::Crowded));
    }

    /// Un serveur piraté ou restauré ne peut ni effacer, ni remplacer, ni rejouer.
    #[test]
    fn a_lying_server_is_stopped() {
        let server = Memory::default();
        let mine = bundle(vec![host(ID + 1, "a")]);
        for name in ["a", "b", "c"] {
            let version = server.count() + 1;
            let bytes = sealed(bundle(vec![host(ID + 1, name)]), version);
            server.versions.borrow_mut().push(bytes);
        }
        let base = server.last();
        let run = |base: Option<&Bundle>| sync(&server, &code(), base, &mine).err();

        let all = server.versions.take();
        *server.versions.borrow_mut() = all[..2].to_vec();
        let back = |found| Some(SyncError::WentBack { seen: 3, found });
        assert_eq!(run(Some(&base)), back(2));
        // La même ancienne version, avec un numéro inventé.
        server.lie.set(Some(9));
        let wrong = SyncError::WrongNumber {
            announced: 9,
            inside: 2,
        };
        assert_eq!(run(Some(&base)), Some(wrong.clone()));
        assert_eq!(run(None), Some(wrong));
        server.lie.set(None);
        server.versions.borrow_mut().clear();
        assert_eq!(run(Some(&base)), back(0));

        // Fichier d'un autre code, abîmé, ou venu d'une version plus récente de Roselet.
        let other = SyncCode::random().seal(b"format = 1").unwrap();
        let mut damaged = all[0].clone();
        *damaged.last_mut().unwrap() ^= 1;
        let mut newer = bundle(Vec::new());
        newer.format = crate::transfer::FORMAT + 1;
        let cases = [
            (other, "WrongCode"),
            (damaged, "Damaged"),
            (sealed(newer, 1), "Newer"),
        ];
        for (bytes, expected) in cases {
            *server.versions.borrow_mut() = vec![bytes];
            let error = format!("{:?}", run(None).unwrap());
            assert!(error.starts_with(expected), "{error}");
            assert_eq!(server.count(), 1, "rien n'est envoyé par-dessus");
        }
        // Un petit identifiant ne part jamais.
        server.versions.borrow_mut().clear();
        let small = bundle(vec![host(1, "a")]);
        let refused = sync(&server, &code(), None, &small).err();
        assert_eq!(refused, Some(SyncError::NotUnique));
        assert_eq!(server.count(), 0);
    }

    #[test]
    fn changes_made_meanwhile_wait_for_the_next_time() {
        let server = Memory::default();
        let mut start = bundle(vec![host(ID + 1, "a"), host(ID + 2, "b")]);
        start.host_secrets = vec![secret(ID + 1, "s")];
        let base = open(&code(), &go(&server, None, &start).unwrap().base.unwrap()).unwrap();
        let mut theirs = base.clone();
        theirs.list.hosts[1].name = "b2".into();
        server.versions.borrow_mut().push(sealed(theirs, 2));
        let done = go(&server, Some(&base), &start).unwrap();
        // Pendant ce temps, ici : un hôte ajouté et un secret changé.
        let mut now = start.clone();
        now.list.hosts.push(host(ID + 3, "c"));
        now.host_secrets = vec![secret(ID + 1, "neuf")];
        let applied = catch_up(&start, &now, done.merged).unwrap();
        assert_eq!(names(&applied.bundle), ["a", "b2", "c"]);
        assert_eq!(applied.bundle.host_secrets[0].secret.as_str(), "neuf");
        assert!(applied.aside.is_empty());
        let base = open(&code(), &done.base.unwrap()).unwrap();
        let next = go(&server, Some(&base), &applied.bundle).unwrap();
        assert!(next.sent && next.merged.aside.is_empty());
        assert_eq!(names(&server.last()), ["a", "b2", "c"]);
    }

    fn work_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("roselet-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Une machine complète, avec ses vrais fichiers.
    struct Machine {
        dir: PathBuf,
        store: HostStore,
        vault: Vault,
        settings: Settings,
        code: SyncCode,
    }

    impl Machine {
        fn new(dir: PathBuf, code: &SyncCode) -> Self {
            let master = SecretString::from("maitre-de-test");
            Self {
                store: HostStore::load(dir.join("hosts.toml")).unwrap(),
                vault: Vault::create(dir.join("vault.age"), master).unwrap(),
                settings: Settings::default(),
                code: code.clone(),
                dir,
            }
        }

        fn known(&self) -> KnownHosts {
            KnownHosts::new(self.dir.join("known_hosts"), Vec::new())
        }

        fn bundle(&self) -> Bundle {
            let known = self.known();
            Bundle::gather(&self.store, Some(&self.vault), &self.settings, Some(&known)).unwrap()
        }

        /// Dans l'ordre annoncé en haut de ce fichier. Renvoie (envoyé, valeurs écartées).
        fn sync(&mut self, remote: &impl Remote) -> Option<(bool, usize)> {
            let file = self.dir.join("sync.age");
            let base = read_base(&file, &self.code).unwrap();
            let mine = self.bundle();
            let done = sync(remote, &self.code, base.as_ref(), &mine);
            let done = done.unwrap()?;
            let Merged { bundle, aside, .. } = done.merged;
            let count = aside.len();
            let (store, vault) = (&mut self.store, &mut self.vault);
            let job = crate::sync::adopt(&bundle, aside, store, vault).unwrap();
            job.write().unwrap();
            self.store.save().unwrap();
            self.settings = bundle.settings.clone().keeping_local(&self.settings);
            self.known().merge(&bundle.known_keys()).unwrap();
            if let Some(sealed) = done.base {
                write_base(&file, &sealed).unwrap();
            }
            Some((done.sent, count))
        }
    }

    /// Deux machines avec leurs vrais fichiers finissent identiques, puis ne font plus rien.
    fn two_machines_share_everything(first: &impl Remote, second: &impl Remote, dir: &Path) {
        let code = SyncCode::random();
        let machine = |name: &str| {
            let dir = dir.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            Machine::new(dir, &code)
        };
        let (mut pc, mut portable) = (machine("pc"), machine("portable"));

        let mut web = host(ID + 1, "web");
        web.auth = HostAuth::StoredKey { id: ID + 7 };
        pc.store.upsert(web);
        pc.store.upsert(host(ID + 2, "nas"));
        pc.settings.log_all = true;
        pc.settings.local_shell = "zsh".into();
        let key = PublicKey::from_openssh(SERVER_KEY).unwrap();
        pc.known().learn("web", 22, &key).unwrap();
        let entry = KeyEntry {
            id: ID + 7,
            name: "perso".into(),
            private: Zeroizing::new(crate::ssh_keys::tests::private_key('A')),
        };
        let mut start = pc.bundle();
        start.ssh_keys = vec![entry];
        start.host_secrets = vec![secret(ID + 2, "mot de passe")];
        let _ = crate::sync::adopt(&start, Vec::new(), &mut pc.store, &mut pc.vault).unwrap();

        assert_eq!(pc.sync(first), Some((true, 0)));
        assert_eq!(portable.sync(second), Some((false, 0)));
        assert!(same(&pc.bundle(), &portable.bundle()));
        assert_eq!(portable.vault.get(ID + 2).unwrap().as_str(), "mot de passe");
        let received = portable.vault.ssh_key(ID + 7).unwrap();
        assert!(received.public.starts_with("ssh-ed25519 "));
        assert!(portable.settings.log_all && portable.settings.local_shell.is_empty());
        assert_eq!(portable.known().entries().unwrap().len(), 1);

        // Le même secret changé des deux côtés, un hôte renommé ici et un supprimé là-bas.
        let _ = pc.vault.set(ID + 2, Zeroizing::new("pc".into())).unwrap();
        let _ = portable
            .vault
            .set(ID + 2, Zeroizing::new("portable".into()));
        pc.store.update(ID + 2, |h| h.name = "nas-pc".into());
        portable.store.remove(ID + 1);
        assert_eq!(portable.sync(second), Some((true, 0)));
        assert_eq!(pc.sync(first), Some((true, 1)));
        assert_eq!(portable.sync(second), Some((false, 0)));
        assert!(same(&pc.bundle(), &portable.bundle()));
        assert_eq!(names(&pc.bundle()), ["nas-pc"]);
        assert_eq!(pc.vault.get(ID + 2).unwrap().as_str(), "portable");
        // Relu du disque, comme au prochain lancement.
        let master = SecretString::from("maitre-de-test");
        let vault = Vault::unlock(pc.dir.join("vault.age"), master).unwrap();
        assert_eq!(vault.set_aside()[0].value.as_str(), "pc");
        assert_eq!(vault.get(ID + 2).unwrap().as_str(), "portable");
        let store = HostStore::load(pc.dir.join("hosts.toml")).unwrap();
        assert_eq!(store.hosts().len(), 1);

        assert_eq!((pc.sync(first), portable.sync(second)), (None, None));

        // Version commune perdue : rien n'est supprimé, et tout se remet d'accord.
        std::fs::write(portable.dir.join("sync.age"), b"abime").unwrap();
        assert_eq!(portable.sync(second), Some((false, 0)));
        assert_eq!((pc.sync(first), portable.sync(second)), (None, None));
    }

    const SERVER_KEY: &str =
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJdD7y3aLq454yWBdwLWbieU1ebz9/cu7/QEXn9OIeZJ";

    #[test]
    fn two_machines_with_their_files() {
        let (server, dir) = (Memory::default(), work_dir("sync"));
        two_machines_share_everything(&server, &server, &dir);
    }

    /// La même chose contre le vrai programme `roselet-sync` :
    #[test]
    fn an_older_version_comes_back_as_the_latest() {
        let server = Memory::default();
        let old = bundle(vec![host(ID + 1, "a"), host(ID + 2, "b")]);
        let _ = go(&server, None, &old).unwrap();
        let base = server.last();
        let mut new = old.clone();
        new.list.hosts.pop();
        new.list.hosts[0].name = "change".into();
        let _ = go(&server, Some(&base), &new).unwrap();
        let base = server.last();
        assert_eq!(names(&base), ["change"]);

        revert(&server, &code(), 1, 2).unwrap();
        assert_eq!(server.count(), 3);
        assert_eq!(server.last().sync_version, 3);
        // Ici, rien n'avait changé : l'ancienne version s'applique, sans valeur mise de côté.
        let back = go(&server, Some(&base), &new).unwrap();
        assert!(same(&back.merged.bundle, &old) && !back.sent);
        assert!(back.merged.aside.is_empty());

        assert_eq!(revert(&server, &code(), 9, 3), Err(SyncError::VersionGone));
        server.lie.set(Some(2));
        let went_back = SyncError::WentBack { seen: 3, found: 2 };
        assert_eq!(revert(&server, &code(), 1, 3), Err(went_back));
    }

    /// `ROSELET_SYNC_BIN=… cargo test -p roselet-app --lib real_server -- --ignored`.
    #[test]
    #[ignore = "demande le programme roselet-sync (ROSELET_SYNC_BIN)"]
    fn two_machines_through_the_real_server() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};

        struct Stop(std::process::Child);
        impl Drop for Stop {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }

        let dir = work_dir("sync-server");
        let program = std::env::var_os("ROSELET_SYNC_BIN").expect("ROSELET_SYNC_BIN");
        let command = |args: &[&str]| {
            let mut command = Command::new(&program);
            command
                .args(args)
                .env("ROSELET_SYNC_DATA", dir.join("server"));
            command
        };
        let mut serve = command(&["serve"]);
        serve.env("ROSELET_SYNC_LISTEN", "127.0.0.1:0");
        let mut server = Stop(serve.stderr(Stdio::piped()).spawn().unwrap());
        let mut lines = BufReader::new(server.0.stderr.take().unwrap()).lines();
        let url = loop {
            let line = lines.next().unwrap().unwrap();
            if let Some(address) = line.strip_prefix("Listening on ") {
                break address.trim().to_owned();
            }
        };
        std::thread::spawn(move || lines.for_each(drop));
        let run = |args: &[&str]| {
            let output = command(args).output().unwrap();
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).unwrap()
        };
        let client = |name: &str| Client::new(&url, &run(&["add", name])).unwrap();
        let (pc, portable) = (client("pc"), client("portable"));
        assert_eq!(pc.versions(), Ok(Vec::new()));
        assert_eq!(pc.get(None), Ok(None));
        two_machines_share_everything(&pc, &portable, &dir);

        let versions = pc.versions().unwrap();
        assert_eq!(versions.len(), 3);
        assert_eq!(
            (versions[0].version, versions[0].machine.as_str()),
            (3, "pc")
        );
        assert_eq!(pc.get(Some(1)).unwrap().unwrap().0, 1);
        assert_eq!(pc.get(Some(9)), Ok(None));
        assert_eq!(pc.put(1, &sealed(bundle(Vec::new()), 2)), Ok(Put::Behind));
        let huge = vec![0; MAX_SIZE + 1];
        assert_eq!(pc.put(3, &huge), Err(ServerError::TooBig));

        // Un autre espace est vide, et une machine révoquée n'a plus accès.
        run(&["create", "alice"]);
        assert_eq!(client("alice/pc").versions(), Ok(Vec::new()));
        run(&["revoke", "portable"]);
        assert_eq!(portable.versions(), Err(ServerError::Refused));
        assert!(pc.versions().is_ok());
        drop(server);
        assert!(matches!(pc.versions(), Err(ServerError::Unreachable(_))));
    }
}
