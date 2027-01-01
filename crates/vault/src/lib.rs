//! Coffre chiffré de Roselet : mots de passe et passphrases, protégés par un mot de passe
//! maître.
//!
//! Chiffrement : format **age** (`scrypt` pour dériver la clé du mot de passe maître,
//! ChaCha20-Poly1305 en flux). Nous n'écrivons ni format, ni gestion de nonces, ni paramètres
//! cryptographiques : tout vient de la crate `age`. Le fichier est illisible dans un éditeur.
//!
//! Le coût de `scrypt` vise ~1 s par opération : [`Vault::create`], [`Vault::unlock`] et
//! [`SaveJob::write`] sont donc à exécuter hors du fil de l'interface.

mod code;

use std::collections::HashMap;
use std::fmt;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use age::secrecy::SecretString;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

pub use age::secrecy;
pub use code::SyncCode;

/// Longueur minimale du mot de passe maître (en caractères).
pub const MIN_MASTER_LEN: usize = 10;

/// Version du contenu (déchiffré) du coffre.
const FORMAT_VERSION: u32 = 1;
/// Version écrite dès qu'il y a une clé SSH (étape 39), une valeur mise de côté (étape 40) ou
/// un compte de synchronisation (étape 42) :
/// une version de Roselet qui ne les connaît pas refuse alors le coffre, au lieu de les effacer
/// en réenregistrant.
const FORMAT_EXTENDED: u32 = 2;

/// Coût `scrypt` le plus élevé accepté à l'ouverture (2^22, 4 Gio) : un fichier piégé ne bloque
/// pas la machine. Limite FIXE : celle de age suit la vitesse mesurée à l'instant, et refusait un
/// trousseau intact sur une machine très chargée. Roselet écrit pour ~1 s, soit 2^17 à 2^20.
const MAX_WORK_FACTOR: u8 = 22;

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("a keychain already exists ({})", .0.display())]
    AlreadyExists(PathBuf),
    #[error("no keychain ({})", .0.display())]
    NotFound(PathBuf),
    #[error("wrong master password")]
    WrongPassword,
    /// Détail technique (texte de age ou de toml, en anglais).
    #[error("keychain damaged or modified: {0}")]
    Corrupted(String),
    /// Coût `scrypt` au-dessus de la limite : refusé avant tout calcul.
    #[error("the file asks for too much computation (scrypt 2^{0})")]
    TooCostly(u8),
    #[error("unsupported keychain format (version {0})")]
    UnsupportedVersion(u32),
    #[error("cannot read or write the keychain {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("encryption failed: {0}")]
    Encrypt(String),
}

/// Nouveau mot de passe maître refusé par [`check_master`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MasterProblem {
    /// Moins de [`MIN_MASTER_LEN`] caractères.
    #[error("at least {MIN_MASTER_LEN} characters")]
    TooShort,
    #[error("the two entries do not match")]
    Mismatch,
}

pub type Result<T> = std::result::Result<T, VaultError>;

/// Contenu déchiffré, tel que sérialisé en TOML à l'intérieur du fichier age.
#[derive(Serialize, Deserialize)]
struct Contents {
    version: u32,
    #[serde(default)]
    secrets: Vec<Entry>,
    /// Secrets des actions à la connexion (étape 23) ; absent d'un ancien coffre.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    action_secrets: Vec<ActionEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ssh_keys: Vec<KeyEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    set_aside: Vec<AsideEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sync: Option<SyncEntry>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    host_id: u64,
    secret: String,
}

#[derive(Serialize, Deserialize)]
struct ActionEntry {
    action_id: u64,
    secret: String,
}

#[derive(Serialize, Deserialize)]
struct KeyEntry {
    id: u64,
    name: String,
    public: String,
    private: String,
}

#[derive(Serialize, Deserialize)]
struct AsideEntry {
    kind: String,
    item: String,
    name: String,
    at: u64,
    value: String,
}

#[derive(Serialize, Deserialize)]
struct SyncEntry {
    url: String,
    token: String,
    code: String,
}

/// Serveur de synchronisation de cette machine.
#[derive(Clone)]
pub struct SyncAccount {
    pub url: String,
    /// Jeton de CETTE machine, donné par le serveur.
    pub token: Zeroizing<String>,
    /// Le même sur toutes les machines, inconnu du serveur.
    pub code: SyncCode,
}

impl fmt::Debug for SyncAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyncAccount")
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}

/// Valeur d'ici écartée par une synchronisation (le serveur avait changé la même), gardée pour
/// être reprise. Le coffre ne l'interprète pas.
#[derive(Clone)]
pub struct Aside {
    /// Sorte de valeur, choisie par l'app.
    pub kind: String,
    /// Identifiant ou chemin de l'élément.
    pub item: String,
    /// Nom affichable de l'élément.
    pub name: String,
    /// Date (secondes Unix).
    pub at: u64,
    pub value: Zeroizing<String>,
}

