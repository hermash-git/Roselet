//! Réglages › Import et export (étape 38) : un fichier `.roselet` chiffré par un mot de passe,
//! pour retrouver ses hôtes, snippets, clés de serveur approuvées et réglages sur une autre
//! machine.
//!
//! Les secrets du trousseau ne partent que si on le demande ET qu'on retape le mot de passe
//! maître : sinon une app laissée ouverte les livrerait tous. À l'import, rien n'est écrit
//! avant l'aperçu, et rien n'est jamais supprimé. Tout ce que la page garde (mots de passe,
//! fichier ouvert) disparaît au verrouillage et quand on change de section ; aller ouvrir le
//! trousseau garde l'aperçu en cours.

use std::path::{Path, PathBuf};

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Task};
use roselet_core::{
    Conflict, Counts, HostAuth, HostData, HostStore, KnownHosts, KnownKey, MergeReport, PublicKey,
    Zeroizing,
};
use roselet_vault::{MIN_MASTER_LEN, SshKey, Vault, VaultError, check_master};
use serde::{Deserialize, Serialize};

use crate::app::{App, Message};
use crate::locking::{Handoff, VaultState, blocking, master};
use crate::settings::Settings;
use crate::settings_view::SettingsMsg;
use crate::{errors, t, ui};

/// Extension des fichiers d'export.
pub const EXTENSION: &str = "roselet";
/// Version du contenu ; un fichier plus récent est refusé au lieu d'être lu à moitié. La 2
/// (étape 44) ajoute les hôtes dont le secret est dans un coffre Bitwarden.
pub(crate) const FORMAT: u32 = 2;
/// Taille maximale d'un fichier à importer.
const MAX_FILE: u64 = 16 * 1024 * 1024;

/// Version la plus ancienne qui sait lire cette liste : les Roselet d'avant continuent de
/// lire les fichiers et la synchronisation tant qu'aucun hôte n'utilise Bitwarden.
pub(crate) fn needed_format(list: &HostData) -> u32 {
    let bitwarden = |auth: &HostAuth| matches!(auth, HostAuth::Bitwarden(_));
    if auths(list).any(bitwarden) { 2 } else { 1 }
}

/// Méthodes d'authentification de la liste, dossiers compris.
fn auths(list: &HostData) -> impl Iterator<Item = &HostAuth> {
    let folders = list.folders.iter().filter_map(|f| f.auth.as_ref());
    list.hosts.iter().map(|h| &h.auth).chain(folders)
}

/// Contenu du fichier, en clair (en mémoire seulement). Pas de `Debug` : il porte des secrets.
#[derive(Clone, Serialize, Deserialize)]
pub struct Bundle {
    pub(crate) format: u32,
    /// Version de Roselet qui a fait l'export (pour information).
    #[serde(default)]
    pub(crate) app: String,
    /// Date de l'export (secondes Unix).
    #[serde(default)]
    pub(crate) exported_at: u64,
    /// Numéro donné par le serveur, répété DANS le contenu chiffré (étape 42) : il ne peut pas
    /// faire passer une ancienne version pour une nouvelle. 0 dans un fichier d'export.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) sync_version: u64,
    #[serde(default)]
    pub(crate) settings: Settings,
    #[serde(default)]
    pub(crate) list: HostData,
    #[serde(default, rename = "server_key", skip_serializing_if = "Vec::is_empty")]
    pub(crate) server_keys: Vec<ServerKey>,
    #[serde(default, rename = "host_secret", skip_serializing_if = "Vec::is_empty")]
    pub(crate) host_secrets: Vec<SecretEntry>,
    #[serde(
        default,
        rename = "action_secret",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub(crate) action_secrets: Vec<SecretEntry>,
    #[serde(default, rename = "ssh_key", skip_serializing_if = "Vec::is_empty")]
    pub(crate) ssh_keys: Vec<KeyEntry>,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// Clé SSH du trousseau. La clé publique est recalculée à l'arrivée : celle d'un fichier
/// piégé pourrait être une autre, que l'utilisateur recopierait sur ses serveurs.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct KeyEntry {
    pub(crate) id: u64,
    pub(crate) name: String,
    #[serde(with = "secret_text")]
    pub(crate) private: Zeroizing<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ServerKey {
    pub(crate) address: String,
    pub(crate) port: u16,
    pub(crate) key: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct SecretEntry {
    pub(crate) id: u64,
    #[serde(with = "secret_text")]
    pub(crate) secret: Zeroizing<String>,
}

mod secret_text {
    use roselet_core::Zeroizing;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &Zeroizing<String>, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(value)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Zeroizing<String>, D::Error> {
        String::deserialize(d).map(Zeroizing::new)
    }
}

/// Pourquoi un fichier déchiffré n'est pas utilisable.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BundleProblem {
    /// Fait par une version plus récente de Roselet.
    Newer,
    Invalid(String),
}

impl Bundle {
    /// Réunit ce qui part d'ici. `vault` : trousseau ouvert, ou `None` pour un contenu SANS
    /// secrets (jamais pour synchroniser : ils paraîtraient supprimés).
    pub(crate) fn gather(
        store: &HostStore,
        vault: Option<&Vault>,
        settings: &Settings,
        known: Option<&KnownHosts>,
    ) -> Result<Self, String> {
        let mut server_keys = Vec::new();
        if let Some(known) = known {
            for known in known.entries().map_err(|e| errors::core(&e))? {
                server_keys.push(ServerKey {
                    address: known.address,
                    port: known.port,
                    key: known.key.to_openssh().map_err(|e| e.to_string())?,
                });
            }
        }
        let (mut host_secrets, mut action_secrets) = (Vec::new(), Vec::new());
        let mut ssh_keys = Vec::new();
        if let Some(vault) = vault {
            let entry = |id, secret: Option<_>| {
                Some(SecretEntry {
                    id,
                    secret: secret?,
                })
            };
            // Seulement les secrets d'éléments qui partent aussi.
            let mut hosts = vault.host_ids();
            hosts.retain(|&id| store.raw(id).is_some());
            host_secrets = hosts
                .into_iter()
                .filter_map(|id| entry(id, vault.get(id)))
                .collect();
            let alive = store.secret_ids();
            let mut actions = vault.action_ids();
            actions.retain(|id| alive.contains(id));
            action_secrets = actions
                .into_iter()
                .filter_map(|id| entry(id, vault.action(id)))
                .collect();
            ssh_keys = vault
                .ssh_keys()
                .into_iter()
                .map(|(id, key)| KeyEntry {
                    id,
                    name: key.name.clone(),
                    private: key.private.clone(),
                })
                .collect();
        }
        let list = store.export();
        Ok(Bundle {
            format: needed_format(&list),
            app: env!("CARGO_PKG_VERSION").to_owned(),
            exported_at: u64::try_from(jiff::Timestamp::now().as_second()).unwrap_or_default(),
            sync_version: 0,
            settings: settings.portable(),
            list,
            server_keys,
            host_secrets,
            action_secrets,
            ssh_keys,
        })
    }