impl fmt::Debug for Aside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Aside")
            .field("kind", &self.kind)
            .field("item", &self.item)
            .finish_non_exhaustive()
    }
}

/// Clé SSH rangée dans le coffre. Le coffre ne l'interprète pas : il garde des textes.
#[derive(Clone)]
pub struct SshKey {
    pub name: String,
    /// Ligne de clé publique (`ssh-ed25519 AAAA…`), affichable.
    pub public: String,
    pub private: Zeroizing<String>,
}

impl fmt::Debug for SshKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SshKey")
            .field("name", &self.name)
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

/// Vérifie la robustesse minimale d'un nouveau mot de passe maître.
pub fn check_master(password: &str, confirmation: &str) -> std::result::Result<(), MasterProblem> {
    if password.chars().count() < MIN_MASTER_LEN {
        Err(MasterProblem::TooShort)
    } else if password != confirmation {
        Err(MasterProblem::Mismatch)
    } else {
        Ok(())
    }
}

/// Coffre déverrouillé : secrets en clair EN MÉMOIRE seulement, dans des types qui
/// s'effacent à la destruction. Verrouiller = détruire cette valeur.
pub struct Vault {
    path: PathBuf,
    master: SecretString,
    secrets: HashMap<u64, Zeroizing<String>>,
    /// Secrets des actions à la connexion, par identifiant d'action.
    action_secrets: HashMap<u64, Zeroizing<String>>,
    ssh_keys: HashMap<u64, SshKey>,
    set_aside: Vec<Aside>,
    sync: Option<SyncAccount>,
    /// `None` : coût `scrypt` choisi par age (~1 s). `Some` : tests uniquement.
    work_factor: Option<u8>,
}

impl fmt::Debug for Vault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vault")
            .field("path", &self.path)
            .field("secrets", &self.secrets.len())
            .field("action_secrets", &self.action_secrets.len())
            .field("ssh_keys", &self.ssh_keys.len())
            .field("set_aside", &self.set_aside.len())
            .finish_non_exhaustive()
    }
}

impl Vault {
    pub fn exists(path: &Path) -> bool {
        path.is_file()
    }

    /// Crée un coffre vide et l'écrit (opération lente).
    pub fn create(path: impl Into<PathBuf>, master: SecretString) -> Result<Self> {
        Self::create_with(path.into(), master, None)
    }

    fn create_with(path: PathBuf, master: SecretString, work_factor: Option<u8>) -> Result<Self> {
        if Self::exists(&path) {
            return Err(VaultError::AlreadyExists(path));
        }
        let vault = Self {
            path,
            master,
            secrets: HashMap::new(),
            action_secrets: HashMap::new(),
            ssh_keys: HashMap::new(),
            set_aside: Vec::new(),
            sync: None,
            work_factor,
        };
        vault.save_job()?.write()?;
        Ok(vault)
    }

    /// Déchiffre le coffre (opération lente).
    pub fn unlock(path: impl Into<PathBuf>, master: SecretString) -> Result<Self> {
        let path = path.into();
        let io = |source| VaultError::Io {
            path: path.clone(),
            source,
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(VaultError::NotFound(path));
            }
            Err(e) => return Err(io(e)),
        };
        // Le contenu déchiffré est effacé de la mémoire à la fin de la fonction.
        let plaintext = open(&bytes, master.clone())?;
        let text = std::str::from_utf8(&plaintext)
            .map_err(|_| VaultError::Corrupted("content is not UTF-8".into()))?;
        let contents: Contents =
            toml::from_str(text).map_err(|e| VaultError::Corrupted(e.to_string()))?;
        if !(FORMAT_VERSION..=FORMAT_EXTENDED).contains(&contents.version) {
            return Err(VaultError::UnsupportedVersion(contents.version));
        }
        let secrets = contents
            .secrets
            .into_iter()
            // Déplacer le `String` garde le même tampon : `Zeroizing` l'effacera.
            .map(|entry| (entry.host_id, Zeroizing::new(entry.secret)))
            .collect();
        let action_secrets = contents
            .action_secrets
            .into_iter()
            .map(|entry| (entry.action_id, Zeroizing::new(entry.secret)))
            .collect();
        let ssh_keys = contents
            .ssh_keys
            .into_iter()
            .map(|entry| {
                let key = SshKey {
                    name: entry.name,
                    public: entry.public,
                    private: Zeroizing::new(entry.private),
                };
                (entry.id, key)
            })
            .collect();
        let set_aside = contents
            .set_aside
            .into_iter()
            .map(|entry| Aside {
                kind: entry.kind,
                item: entry.item,
                name: entry.name,
                at: entry.at,
                value: Zeroizing::new(entry.value),
            })
            .collect();
        let sync = match contents.sync {
            None => None,
            Some(entry) => {
                let (token, code) = (Zeroizing::new(entry.token), Zeroizing::new(entry.code));
                Some(SyncAccount {
                    url: entry.url,
                    token,
                    code: SyncCode::parse(&code)
                        .ok_or_else(|| VaultError::Corrupted("synchronisation code".into()))?,
                })
            }
        };
        Ok(Self {
            path,
            master,
            secrets,
            action_secrets,
            ssh_keys,
            set_aside,
            sync,
            work_factor: None,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Valeurs mises de côté, de la plus ancienne à la plus récente.
    pub fn set_aside(&self) -> &[Aside] {
        &self.set_aside
    }

    /// Met des valeurs de côté ; renvoie l'écriture à exécuter (lente).
    pub fn put_aside(&mut self, values: impl IntoIterator<Item = Aside>) -> Result<SaveJob> {
        self.set_aside.extend(values);
        self.save_job()
    }

    /// Oublie une valeur mise de côté ; renvoie l'écriture à exécuter (lente).
    pub fn drop_aside(&mut self, index: usize) -> Result<SaveJob> {
        if index < self.set_aside.len() {
            self.set_aside.remove(index);
        }
        self.save_job()
    }

    /// Serveur de synchronisation, s'il y en a un.
    pub fn sync_account(&self) -> Option<&SyncAccount> {
        self.sync.as_ref()
    }

    /// Retient ou oublie le serveur de synchronisation ; renvoie l'écriture à exécuter (lente).
    pub fn set_sync_account(&mut self, account: Option<SyncAccount>) -> Result<SaveJob> {
        self.sync = account;
        self.save_job()
    }

    /// Prend les secrets du résultat d'une synchronisation à la place de ceux d'ici, et range
    /// mes valeurs écartées dans la MÊME écriture : une coupure ne peut pas en perdre.
    pub fn adopt(
        &mut self,
        hosts: HashMap<u64, Zeroizing<String>>,
        actions: HashMap<u64, Zeroizing<String>>,
        ssh_keys: HashMap<u64, SshKey>,
        aside: impl IntoIterator<Item = Aside>,
    ) -> Result<SaveJob> {
        self.secrets = hosts;
        self.action_secrets = actions;
        self.ssh_keys = ssh_keys;
        self.set_aside.extend(aside);
        self.save_job()
    }

    /// Nombre de secrets (hôtes, actions et clés SSH), sans les valeurs mises de côté.
    pub fn len(&self) -> usize {
        self.secrets.len() + self.action_secrets.len() + self.ssh_keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Clé SSH rangée sous cet identifiant.
    pub fn ssh_key(&self, id: u64) -> Option<&SshKey> {
        self.ssh_keys.get(&id)
    }

    /// Clés SSH rangées, par nom.
    pub fn ssh_keys(&self) -> Vec<(u64, &SshKey)> {
        let mut keys: Vec<_> = self.ssh_keys.iter().map(|(&id, key)| (id, key)).collect();
        keys.sort_by(|(a_id, a), (b_id, b)| (&a.name, a_id).cmp(&(&b.name, b_id)));
        keys
    }

    /// Range une clé SSH ; renvoie l'écriture à exécuter (lente).
    pub fn set_ssh_key(&mut self, id: u64, key: SshKey) -> Result<SaveJob> {
        self.ssh_keys.insert(id, key);
        self.save_job()
    }

    /// Oublie une clé SSH ; renvoie l'écriture à exécuter (lente).
    pub fn remove_ssh_key(&mut self, id: u64) -> Result<SaveJob> {
        self.ssh_keys.remove(&id);
        self.save_job()
    }

    /// Secret d'une action à la connexion (copie qui s'efface à la destruction).
    pub fn action(&self, action_id: u64) -> Option<Zeroizing<String>> {
        self.action_secrets.get(&action_id).cloned()
    }

    /// Identifiants des actions qui ont un secret enregistré.
    pub fn action_ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self.action_secrets.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// Enregistre le secret d'une action ; renvoie l'écriture à exécuter (lente).
    pub fn set_action(&mut self, action_id: u64, secret: Zeroizing<String>) -> Result<SaveJob> {
        self.action_secrets.insert(action_id, secret);
        self.save_job()
    }

    /// Oublie le secret d'une action ; renvoie l'écriture à exécuter (lente).
    pub fn remove_action(&mut self, action_id: u64) -> Result<SaveJob> {
        self.action_secrets.remove(&action_id);
        self.save_job()
    }

    /// Copie dont les secrets d'hôtes et d'actions suivent leurs nouveaux identifiants
    /// (étape 40) ; rien n'est écrit. `keep_old` : les anciens restent aussi, pour écrire le
    /// coffre AVANT la liste d'hôtes sans qu'une coupure entre les deux perde un secret.
    pub fn renumbered(
        &self,
        hosts: &HashMap<u64, u64>,
        actions: &HashMap<u64, u64>,
        keep_old: bool,
    ) -> Self {
        let moved = |secrets: &HashMap<u64, Zeroizing<String>>, ids: &HashMap<u64, u64>| {
            let mut result = secrets.clone();
            for (old, &new) in ids {
                // Un reste rangé sous le nouvel identifiant ne doit pas répondre à sa place.
                result.remove(&new);
                if let Some(secret) = secrets.get(old) {
                    result.insert(new, secret.clone());
                }
                if !keep_old {
                    result.remove(old);
                }
            }
            result
        };
        Self {
            path: self.path.clone(),
            master: self.master.clone(),
            secrets: moved(&self.secrets, hosts),
            action_secrets: moved(&self.action_secrets, actions),
            ssh_keys: self.ssh_keys.clone(),
            set_aside: self.set_aside.clone(),
            sync: self.sync.clone(),
            work_factor: self.work_factor,
        }
    }

    /// Secret enregistré pour un hôte (copie qui s'efface à la destruction).
    pub fn get(&self, host_id: u64) -> Option<Zeroizing<String>> {
        self.secrets.get(&host_id).cloned()
    }

    /// Identifiants des hôtes qui ont un secret enregistré.
    pub fn host_ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self.secrets.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    pub fn contains(&self, host_id: u64) -> bool {
        self.secrets.contains_key(&host_id)
    }

    /// Enregistre un secret ; renvoie l'écriture à exécuter (lente).
    pub fn set(&mut self, host_id: u64, secret: Zeroizing<String>) -> Result<SaveJob> {
        self.secrets.insert(host_id, secret);
        self.save_job()
    }

    /// Oublie un secret ; renvoie l'écriture à exécuter (lente).
    pub fn remove(&mut self, host_id: u64) -> Result<SaveJob> {
        self.secrets.remove(&host_id);
        self.save_job()
    }

    /// Vérifie le mot de passe maître actuel (avant de le changer), sans relire le fichier.
    /// Comparaison en temps constant sur des longueurs égales.
    pub fn verify_master(&self, candidate: &str) -> bool {
        use age::secrecy::ExposeSecret;
        let (a, b) = (self.master.expose_secret().as_bytes(), candidate.as_bytes());
        a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
    }

    /// Change le mot de passe maître ; renvoie l'écriture à exécuter (lente).
    pub fn change_master(&mut self, master: SecretString) -> Result<SaveJob> {
        self.master = master;
        self.save_job()
    }

    /// Prépare l'écriture : contenu sérialisé (dans un tampon effaçable) et mot de passe
    /// maître, prêts à être chiffrés ailleurs.
    pub fn save_job(&self) -> Result<SaveJob> {
        let mut entries: Vec<Entry> = self
            .secrets
            .iter()
            .map(|(&host_id, secret)| Entry {
                host_id,
                secret: secret.as_str().to_owned(),
            })
            .collect();
        entries.sort_by_key(|e| e.host_id);
        let mut action_entries: Vec<ActionEntry> = self
            .action_secrets
            .iter()
            .map(|(&action_id, secret)| ActionEntry {
                action_id,
                secret: secret.as_str().to_owned(),
            })
            .collect();
        action_entries.sort_by_key(|e| e.action_id);
        let key_entries: Vec<KeyEntry> = self
            .ssh_keys()
            .into_iter()
            .map(|(id, key)| KeyEntry {
                id,
                name: key.name.clone(),
                public: key.public.clone(),
                private: key.private.as_str().to_owned(),
            })
            .collect();
        let aside_entries: Vec<AsideEntry> = self
            .set_aside
            .iter()
            .map(|aside| AsideEntry {
                kind: aside.kind.clone(),
                item: aside.item.clone(),
                name: aside.name.clone(),
                at: aside.at,
                value: aside.value.as_str().to_owned(),
            })
            .collect();
        let contents = Contents {
            version: if key_entries.is_empty() && aside_entries.is_empty() && self.sync.is_none() {
                FORMAT_VERSION
            } else {
                FORMAT_EXTENDED
            },
            secrets: entries,
            action_secrets: action_entries,
            ssh_keys: key_entries,
            set_aside: aside_entries,
            sync: self.sync.as_ref().map(|account| SyncEntry {
                url: account.url.clone(),
                token: account.token.as_str().to_owned(),
                code: account.code.as_str().to_owned(),
            }),
        };
        let plaintext = toml::to_string(&contents).map(Zeroizing::new);
        // Copies temporaires des secrets : effacées avant de rendre la main.
        for mut entry in contents.secrets {
            zeroize::Zeroize::zeroize(&mut entry.secret);
        }
        for mut entry in contents.action_secrets {
            zeroize::Zeroize::zeroize(&mut entry.secret);
        }
        for mut entry in contents.ssh_keys {
            zeroize::Zeroize::zeroize(&mut entry.private);
        }
        for mut entry in contents.set_aside {
            zeroize::Zeroize::zeroize(&mut entry.value);
        }
        if let Some(mut entry) = contents.sync {
            zeroize::Zeroize::zeroize(&mut entry.token);
            zeroize::Zeroize::zeroize(&mut entry.code);
        }
        Ok(SaveJob {
            path: self.path.clone(),
            master: self.master.clone(),
            plaintext: plaintext.map_err(|e| VaultError::Encrypt(e.to_string()))?,
            work_factor: self.work_factor,
        })
    }
}

/// Écriture chiffrée en attente (à exécuter hors du fil de l'interface).
pub struct SaveJob {
    path: PathBuf,
    master: SecretString,
    plaintext: Zeroizing<String>,
    work_factor: Option<u8>,
}

impl fmt::Debug for SaveJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaveJob")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl SaveJob {
    /// Chiffre et écrit le coffre de façon atomique (fichier temporaire puis renommage,
    /// droits 0600 sous Unix).
    pub fn write(self) -> Result<()> {
        let encrypted = encrypt(self.plaintext.as_bytes(), self.master, self.work_factor)?;
        write_private(&self.path, &encrypted)
    }
}

/// Chiffre `plaintext` avec un mot de passe (format age, comme le coffre) : fichier d'export
/// de l'étape 38. Opération lente (~1 s).
pub fn seal(plaintext: &[u8], password: SecretString) -> Result<Vec<u8>> {
    encrypt(plaintext, password, None)
}

fn encrypt(plaintext: &[u8], password: SecretString, work_factor: Option<u8>) -> Result<Vec<u8>> {
    let mut recipient = age::scrypt::Recipient::new(password);
    if let Some(log_n) = work_factor {
        recipient.set_work_factor(log_n);
    }
    let encryptor =
        age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            .map_err(|e| VaultError::Encrypt(e.to_string()))?;
    let mut encrypted = Vec::new();
    let mut writer = encryptor
        .wrap_output(&mut encrypted)
        .map_err(|e| VaultError::Encrypt(e.to_string()))?;
    writer
        .write_all(plaintext)
        .and_then(|()| writer.finish().map(|_| ()))
        .map_err(|e| VaultError::Encrypt(e.to_string()))?;
    Ok(encrypted)
}

/// Déchiffre un contenu fait par [`seal`] (ou un coffre) : lente. Un coût `scrypt`
/// au-dessus de [`MAX_WORK_FACTOR`] est refusé.
pub fn open(bytes: &[u8], password: SecretString) -> Result<Zeroizing<Vec<u8>>> {
    decrypt(bytes, password, MAX_WORK_FACTOR)
}

fn decrypt(
    bytes: &[u8],
    password: SecretString,
    max_work_factor: u8,
) -> Result<Zeroizing<Vec<u8>>> {
    let decryptor =
        age::Decryptor::new_buffered(bytes).map_err(|e| VaultError::Corrupted(e.to_string()))?;
    let mut identity = age::scrypt::Identity::new(password);
    identity.set_max_work_factor(max_work_factor);
    let mut reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(|e| match e {
            age::DecryptError::DecryptionFailed
            | age::DecryptError::KeyDecryptionFailed
            | age::DecryptError::NoMatchingKeys => VaultError::WrongPassword,
            // Jamais `to_string` ici : age y soustrait deux `u8` et déborde sur une machine rapide.
            age::DecryptError::ExcessiveWork { required, .. } => VaultError::TooCostly(required),
            other => VaultError::Corrupted(other.to_string()),
        })?;
    let mut plaintext = Zeroizing::new(Vec::new());
    reader
        .read_to_end(&mut plaintext)
        .map_err(|e| VaultError::Corrupted(e.to_string()))?;
    Ok(plaintext)
}

/// Écrit un fichier déjà chiffré de façon atomique (fichier temporaire à côté puis renommage,
/// droits 0600 sous Unix).
pub fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let io = |source| VaultError::Io {
        path: path.to_owned(),
        source,
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut file = open_private(&tmp).map_err(io)?;
    file.write_all(bytes).map_err(io)?;
    file.sync_all().map_err(io)?;
    std::fs::rename(&tmp, path).map_err(io)
}

fn open_private(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Coût `scrypt` réduit pour des tests rapides (jamais utilisé hors tests).
    const TEST_WORK_FACTOR: u8 = 10;

    /// La limite ne dépend pas de la vitesse de la machine, et l'erreur n'accuse pas le fichier.
    #[test]
    fn a_costly_file_is_refused_before_any_computation() {
        let password = || SecretString::from("mot-de-passe");
        let sealed = encrypt(b"x", password(), Some(TEST_WORK_FACTOR)).unwrap();
        assert_eq!(open(&sealed, password()).unwrap().as_slice(), b"x");
        // Coût annoncé dans l'en-tête : « -> scrypt <sel> 10 ».
        let end = sealed.windows(4).position(|w| w == b" 10\n").unwrap();
        for cost in [MAX_WORK_FACTOR + 1, 63] {
            let mut costly = sealed.clone();
            costly[end + 1..end + 3].copy_from_slice(cost.to_string().as_bytes());
            let error = open(&costly, password()).unwrap_err();
            assert!(
                matches!(error, VaultError::TooCostly(n) if n == cost),
                "{error}"
            );
        }
    }
    const MASTER: &str = "correct horse battery";

    fn temp_path() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "roselet-vault-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("vault.age");
        let _ = std::fs::remove_file(&path);
        path
    }

    fn master(s: &str) -> SecretString {
        SecretString::from(s.to_owned())
    }

    fn create(path: &Path) -> Vault {
        Vault::create_with(path.to_owned(), master(MASTER), Some(TEST_WORK_FACTOR)).unwrap()
    }

    fn secret(s: &str) -> Zeroizing<String> {
        Zeroizing::new(s.to_owned())
    }

    #[test]
    fn a_sealed_file_opens_only_with_its_password() {
        let sealed = encrypt(
            "contenu é".as_bytes(),
            master(MASTER),
            Some(TEST_WORK_FACTOR),
        );
        let sealed = sealed.unwrap();
        assert!(!sealed.windows(7).any(|w| w == b"contenu"));
        let opened = open(&sealed, master(MASTER)).unwrap();
        assert_eq!(&opened[..], "contenu é".as_bytes());
        assert!(matches!(
            open(&sealed, master("autre mot de passe")),
            Err(VaultError::WrongPassword)
        ));
        let mut changed = sealed.clone();
        *changed.last_mut().unwrap() ^= 1;
        assert!(matches!(
            open(&changed, master(MASTER)),
            Err(VaultError::Corrupted(_))
        ));
        assert!(matches!(
            open(b"pas un export", master(MASTER)),
            Err(VaultError::Corrupted(_))
        ));
    }

    #[test]
    fn create_unlock_round_trip() {
        let path = temp_path();
        let mut vault = create(&path);
        vault.set(1, secret("hunter2")).unwrap().write().unwrap();
        vault
            .set(7, secret("pass phrase é"))
            .unwrap()
            .write()
            .unwrap();

        let reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert_eq!(reopened.len(), 2);
        assert_eq!(
            reopened.get(1).as_deref().map(String::as_str),
            Some("hunter2")
        );
        assert_eq!(
            reopened.get(7).as_deref().map(String::as_str),
            Some("pass phrase é")
        );
        assert!(reopened.get(2).is_none());
    }

    #[test]
    fn action_secrets_are_kept_apart_from_host_secrets() {
        let path = temp_path();
        let mut vault = create(&path);
        vault.set(1, secret("hôte")).unwrap().write().unwrap();
        vault
            .set_action(1, secret("enable"))
            .unwrap()
            .write()
            .unwrap();
        let mut reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert_eq!(reopened.len(), 2);
        assert_eq!(reopened.get(1).as_deref().map(String::as_str), Some("hôte"));
        assert_eq!(
            reopened.action(1).as_deref().map(String::as_str),
            Some("enable")
        );
        assert_eq!(reopened.action_ids(), vec![1]);
        reopened.remove_action(1).unwrap().write().unwrap();
        let reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert!(reopened.action(1).is_none());
        assert_eq!(reopened.len(), 1);
    }

    #[test]
    fn an_old_vault_without_action_secrets_opens() {
        let path = temp_path();
        let old = Contents {
            version: FORMAT_VERSION,
            secrets: vec![Entry {
                host_id: 3,
                secret: "ancien".into(),
            }],
            action_secrets: Vec::new(),
            ssh_keys: Vec::new(),
            set_aside: Vec::new(),
            sync: None,
        };
        let text = toml::to_string(&old).unwrap();
        assert!(!text.contains("action"), "ancien format : {text}");
        let vault = Vault {
            path: path.clone(),
            master: master(MASTER),
            secrets: HashMap::new(),
            action_secrets: HashMap::new(),
            ssh_keys: HashMap::new(),
            set_aside: Vec::new(),
            sync: None,
            work_factor: Some(TEST_WORK_FACTOR),
        };
        let mut job = vault.save_job().unwrap();
        job.plaintext = Zeroizing::new(text);
        job.write().unwrap();
        let reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert_eq!(
            reopened.get(3).as_deref().map(String::as_str),
            Some("ancien")
        );
        assert!(reopened.action_ids().is_empty());
    }

    #[test]
    fn ssh_keys_raise_the_format_only_while_there_are_some() {
        let path = temp_path();
        let version = |job: &SaveJob| {
            let contents: Contents = toml::from_str(&job.plaintext).unwrap();
            contents.version
        };
        let mut vault = create(&path);
        let job = vault.set(1, secret("hôte")).unwrap();
        assert_eq!(version(&job), FORMAT_VERSION);
        let key = SshKey {
            name: "perso".into(),
            public: "ssh-ed25519 AAAA".into(),
            private: secret("ligne 1\nligne 2\n"),
        };
        assert!(!format!("{key:?}").contains("ligne"));
        let job = vault.set_ssh_key(9, key).unwrap();
        assert_eq!(version(&job), FORMAT_EXTENDED);
        job.write().unwrap();

        let mut reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert_eq!(reopened.len(), 2);
        assert!(!format!("{reopened:?}").contains("ligne"));
        let key = reopened.ssh_key(9).unwrap();
        assert_eq!(key.private.as_str(), "ligne 1\nligne 2\n");
        assert_eq!(reopened.ssh_keys()[0].1.name, "perso");
        let job = reopened.remove_ssh_key(9).unwrap();
        assert_eq!(version(&job), FORMAT_VERSION);
        assert!(!job.plaintext.contains("ssh_keys"));
        job.write().unwrap();
        let reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert!(reopened.ssh_key(9).is_none());
        assert_eq!(reopened.len(), 1);
    }

    #[test]
    fn values_set_aside_are_encrypted_and_kept_until_dropped() {
        let path = temp_path();
        let mut vault = create(&path);
        let aside = |value: &str| Aside {
            kind: "host-secret".into(),
            item: "7".into(),
            name: "web".into(),
            at: 5,
            value: secret(value),
        };
        let job = vault
            .put_aside([aside("écartée-1"), aside("écartée-2")])
            .unwrap();
        // Une ancienne version refuse le coffre au lieu de perdre ces valeurs.
        assert!(job.plaintext.starts_with("version = 2\n"));
        job.write().unwrap();
        assert!(!String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains("écartée"));

        let mut reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert!(reopened.is_empty(), "pas un secret utilisable");
        assert!(!format!("{:?}{reopened:?}", reopened.set_aside()).contains("écartée"));
        let renumbered = reopened.renumbered(&HashMap::new(), &HashMap::new(), false);
        assert_eq!(renumbered.set_aside().len(), 2);
        reopened.drop_aside(0).unwrap().write().unwrap();
        let mut reopened = Vault::unlock(&path, master(MASTER)).unwrap();
        assert_eq!(reopened.set_aside()[0].value.as_str(), "écartée-2");
        let job = reopened.drop_aside(0).unwrap();
        assert!(job.plaintext.starts_with("version = 1\n"));
    }

    #[test]
    fn a_newer_format_is_refused() {
        let path = temp_path();
        let mut job = create(&path).save_job().unwrap();
        job.plaintext = Zeroizing::new("version = 3\n".into());
        job.write().unwrap();
        assert!(matches!(
            Vault::unlock(&path, master(MASTER)),
            Err(VaultError::UnsupportedVersion(3))
        ));
    }

    #[test]
    fn remove_is_persisted() {
        let path = temp_path();
        let mut vault = create(&path);
        vault.set(1, secret("a")).unwrap().write().unwrap();
        vault.remove(1).unwrap().write().unwrap();
        assert!(Vault::unlock(&path, master(MASTER)).unwrap().is_empty());
    }

    #[test]
    fn wrong_password_is_rejected() {
        let path = temp_path();
        create(&path);
        let err = Vault::unlock(&path, master("mauvais mot de passe")).unwrap_err();
        assert!(matches!(err, VaultError::WrongPassword), "{err}");
    }

    #[test]
    fn file_is_unreadable_and_private() {
        let path = temp_path();
        let mut vault = create(&path);
        vault
            .set(42, secret("SuperSecretValue"))
            .unwrap()
            .write()
            .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"age-encryption.org/v1"));
        let text = String::from_utf8_lossy(&bytes);
        for leak in ["SuperSecretValue", "host_id", "secrets", MASTER] {
            assert!(!text.contains(leak), "« {leak} » lisible dans le fichier");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(!path.with_extension("age.tmp").exists());
    }