    pub(crate) fn to_text(&self) -> Result<Zeroizing<String>, String> {
        toml::to_string(self)
            .map(Zeroizing::new)
            .map_err(|e| e.to_string())
    }

    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, BundleProblem> {
        #[derive(Deserialize)]
        struct Header {
            format: u32,
        }
        // Seulement la position : le message de l'erreur cite la valeur fautive, qui pourrait
        // être un secret.
        let invalid = |e: toml::de::Error| {
            BundleProblem::Invalid(format!("TOML @{}", e.span().map_or(0, |span| span.start)))
        };
        let text = std::str::from_utf8(bytes).map_err(|e| BundleProblem::Invalid(e.to_string()))?;
        let header: Header = toml::from_str(text).map_err(invalid)?;
        if header.format > FORMAT {
            return Err(BundleProblem::Newer);
        }
        toml::from_str(text).map_err(invalid)
    }

    fn secrets(&self) -> usize {
        self.host_secrets.len() + self.action_secrets.len() + self.ssh_keys.len()
    }

    /// Hôtes et dossiers dont la clé SSH n'est ni dans le fichier ni dans `vault`.
    fn missing_keys(&self, vault: Option<&roselet_vault::Vault>) -> usize {
        self.auths()
            .filter(|auth| match auth {
                HostAuth::StoredKey { id } => {
                    !self.ssh_keys.iter().any(|k| k.id == *id)
                        && vault.is_none_or(|v| v.ssh_key(*id).is_none())
                }
                _ => false,
            })
            .count()
    }

    pub(crate) fn auths(&self) -> impl Iterator<Item = &HostAuth> {
        auths(&self.list)
    }

    /// Hôtes et dossiers qui se connectent avec un fichier de clé, jamais exporté.
    fn key_files(&self) -> usize {
        self.auths()
            .filter(|auth| matches!(auth, HostAuth::Key { .. }))
            .count()
    }