    #[test]
    fn tampering_is_detected() {
        let path = temp_path();
        let mut vault = create(&path);
        vault.set(1, secret("hunter2")).unwrap().write().unwrap();
        let original = std::fs::read(&path).unwrap();
        // Un octet modifié dans la charge chiffrée (fin du fichier) puis dans l'en-tête.
        for index in [original.len() - 5, 30] {
            let mut bytes = original.clone();
            bytes[index] ^= 0x01;
            std::fs::write(&path, &bytes).unwrap();
            assert!(
                Vault::unlock(&path, master(MASTER)).is_err(),
                "modification à l'octet {index} non détectée"
            );
        }
    }

    #[test]
    fn change_master_password() {
        let path = temp_path();
        let mut vault = create(&path);
        vault.set(1, secret("a")).unwrap().write().unwrap();
        vault
            .change_master(master("nouveau mot de passe maître"))
            .unwrap()
            .write()
            .unwrap();
        assert!(matches!(
            Vault::unlock(&path, master(MASTER)),
            Err(VaultError::WrongPassword)
        ));
        let vault = Vault::unlock(&path, master("nouveau mot de passe maître")).unwrap();
        assert_eq!(vault.get(1).as_deref().map(String::as_str), Some("a"));
    }

    #[test]
    fn create_refuses_to_overwrite_and_unlock_needs_a_file() {
        let path = temp_path();
        create(&path);
        assert!(matches!(
            Vault::create_with(path.clone(), master(MASTER), Some(TEST_WORK_FACTOR)),
            Err(VaultError::AlreadyExists(_))
        ));
        assert!(matches!(
            Vault::unlock(temp_path(), master(MASTER)),
            Err(VaultError::NotFound(_))
        ));
    }