    /// Clés lisibles ; une ligne abîmée est ignorée (l'hôte sera confirmé à la connexion).
    pub(crate) fn known_keys(&self) -> Vec<KnownKey> {
        self.server_keys
            .iter()
            .filter_map(|k| {
                Some(KnownKey {
                    address: k.address.clone(),
                    port: k.port,
                    key: PublicKey::from_openssh(&k.key).ok()?,
                })
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub enum TransferMsg {
    ExportPassword(String),
    ExportConfirm(String),
    ExportSecrets(bool),
    ExportMaster(String),
    Export,
    ExportTo(Option<PathBuf>),
    Exported(Result<PathBuf, String>),
    Choose,
    Chosen(Option<PathBuf>),
    ImportPassword(String),
    Open,
    Opened(PathBuf, Result<Handoff<Bundle>, String>),
    Resolve(Conflict),
    ImportSettings(bool),
    Apply,
    Cancel,
}

impl From<TransferMsg> for Message {
    fn from(message: TransferMsg) -> Self {
        Message::Settings(SettingsMsg::Transfer(message))
    }
}

/// État de la section. `Default` = rien de saisi, rien d'ouvert.
#[derive(Default)]
pub struct TransferPage {
    password: Zeroizing<String>,
    confirm: Zeroizing<String>,
    with_secrets: bool,
    master: Zeroizing<String>,
    exporting: bool,
    export_message: Option<(String, bool)>,
    import: Option<Import>,
    import_message: Option<(String, bool)>,
}

impl TransferPage {
    /// Saisie ou travail en cours, que changer de section effacerait.
    pub(crate) fn in_progress(&self) -> bool {
        let typed = [&self.password, &self.confirm, &self.master];
        typed.iter().any(|t| !t.is_empty()) || self.exporting || self.import.is_some()
    }
}

struct Import {
    path: PathBuf,
    password: Zeroizing<String>,
    busy: bool,
    preview: Option<Preview>,
}

struct Preview {
    bundle: Bundle,
    conflict: Conflict,
    settings: bool,
    report: MergeReport,
}

impl TransferPage {
    /// Un aperçu attend une réponse.
    pub(crate) fn has_preview(&self) -> bool {
        self.import.as_ref().is_some_and(|i| i.preview.is_some())
    }
}

/// Ajoute l'extension si le dialogue ne l'a pas fait, sauf si cela viserait un autre fichier
/// existant (l'utilisateur n'a pas confirmé son remplacement).
fn with_extension(path: PathBuf) -> PathBuf {
    let named = path.with_extension(EXTENSION);
    if path.extension().is_none() && !named.exists() {
        named
    } else {
        path
    }
}

/// Lit et déchiffre un fichier d'export (lent).
fn read_bundle(path: &Path, password: Zeroizing<String>) -> Result<Bundle, String> {
    use std::io::Read;
    let file = path.display().to_string();
    let io = |e: std::io::Error| {
        t!(
            "transfer-unreadable",
            file = file.as_str(),
            error = e.to_string()
        )
    };
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(io)?
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(t!("transfer-too-big", size = MAX_FILE / 1024 / 1024));
    }
    let plain = roselet_vault::open(&bytes, master(&password)).map_err(|e| match e {
        VaultError::WrongPassword => t!("transfer-wrong-password"),
        VaultError::TooCostly(_) => errors::vault(&e),
        other => t!("transfer-damaged", error = other.to_string()),
    })?;
    Bundle::parse(&plain).map_err(|problem| match problem {
        BundleProblem::Newer => t!("transfer-newer"),
        BundleProblem::Invalid(error) => t!("transfer-damaged", error = error),
    })
}

impl App {
    fn transfer_page(&mut self) -> Option<&mut TransferPage> {
        self.settings_page.as_mut().map(|p| &mut p.transfer)
    }

    pub(crate) fn transfer_update(&mut self, message: TransferMsg) -> Task<Message> {
        let Some(page) = self.transfer_page() else {
            return Task::none();
        };
        match message {
            TransferMsg::ExportPassword(v) => page.password = Zeroizing::new(v),
            TransferMsg::ExportConfirm(v) => page.confirm = Zeroizing::new(v),
            TransferMsg::ExportSecrets(on) => {
                page.with_secrets = on;
                page.master = Zeroizing::default();
            }
            TransferMsg::ExportMaster(v) => page.master = Zeroizing::new(v),
            TransferMsg::Export => return self.ask_export_file(),
            TransferMsg::ExportTo(Some(path)) => return self.export_to(with_extension(path)),
            TransferMsg::ExportTo(None) => page.exporting = false,
            TransferMsg::Exported(result) => {
                // Section quittée entre-temps : le résultat passe par le bandeau.
                let shown = std::mem::take(&mut page.exporting);
                let message = match result {
                    Ok(path) => (
                        t!("transfer-exported", file = path.display().to_string()),
                        false,
                    ),
                    Err(error) => (error, true),
                };
                if shown {
                    page.export_message = Some(message);
                } else {
                    self.notice = Some(message);
                }
            }
            TransferMsg::Choose => {
                let title = t!("transfer-choose");
                let kind = t!("transfer-file-kind");
                return Task::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_title(title)
                            .add_filter(kind, &[EXTENSION])
                            .pick_file()
                            .await
                            .map(|file| file.path().to_owned())
                    },
                    |path| TransferMsg::Chosen(path).into(),
                );
            }
            TransferMsg::Chosen(Some(path)) => {
                page.import_message = None;
                page.import = Some(Import {
                    path,
                    password: Zeroizing::default(),
                    busy: false,
                    preview: None,
                });
                return iced::widget::operation::focus(IMPORT_INPUT);
            }
            TransferMsg::Chosen(None) => {}
            TransferMsg::ImportPassword(v) => {
                if let Some(import) = &mut page.import {
                    import.password = Zeroizing::new(v);
                }
            }
            TransferMsg::Open => {
                let Some(import) = &mut page.import else {
                    return Task::none();
                };
                if import.busy || import.password.is_empty() {
                    return Task::none();
                }
                import.busy = true;
                page.import_message = None;
                let (path, password) = (import.path.clone(), import.password.clone());
                return Task::perform(
                    async move {
                        let file = path.clone();
                        let result = tokio::task::spawn_blocking(move || {
                            read_bundle(&file, password).map(Handoff::new)
                        })
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()));
                        (path, result)
                    },
                    |(path, result)| TransferMsg::Opened(path, result).into(),
                );
            }
            TransferMsg::Opened(path, result) => self.opened(&path, result),
            TransferMsg::Resolve(conflict) => {
                let Ok(store) = &self.store else {
                    return Task::none();
                };
                let mut store = store.clone();
                if let Some(preview) = self.preview_mut() {
                    preview.conflict = conflict;
                    preview.report = store.merge(preview.bundle.list.clone(), conflict);
                }
            }
            TransferMsg::ImportSettings(on) => {
                if let Some(preview) = self.preview_mut() {
                    preview.settings = on;
                }
            }
            TransferMsg::Apply => return self.apply_import(),
            TransferMsg::Cancel => page.import = None,
        }
        Task::none()
    }

    fn preview_mut(&mut self) -> Option<&mut Preview> {
        self.transfer_page()?.import.as_mut()?.preview.as_mut()
    }

    /// Vérifie la saisie, puis demande où écrire. Rien n'est encore réuni ni déchiffré.
    fn ask_export_file(&mut self) -> Task<Message> {
        let checked = self.check_export();
        let Some(page) = self.transfer_page() else {
            return Task::none();
        };
        if page.exporting {
            return Task::none();
        }
        if let Err(error) = checked {
            page.export_message = Some((error, true));
            return Task::none();
        }
        page.exporting = true;
        page.export_message = None;
        let title = t!("transfer-export");
        let kind = t!("transfer-file-kind");
        let name = format!("roselet-{}.{EXTENSION}", jiff::ZonedDateTime::now().date());
        Task::perform(
            async move {
                rfd::AsyncFileDialog::new()
                    .set_title(title)
                    .set_file_name(name)
                    .add_filter(kind, &[EXTENSION])
                    .save_file()
                    .await
                    .map(|file| file.path().to_owned())
            },
            |path| TransferMsg::ExportTo(path).into(),
        )
    }

    fn check_export(&self) -> Result<(), String> {
        self.store.as_ref().map_err(Clone::clone)?;
        let Some(page) = self.settings_page.as_ref().map(|p| &p.transfer) else {
            return Err(String::new());
        };
        check_master(&page.password, &page.confirm).map_err(errors::master)?;
        if page.with_secrets {
            let vault = self
                .vault
                .vault()
                .ok_or_else(|| t!("transfer-secrets-closed"))?;
            if !vault.verify_master(&page.master) {
                return Err(t!("settings-master-wrong"));
            }
        }
        Ok(())
    }

    /// Fichier choisi. La saisie est revérifiée : l'app a pu se verrouiller pendant le
    /// dialogue, et la page est alors vide.
    fn export_to(&mut self, path: PathBuf) -> Task<Message> {
        let text = self.check_export().and_then(|()| {
            let with_secrets = self
                .settings_page
                .as_ref()
                .is_some_and(|p| p.transfer.with_secrets);
            self.bundle(with_secrets)?.to_text()
        });
        let Some(page) = self.transfer_page() else {
            return Task::none();
        };
        let text = match text {
            Ok(text) => text,
            Err(error) => {
                page.exporting = false;
                page.export_message = Some((error, true));
                return Task::none();
            }
        };
        let password = master(&page.password);
        page.exporting = true;
        page.password = Zeroizing::default();
        page.confirm = Zeroizing::default();
        page.master = Zeroizing::default();
        page.with_secrets = false;
        Task::perform(
            blocking(move || {
                let sealed = roselet_vault::seal(text.as_bytes(), password)?;
                roselet_vault::write_private(&path, &sealed)?;
                Ok(path)
            }),
            |result| TransferMsg::Exported(result).into(),
        )
    }

    fn bundle(&self, with_secrets: bool) -> Result<Bundle, String> {
        let store = self.store.as_ref().map_err(Clone::clone)?;
        let vault = self.vault.vault().filter(|_| with_secrets);
        let known = self.paths.as_ref().map(|p| p.known_hosts());
        Bundle::gather(store, vault, &self.settings, known.as_ref())
    }
    fn opened(&mut self, path: &Path, result: Result<Handoff<Bundle>, String>) {
        let store = self.store.clone();
        let Some(page) = self.transfer_page() else {
            return;
        };
        // Réponse d'une ouverture abandonnée (annulée, verrouillée, autre fichier) : jetée.
        let Some(import) = page.import.as_mut().filter(|i| i.busy && i.path == path) else {
            return;
        };
        import.busy = false;
        import.password = Zeroizing::default();
        let opened = result.and_then(|handoff| {
            let mut store = store?;
            let bundle = handoff.take().ok_or_else(String::new)?;
            let conflict = Conflict::default();
            Ok(Preview {
                // Machine neuve : les réglages du fichier sont sûrement voulus.
                settings: store.hosts().is_empty(),
                report: store.merge(bundle.list.clone(), conflict),
                conflict,
                bundle,
            })
        });
        match opened {
            Ok(preview) => import.preview = Some(preview),
            Err(error) => page.import_message = Some((error, true)),
        }
    }

    /// Écrit l'import : copie de la liste d'avant, liste fusionnée, clés de serveur, secrets
    /// (trousseau ouvert), réglages.
    fn apply_import(&mut self) -> Task<Message> {
        if self.preview_mut().is_none() {
            return Task::none();
        }
        let Some(Preview {
            bundle,
            conflict,
            settings,
            ..
        }) = self
            .transfer_page()
            .and_then(|p| p.import.take())
            .and_then(|i| i.preview)
        else {
            return Task::none();
        };
        let known_keys = bundle.known_keys();
        let (report, backup) = match self.merge_list(&bundle, conflict) {
            Ok(done) => done,
            Err(error) => {
                if let Some(page) = self.transfer_page() {
                    page.import_message = Some((error, true));
                }
                return Task::none();
            }
        };
        // Avant les messages : ils sont écrits dans la langue importée.
        let mut tasks = Vec::new();
        if settings {
            tasks.push(self.apply_settings(bundle.settings));
        } else {
            self.refresh_highlights();
        }
        self.resize_tabs();
        let mut lines = vec![t!(
            "transfer-imported",
            hosts = report.hosts.added + report.folders.added + report.snippets.added
        )];
        let replaced =
            report.hosts.different + report.folders.different + report.snippets.different;
        if conflict == Conflict::TakeTheirs && replaced > 0 {
            lines.push(t!("transfer-replaced", count = replaced));
        }
        if let Some(backup) = backup {
            lines.push(t!("transfer-backup", file = backup.display().to_string()));
        }
        let mut failed = false;
        let known = self.paths.as_ref().map(|p| p.known_hosts());
        if let Some(known) = known
            && let Err(e) = known.merge(&known_keys)
        {
            failed = true;
            lines.push(errors::core(&e));
        }
        let secrets = self
            .import_secrets(bundle.host_secrets, bundle.action_secrets, &report)
            .and_then(|count| Ok(count + self.import_keys(bundle.ssh_keys)?));
        match secrets {
            Ok(0) => {}
            Ok(count) => {
                lines.push(t!("transfer-imported-secrets", count = count));
                tasks.push(self.request_vault_save());
            }
            Err(error) => {
                failed = true;
                lines.push(error);
            }
        }
        if let Some(page) = self.transfer_page() {
            page.import_message = Some((lines.join("\n"), failed));
        }
        Task::batch(tasks)
    }

    /// Fusionne la liste sur le disque et en mémoire ; en cas d'échec rien ne change.
    fn merge_list(
        &mut self,
        bundle: &Bundle,
        conflict: Conflict,
    ) -> Result<(MergeReport, Option<PathBuf>), String> {
        let before = self.store.clone()?;
        let mut merged = before.clone();
        let report = merged.merge(bundle.list.clone(), conflict);
        let backup = crate::sync::backup(before.path())
            .map_err(|e| t!("transfer-backup-failed", error = e.to_string()))?;
        self.store = Ok(merged);
        if let Err(error) = self.save_store() {
            self.store = Ok(before);
            return Err(error);
        }
        Ok((report, backup))
    }

    /// Range les secrets du fichier sous les identifiants d'ici. Trousseau fermé : aucun (un
    /// nouvel import du même fichier, trousseau ouvert, les ajoutera). Renvoie leur nombre.
    fn import_secrets(
        &mut self,
        hosts: Vec<SecretEntry>,
        actions: Vec<SecretEntry>,
        report: &MergeReport,
    ) -> Result<usize, String> {
        let VaultState::Unlocked(vault) = &mut self.vault else {
            return Ok(0);
        };
        let mut count = 0;
        for entry in hosts {
            let Some(place) = report.host_ids.get(&entry.id) else {
                continue;
            };
            if place.overwrite || !vault.contains(place.id) {
                let _ = vault
                    .set(place.id, entry.secret)
                    .map_err(|e| errors::vault(&e))?;
                self.remembered.remove(&place.id);
                count += 1;
            }
        }
        for entry in actions {
            let Some(place) = report.secret_ids.get(&entry.id) else {
                continue;
            };
            if place.overwrite || vault.action(place.id).is_none() {
                let _ = vault
                    .set_action(place.id, entry.secret)
                    .map_err(|e| errors::vault(&e))?;
                self.remembered_actions.remove(&place.id);
                count += 1;
            }
        }
        Ok(count)
    }