    #[test]
    fn debug_never_prints_secrets() {
        let path = temp_path();
        let mut vault = create(&path);
        let job = vault.set(1, secret("hunter2")).unwrap();
        for text in [format!("{vault:?}"), format!("{job:?}")] {
            assert!(
                !text.contains("hunter2") && !text.contains(MASTER),
                "{text}"
            );
        }
    }

    #[test]
    fn verify_master_password() {
        let vault = create(&temp_path());
        assert!(vault.verify_master(MASTER));
        assert!(!vault.verify_master("autre chose"));
        assert!(!vault.verify_master(""));
        assert!(!vault.verify_master(&format!("{MASTER} ")));
    }

    #[test]
    fn the_sync_account_is_kept_until_forgotten() {
        let path = temp_path();
        let mut vault = create(&path);
        let code = SyncCode::random();
        let account = SyncAccount {
            url: "https://nas".into(),
            token: secret("roselet_jeton"),
            code: code.clone(),
        };
        assert!(!format!("{account:?}").contains("jeton"));
        let job = vault.set_sync_account(Some(account));
        job.unwrap().write().unwrap();

        let mut vault = Vault::unlock(&path, master(MASTER)).unwrap();
        let found = vault.sync_account().unwrap();
        assert_eq!(
            (found.url.as_str(), found.token.as_str()),
            ("https://nas", "roselet_jeton")
        );
        assert!(found.code == code);
        let copy = vault.renumbered(&HashMap::new(), &HashMap::new(), false);
        assert!(copy.sync_account().is_some());

        // Résultat d'une synchronisation : les secrets sont remplacés, le compte et mes valeurs
        // écartées restent.
        let _ = vault.set(1, secret("ancien")).unwrap();
        let aside = Aside {
            kind: "host-secret".into(),
            item: "1".into(),
            name: "web".into(),
            at: 0,
            value: secret("ancien"),
        };
        let hosts = HashMap::from([(2, secret("b"))]);
        let job = vault.adopt(hosts, HashMap::new(), HashMap::new(), [aside]);
        job.unwrap().write().unwrap();
        let mut vault = Vault::unlock(&path, master(MASTER)).unwrap();
        assert_eq!(vault.host_ids(), [2]);
        assert_eq!(vault.set_aside().len(), 1);
        assert!(vault.sync_account().is_some());

        let job = vault.set_sync_account(None);
        job.unwrap().write().unwrap();
        let vault = Vault::unlock(&path, master(MASTER)).unwrap();
        assert!(vault.sync_account().is_none());
    }

    #[test]
    fn master_password_rules() {
        assert_eq!(check_master("court", "court"), Err(MasterProblem::TooShort));
        assert_eq!(
            check_master("assez long mot", "autre chose"),
            Err(MasterProblem::Mismatch)
        );
        assert!(check_master("assez long mot", "assez long mot").is_ok());
    }
}