    /// Ajoute les clés SSH du fichier sous leur identifiant, tiré au hasard : déjà là = la même
    /// clé, gardée telle quelle. Une clé illisible est ignorée. Renvoie leur nombre.
    fn import_keys(&mut self, keys: Vec<KeyEntry>) -> Result<usize, String> {
        let VaultState::Unlocked(vault) = &mut self.vault else {
            return Ok(0);
        };
        let mut count = 0;
        for entry in keys {
            if vault.ssh_key(entry.id).is_some() {
                continue;
            }
            let Ok(key) = roselet_core::read_stored_key(&entry.private) else {
                continue;
            };
            let key = SshKey {
                name: entry.name.chars().take(crate::ssh_keys::MAX_NAME).collect(),
                public: key.public,
                private: key.private,
            };
            let _ = vault
                .set_ssh_key(entry.id, key)
                .map_err(|e| errors::vault(&e))?;
            count += 1;
        }
        Ok(count)
    }

    /// Réglages du fichier, sauf ceux propres à cette machine, appliqués sans redémarrer.
    pub(crate) fn apply_settings(&mut self, imported: Settings) -> Task<Message> {
        self.settings = imported.keeping_local(&self.settings);
        crate::i18n::set(self.settings.language.resolve());
        self.auto_lock_after = crate::locking::auto_lock_after(self.settings.auto_lock());
        self.set_cursor(self.settings.cursor);
        // Enregistre aussi, et recalcule le surlignage.
        self.set_theme(self.settings.theme);
        self.measure_font(
            self.settings.terminal_font.clone(),
            self.settings.terminal_font_size,
        )
    }

    pub(crate) fn transfer_section<'a>(&'a self, page: &'a TransferPage) -> Element<'a, Message> {
        let t = &self.theme;
        column![
            self.heading(t!("transfer-export-title"), t!("transfer-export-hint")),
            self.export_view(page),
            Space::new().height(t.spacing.x(2.0)),
            self.heading(t!("transfer-import-title"), t!("transfer-import-hint")),
            self.import_view(page),
        ]
        .spacing(t.spacing.x(1.5))
        .into()
    }

    fn transfer_message<'a>(&self, message: &'a Option<(String, bool)>) -> Element<'a, Message> {
        let c = self.theme.colors;
        match message {
            Some((message, true)) => ui::danger_box(&self.theme, message.as_str()),
            Some((message, false)) => text(message.as_str())
                .size(self.theme.text.md)
                .color(c.text)
                .into(),
            None => Space::new().into(),
        }
    }

    fn switch_row<'a>(
        &self,
        on: bool,
        label: String,
        message: fn(bool) -> TransferMsg,
    ) -> Element<'a, Message> {
        let t = &self.theme;
        row![
            ui::switch(t, on, move |on| message(on).into()),
            text(label).size(t.text.base).color(t.colors.text),
        ]
        .spacing(t.spacing.x(1.5))
        .align_y(Alignment::Center)
        .into()
    }

    fn export_view<'a>(&'a self, page: &'a TransferPage) -> Element<'a, Message> {
        let t = &self.theme;
        let submit: Message = TransferMsg::Export.into();
        let mut col = column![
            ui::secret_field(
                t,
                &t!("transfer-password", min = MIN_MASTER_LEN),
                &page.password,
                "transfer-password",
                |v| TransferMsg::ExportPassword(v).into(),
                submit.clone(),
            ),
            ui::secret_field(
                t,
                &t!("settings-master-confirm"),
                &page.confirm,
                "transfer-confirm",
                |v| TransferMsg::ExportConfirm(v).into(),
                submit.clone(),
            ),
        ]
        .spacing(t.spacing.x(1.0))
        .max_width(480);
        if matches!(self.vault, VaultState::Unlocked(_)) {
            col = col.push(self.switch_row(
                page.with_secrets,
                t!("transfer-with-secrets"),
                TransferMsg::ExportSecrets,
            ));
            if page.with_secrets {
                col = col
                    .push(ui::warning_box(t, t!("transfer-secrets-warning")))
                    .push(ui::secret_field(
                        t,
                        &t!("settings-master-current"),
                        &page.master,
                        "transfer-master",
                        |v| TransferMsg::ExportMaster(v).into(),
                        submit.clone(),
                    ));
            }
        } else {
            col = col.push(ui::caption(t, t!("transfer-secrets-closed")));
        }
        let label = if page.exporting {
            t!("transfer-exporting")
        } else {
            t!("transfer-export")
        };
        col.push(ui::primary_button(
            t,
            label,
            (!page.exporting).then_some(submit),
        ))
        .push(self.transfer_message(&page.export_message))
        .into()
    }

    fn import_view<'a>(&'a self, page: &'a TransferPage) -> Element<'a, Message> {
        let t = &self.theme;
        let mut col = column![].spacing(t.spacing.x(1.25)).max_width(560);
        match &page.import {
            None => {
                col = col.push(ui::secondary_button(
                    t,
                    t!("transfer-choose"),
                    Some(TransferMsg::Choose.into()),
                ));
            }
            Some(import) => {
                col = col.push(self.label(import.path.display().to_string()));
                col = match &import.preview {
                    Some(preview) => col.push(self.preview_view(preview)),
                    None => {
                        let submit: Message = TransferMsg::Open.into();
                        let label = if import.busy {
                            t!("transfer-opening")
                        } else {
                            t!("transfer-open")
                        };
                        col.push(ui::secret_field(
                            t,
                            &t!("transfer-file-password"),
                            &import.password,
                            IMPORT_INPUT,
                            |v| TransferMsg::ImportPassword(v).into(),
                            submit.clone(),
                        ))
                        .push(self.import_buttons(label, (!import.busy).then_some(submit)))
                    }
                };
            }
        }
        col.push(self.transfer_message(&page.import_message)).into()
    }

    fn import_buttons<'a>(&self, label: String, action: Option<Message>) -> Element<'a, Message> {
        let t = &self.theme;
        row![
            ui::primary_button(t, label, action),
            ui::ghost_button(t, t!("common-cancel"), Some(TransferMsg::Cancel.into())),
        ]
        .spacing(t.spacing.x(1.0))
        .into()
    }

    /// Ce que l'import va faire, avant toute écriture.
    fn preview_view<'a>(&'a self, preview: &'a Preview) -> Element<'a, Message> {
        let t = &self.theme;
        let (bundle, report) = (&preview.bundle, &preview.report);
        let line = |label: String, value: String| {
            row![
                container(self.label(label)).width(190),
                text(value).size(t.text.md).color(t.colors.text),
            ]
            .spacing(t.spacing.x(1.0))
        };
        let counts = |c: Counts| {
            t!(
                "transfer-counts",
                added = c.added,
                same = c.same,
                different = c.different
            )
        };
        let mut list = column![
            line(t!("transfer-hosts"), counts(report.hosts)),
            line(t!("transfer-folders"), counts(report.folders)),
            line(t!("transfer-snippets"), counts(report.snippets)),
            line(
                t!("transfer-server-keys"),
                bundle.server_keys.len().to_string()
            ),
        ]
        .spacing(t.spacing.x(0.75));
        if bundle.secrets() > 0 {
            list = list.push(line(t!("transfer-secrets"), bundle.secrets().to_string()));
        }
        let mut col = column![list].spacing(t.spacing.x(1.5));
        if report.hosts.different + report.folders.different + report.snippets.different > 0 {
            let options = [
                (Conflict::KeepMine, t!("transfer-keep-mine")),
                (Conflict::TakeTheirs, t!("transfer-take-theirs")),
            ];
            col = col
                .push(self.label(t!("transfer-conflict")))
                .push(ui::segmented(t, &options, preview.conflict, |c| {
                    TransferMsg::Resolve(c).into()
                }));
        }
        col = col.push(self.switch_row(
            preview.settings,
            t!("transfer-with-settings"),
            TransferMsg::ImportSettings,
        ));
        if bundle.secrets() > 0 && !matches!(self.vault, VaultState::Unlocked(_)) {
            col = col.push(ui::warning_box(t, t!("transfer-open-keychain")));
        }
        let key_files = bundle.key_files();
        if key_files > 0 {
            col = col.push(ui::caption(t, t!("transfer-key-files", count = key_files)));
        }
        let missing = bundle.missing_keys(self.vault.vault());
        if missing > 0 {
            col = col.push(ui::caption(t, t!("transfer-missing-keys", count = missing)));
        }
        if !report.dropped_jumps.is_empty() {
            let names = report.dropped_jumps.join(", ");
            col = col.push(ui::caption(t, t!("transfer-dropped-jumps", names = names)));
        }
        col.push(ui::warning_box(t, t!("transfer-own-file")))
            .push(self.import_buttons(t!("transfer-import"), Some(TransferMsg::Apply.into())))
            .into()
    }
}

const IMPORT_INPUT: &str = "transfer-import-password";

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use roselet_core::{Host, HostStore, KnownHosts, Snippet};
    use roselet_vault::Vault;
    use roselet_vault::secrecy::SecretString;

    pub(crate) const MASTER: &str = "maitre-de-test";
    const PASSWORD: &str = "mot de passe du fichier";
    const KEY: &str =
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJdD7y3aLq454yWBdwLWbieU1ebz9/cu7/QEXn9OIeZJ";

    pub(crate) fn host(id: u64, name: &str, address: &str) -> Host {
        Host {
            id,
            name: name.into(),
            address: address.into(),
            ..roselet_host()
        }
    }

    /// Hôte minimal, lu comme dans un vrai fichier.
    fn roselet_host() -> Host {
        toml::from_str(
            "id = 0\nname = \"x\"\naddress = \"x\"\nport = 22\nuser = \"u\"\n\
             auth = { method = \"password\" }\n",
        )
        .unwrap()
    }

    /// Une machine : ses fichiers, sa liste, son trousseau ouvert (`secrets` par hôte).
    pub(crate) fn machine(hosts: Vec<Host>, secrets: &[(u64, &str)]) -> App {
        let root = crate::plugins::tests::temp_dir();
        let paths = crate::storage::Paths {
            hosts_file: root.join("hosts.toml"),
            home: root.join("home"),
            ssh_config: root.join("ssh_config"),
            known_hosts: root.join("known_hosts"),
            ssh_known_hosts: root.join("openssh_known_hosts"),
            vault_file: root.join("vault.age"),
        };
        let mut store = HostStore::load(&paths.hosts_file).unwrap();
        for host in hosts {
            store.upsert(host);
        }
        store.save().unwrap();
        let mut vault =
            Vault::create(paths.vault_file.clone(), SecretString::from(MASTER)).unwrap();
        for (id, secret) in secrets {
            let _ = vault
                .set(*id, Zeroizing::new((*secret).to_owned()))
                .unwrap();
        }
        let settings = root.join("settings.toml");
        let mut app = App::with(Some(paths), Settings::default(), Some(settings));
        app.vault = VaultState::Unlocked(Box::new(vault));
        app.lock_screen = None;
        let _ = app.update(Message::OpenSettingsAt(
            crate::settings_view::Section::Transfer,
        ));
        app
    }

    fn send(app: &mut App, message: TransferMsg) {
        let _ = app.update(message.into());
    }

    fn page(app: &App) -> &TransferPage {
        &app.settings_page.as_ref().unwrap().transfer
    }

    fn secret(app: &App, name: &str) -> Option<String> {
        let store = app.store.as_ref().unwrap();
        let id = store.hosts().iter().find(|h| h.name == name)?.id;
        Some(app.vault.vault()?.get(id)?.to_string())
    }

    /// Ouvre `bundle` dans `app` comme si le fichier venait d'être déchiffré.
    fn open_in(app: &mut App, bundle: Bundle) {
        let path = PathBuf::from("export.roselet");
        send(app, TransferMsg::Chosen(Some(path.clone())));
        send(app, TransferMsg::ImportPassword(PASSWORD.into()));
        send(app, TransferMsg::Open);
        send(app, TransferMsg::Opened(path, Ok(Handoff::new(bundle))));
        assert!(app.preview_mut().is_some());
        let _ = app.view();
    }

    #[test]
    fn a_machine_moves_to_another_without_mixing_secrets() {
        // Les deux machines ont un hôte n° 1, qui n'est pas le même.
        let mut old = machine(
            vec![host(1, "web", "10.0.0.1"), host(2, "db", "10.0.0.2")],
            &[(1, "secret-web"), (2, "secret-db")],
        );
        old.settings.theme = crate::settings::ThemeChoice::Light;
        old.settings.local_shell = "/bin/zsh".into();
        old.store.as_mut().unwrap().upsert_snippet(Snippet {
            id: 0,
            name: "maj".into(),
            command: "apt update".into(),
            run: true,
        });
        let key = PublicKey::from_openssh(KEY).unwrap();
        let known = old.paths.as_ref().unwrap().known_hosts();
        known.learn("10.0.0.1", 22, &key).unwrap();

        // Le vrai fichier : illisible sans son mot de passe, aucun secret en clair.
        let text = old.bundle(true).unwrap().to_text().unwrap();
        let file = crate::plugins::tests::temp_dir().join("export.roselet");
        let sealed = roselet_vault::seal(text.as_bytes(), SecretString::from(PASSWORD)).unwrap();
        roselet_vault::write_private(&file, &sealed).unwrap();
        let wrong = read_bundle(&file, Zeroizing::new("autre mot de passe".into()));
        assert_eq!(wrong.err(), Some(t!("transfer-wrong-password")));
        let bundle = read_bundle(&file, Zeroizing::new(PASSWORD.into())).unwrap();

        let mut new = machine(vec![host(1, "nas", "10.0.0.9")], &[(1, "secret-nas")]);
        new.settings.local_shell = "/bin/bash".into();
        open_in(&mut new, bundle);
        let preview = new.preview_mut().unwrap();
        assert_eq!(preview.report.hosts.added, 2);
        assert!(!preview.settings, "cette machine a déjà ses réglages");
        assert_eq!(new.store.as_ref().unwrap().hosts().len(), 1, "aperçu seul");
        send(&mut new, TransferMsg::ImportSettings(true));
        send(&mut new, TransferMsg::Apply);

        assert_eq!(page(&new).import_message.as_ref().map(|m| m.1), Some(false));
        assert_eq!(secret(&new, "nas").as_deref(), Some("secret-nas"));
        assert_eq!(secret(&new, "web").as_deref(), Some("secret-web"));
        assert_eq!(secret(&new, "db").as_deref(), Some("secret-db"));
        assert_eq!(new.settings.theme, crate::settings::ThemeChoice::Light);
        assert_eq!(new.settings.local_shell, "/bin/bash", "propre à la machine");
        let paths = new.paths.clone().unwrap();
        let saved = HostStore::load(&paths.hosts_file).unwrap();
        assert_eq!((saved.hosts().len(), saved.snippets().len()), (3, 1));
        let known: KnownHosts = paths.known_hosts();
        assert_eq!(known.entries().unwrap().len(), 1);
        // La liste d'avant est gardée à côté.
        let backups = std::fs::read_dir(paths.hosts_file.parent().unwrap())
            .unwrap()
            .filter(|e| {
                let name = e.as_ref().unwrap().file_name();
                name.to_string_lossy().ends_with(".bak")
            })
            .count();
        assert_eq!(backups, 1);

        // Une deuxième fois : rien de plus.
        let again = old.bundle(true).unwrap();
        open_in(&mut new, again);
        assert_eq!(new.preview_mut().unwrap().report.hosts.same, 2);
        send(&mut new, TransferMsg::Apply);
        assert_eq!(new.store.as_ref().unwrap().hosts().len(), 3);
    }

    #[test]
    fn secrets_leave_only_with_the_master_password_and_locking_clears_the_page() {
        let mut app = machine(vec![host(1, "web", "10.0.0.1")], &[(1, "secret-web")]);
        let plain = app.bundle(false).unwrap().to_text().unwrap();
        assert!(!plain.contains("secret-web"));

        send(&mut app, TransferMsg::ExportPassword(PASSWORD.into()));
        send(&mut app, TransferMsg::ExportConfirm(PASSWORD.into()));
        assert!(app.check_export().is_ok());
        send(&mut app, TransferMsg::ExportSecrets(true));
        assert!(app.check_export().is_err(), "mot de passe maître exigé");
        send(&mut app, TransferMsg::ExportMaster("autre".into()));
        send(&mut app, TransferMsg::Export);
        assert!(!page(&app).exporting);
        send(&mut app, TransferMsg::ExportMaster(MASTER.into()));
        assert!(app.check_export().is_ok());

        let bundle = app.bundle(true).unwrap();
        open_in(&mut app, bundle);
        // Verrouillée pendant le dialogue : le fichier choisi n'est pas écrit.
        let _ = app.lock();
        assert!(page(&app).import.is_none() && page(&app).password.is_empty());
        let target = crate::plugins::tests::temp_dir().join("export");
        send(&mut app, TransferMsg::ExportTo(Some(target.clone())));
        assert!(!page(&app).exporting && !target.with_extension(EXTENSION).exists());
    }

    #[test]
    fn a_closed_keychain_imports_the_rest_and_a_second_import_adds_the_secrets() {
        let source = machine(vec![host(1, "web", "10.0.0.1")], &[(1, "secret-web")]);
        let mut app = machine(Vec::new(), &[]);
        let open = std::mem::replace(&mut app.vault, VaultState::Locked);
        let bundle = source.bundle(true).unwrap();
        open_in(&mut app, bundle);
        assert!(app.preview_mut().unwrap().settings, "machine neuve");
        send(&mut app, TransferMsg::Apply);
        app.vault = open;
        assert_eq!(app.store.as_ref().unwrap().hosts().len(), 1);
        assert_eq!(secret(&app, "web"), None);
        let bundle = source.bundle(true).unwrap();
        open_in(&mut app, bundle);
        send(&mut app, TransferMsg::Apply);
        assert_eq!(secret(&app, "web").as_deref(), Some("secret-web"));
    }

    #[test]
    fn keychain_ssh_keys_go_with_the_secrets_and_their_public_part_is_recomputed() {
        let (key, other) = (1 << 40, 1 << 41);
        let mut source = machine(vec![host(1 << 42, "web", "10.0.0.1")], &[]);
        let store = source.store.as_mut().unwrap();
        store.update(1 << 42, |h| h.auth = HostAuth::StoredKey { id: key });
        let private = crate::ssh_keys::tests::private_key('A');
        let read = roselet_core::read_stored_key(&private).unwrap();
        let VaultState::Unlocked(vault) = &mut source.vault else {
            panic!("trousseau ouvert");
        };
        let mut stored = SshKey {
            name: "perso".into(),
            public: "ssh-ed25519 AAAA piégée".into(),
            private: read.private,
        };
        let _ = vault.set_ssh_key(key, stored.clone()).unwrap();
        stored.private = Zeroizing::new("abîmée".into());
        let _ = vault.set_ssh_key(other, stored).unwrap();

        // Sans les secrets : la clé ne part pas, et l'aperçu peut le dire.
        let bundle = source.bundle(false).unwrap();
        assert!(!bundle.to_text().unwrap().contains("PRIVATE KEY"));
        assert_eq!((bundle.secrets(), bundle.missing_keys(None)), (0, 1));

        let text = source.bundle(true).unwrap().to_text().unwrap();
        let bundle = Bundle::parse(text.as_bytes()).ok().unwrap();
        assert_eq!((bundle.secrets(), bundle.missing_keys(None)), (2, 0));
        let mut app = machine(Vec::new(), &[]);
        open_in(&mut app, bundle);
        send(&mut app, TransferMsg::Apply);
        let vault = app.vault.vault().unwrap();
        assert_eq!(vault.ssh_key(key).unwrap().public, read.public);
        assert!(vault.ssh_key(other).is_none(), "clé illisible ignorée");
        assert_eq!(
            app.store.as_ref().unwrap().hosts()[0].auth,
            HostAuth::StoredKey { id: key }
        );
    }

    #[test]
    fn taking_the_file_replaces_a_changed_host_and_says_so() {
        let id = 1 << 40;
        let source = machine(vec![host(id, "web", "10.0.0.2")], &[(id, "nouveau")]);
        let mut app = machine(vec![host(id, "web", "10.0.0.1")], &[(id, "ancien")]);
        let bundle = source.bundle(true).unwrap();
        open_in(&mut app, bundle);
        send(&mut app, TransferMsg::Resolve(Conflict::TakeTheirs));
        send(&mut app, TransferMsg::Apply);
        let store = app.store.as_ref().unwrap();
        assert_eq!(store.hosts()[0].address, "10.0.0.2");
        assert_eq!(secret(&app, "web").as_deref(), Some("nouveau"));
        let (message, failed) = page(&app).import_message.clone().unwrap();
        assert!(!failed && message.contains(&t!("transfer-replaced", count = 1)));

        // « Garder les miens » : ni l'hôte ni son secret ne changent.
        let mut app = machine(vec![host(id, "web", "10.0.0.1")], &[(id, "ancien")]);
        let bundle = source.bundle(true).unwrap();
        open_in(&mut app, bundle);
        send(&mut app, TransferMsg::Apply);
        assert_eq!(app.store.as_ref().unwrap().hosts()[0].address, "10.0.0.1");
        assert_eq!(secret(&app, "web").as_deref(), Some("ancien"));
    }

    /// Une version d'avant l'étape 44 doit dire « fichier trop récent » au lieu d'« illisible »,
    /// et seulement quand elle ne saurait vraiment pas lire la liste.
    #[test]
    fn the_format_rises_only_for_hosts_that_use_bitwarden() {
        let mut list = HostData::default();
        assert_eq!(needed_format(&list), 1);
        list.folders.push(roselet_core::Folder {
            path: "Client".into(),
            auth: Some(HostAuth::Bitwarden(roselet_core::BitwardenItem {
                item: crate::bitwarden::tests::LOGIN.into(),
                name: "web".into(),
                kind: roselet_core::BitwardenKind::Password,
            })),
            ..Default::default()
        });
        assert_eq!(needed_format(&list), 2);
    }

    #[test]
    fn newer_or_damaged_files_are_refused_without_showing_their_content() {
        assert_eq!(
            Bundle::parse(b"format = 3\nnew = 1\n").err(),
            Some(BundleProblem::Newer)
        );
        let broken = b"format = 1\n[[host_secret]]\nid = \"hunter2\"\nsecret = \"hunter2\"\n";
        let Some(BundleProblem::Invalid(error)) = Bundle::parse(broken).err() else {
            panic!("refus attendu");
        };
        assert!(!error.contains("hunter2"), "{error}");
    }

    #[test]
    fn the_extension_never_points_to_another_existing_file() {
        let dir = crate::plugins::tests::temp_dir();
        assert_eq!(with_extension(dir.join("a")), dir.join("a.roselet"));
        std::fs::write(dir.join("b.roselet"), "x").unwrap();
        assert_eq!(with_extension(dir.join("b")), dir.join("b"));
        assert_eq!(with_extension(dir.join("c.age")), dir.join("c.age"));
    }
}
