//! Clés SSH rangées dans le trousseau (étape 39) : ajout depuis un fichier, liste, suppression,
//! et connexion avec l'une d'elles (le trousseau doit être ouvert).
//!
//! La clé privée n'est jamais affichée ni recopiée ailleurs que dans le trousseau, un export
//! avec les secrets et la session qui s'ouvre. Le fichier d'origine n'est jamais modifié.

use std::path::{Path, PathBuf};

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length, Task};
use roselet_core::{Host, HostAuth, StoredKey, Zeroizing};
use roselet_vault::SshKey;

use crate::app::{App, Message};
use crate::form::KeyChoices;
use crate::locking::{Handoff, LockScreen, UNLOCK_INPUT, VaultState};
use crate::session::TabId;
use crate::tunnels::HostChoice;
use crate::{errors, fonts, t, ui};

const NAME_INPUT: &str = "ssh-key-name";
/// Longueur maximale d'un nom de clé (caractères).
pub(crate) const MAX_NAME: usize = 64;

/// Ce qui reprend une fois le trousseau ouvert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterUnlock {
    /// Suite du parcours de connexion de cet hôte (clé du serveur déjà vérifiée).
    Connect(u64),
    /// Reconnexion d'un onglet.
    Reconnect(TabId),
}

/// Page Trousseau : ajout ou suppression en cours. Effacé au verrouillage.
#[derive(Default)]
pub struct KeysPage {
    adding: Option<AddKey>,
    /// Clé dont la suppression attend une confirmation.
    removing: Option<u64>,
    message: Option<(String, bool)>,
}

struct AddKey {
    path: PathBuf,
    name: String,
    /// La clé est protégée par une passphrase.
    locked: bool,
    passphrase: Zeroizing<String>,
    busy: bool,
}

#[derive(Debug, Clone)]
pub enum KeyMsg {
    Choose,
    Chosen(Option<PathBuf>),
    Name(String),
    Passphrase(String),
    Add,
    Read(PathBuf, Result<Handoff<StoredKey>, String>),
    CancelAdd,
    CopyPublic(u64),
    AskRemove(u64),
    CancelRemove,
    Remove(u64),
}

impl From<KeyMsg> for Message {
    fn from(message: KeyMsg) -> Self {
        Message::SshKey(message)
    }
}

impl App {
    /// Clé privée rangée sous cet identifiant, si le trousseau est ouvert.
    pub(crate) fn stored_key(&self, id: u64) -> Option<Zeroizing<String>> {
        Some(self.vault.vault()?.ssh_key(id)?.private.clone())
    }

    /// Clés proposées dans le formulaire d'un hôte ou d'un dossier.
    pub(crate) fn key_choices(&self) -> KeyChoices {
        KeyChoices {
            list: self
                .vault
                .vault()
                .map(|v| v.ssh_keys())
                .unwrap_or_default()
                .into_iter()
                .map(|(id, key)| HostChoice {
                    id,
                    name: key.name.clone(),
                })
                .collect(),
            locked: matches!(self.vault, VaultState::Locked),
        }
    }

    /// Suite du parcours d'un hôte dont la clé est dans le trousseau.
    pub(crate) fn connect_with_stored_key(&mut self, host: &Host, id: u64) -> Task<Message> {
        match self.stored_key(id) {
            Some(key) => self.open_tab(host, Some(key)),
            None => self.ask_for_stored_key(host.id, AfterUnlock::Connect(host.id)),
        }
    }

    /// La clé de l'hôte n'est pas lisible : trousseau fermé, il est demandé et `then` reprend
    /// ensuite ; sinon la clé n'y est pas (supprimée, ou liste importée sans ses secrets).
    pub(crate) fn ask_for_stored_key(&mut self, host_id: u64, then: AfterUnlock) -> Task<Message> {
        let name = self.host(host_id).map(|h| h.name.clone());
        let name = name.unwrap_or_default();
        if matches!(self.vault, VaultState::Locked) {
            self.after_unlock = Some(then);
            self.lock_screen = Some(LockScreen {
                reason: Some(t!("vault-lock-for-key", name = name.as_str())),
                ..LockScreen::new(true)
            });
            return iced::widget::operation::focus(UNLOCK_INPUT);
        }
        self.exec_opening.remove(&host_id);
        self.error(t!("ssh-key-missing", name = name.as_str()));
        Task::none()
    }

    pub(crate) fn resume_after_unlock(&mut self) -> Task<Message> {
        match self.after_unlock.take() {
            Some(AfterUnlock::Connect(host_id)) => self.continue_connect(host_id),
            Some(AfterUnlock::Reconnect(tab)) => self.reconnect(tab),
            None => Task::none(),
        }
    }

    /// « Continuer sans le trousseau » : le parcours s'arrête là, comme une invite annulée.
    pub(crate) fn cancel_after_unlock(&mut self) {
        if let Some(AfterUnlock::Connect(host_id)) = self.after_unlock.take() {
            self.exec_opening.remove(&host_id);
        }
    }

    /// Hôtes et dossiers qui se connectent avec cette clé (réglage propre, pas hérité). `None`
    /// si la liste est illisible : on ne sait pas.
    fn key_users(&self, id: u64) -> Option<Vec<String>> {
        let store = self.store.as_ref().ok()?;
        let wanted = HostAuth::StoredKey { id };
        let hosts = store
            .hosts()
            .iter()
            .filter(|h| store.raw(h.id).is_some_and(|raw| raw.auth == wanted))
            .map(|h| h.name.clone());
        let folders = store
            .folders()
            .iter()
            .filter(|f| f.auth.as_ref() == Some(&wanted))
            .map(|f| crate::form::folder_label(&f.path));
        Some(hosts.chain(folders).collect())
    }

    pub(crate) fn ssh_key_update(&mut self, message: KeyMsg) -> Task<Message> {
        // La page a pu se verrouiller pendant un dialogue ou une lecture.
        let VaultState::Unlocked(vault) = &self.vault else {
            return Task::none();
        };
        let page = &mut self.ssh_keys;
        match message {
            KeyMsg::Choose => {
                page.message = None;
                let title = t!("form-choose-key");
                let home = self.paths.as_ref().map(|p| p.home.join(".ssh"));
                return Task::perform(
                    async move {
                        let mut dialog = rfd::AsyncFileDialog::new().set_title(title);
                        if let Some(dir) = home {
                            dialog = dialog.set_directory(crate::storage::existing_dir(dir));
                        }
                        dialog.pick_file().await.map(|f| f.path().to_owned())
                    },
                    |path| KeyMsg::Chosen(path).into(),
                );
            }
            KeyMsg::Chosen(None) => {}
            KeyMsg::Chosen(Some(path)) => match roselet_core::key_needs_passphrase(&path) {
                Ok(locked) => {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
                    page.message = None;
                    page.adding = Some(AddKey {
                        path,
                        name: name.unwrap_or_default(),
                        locked,
                        passphrase: Zeroizing::default(),
                        busy: false,
                    });
                    return iced::widget::operation::focus(NAME_INPUT);
                }
                Err(e) => page.message = Some((errors::core(&e), true)),
            },
            KeyMsg::Name(value) => {
                if let Some(add) = &mut page.adding {
                    add.name = value.chars().take(MAX_NAME).collect();
                }
            }
            KeyMsg::Passphrase(value) => {
                if let Some(add) = &mut page.adding {
                    add.passphrase = Zeroizing::new(value);
                }
            }
            KeyMsg::Add => {
                let Some(add) = page.adding.as_mut().filter(|a| !a.busy) else {
                    return Task::none();
                };
                let name = add.name.trim();
                let problem = if name.is_empty() {
                    Some(t!("ssh-key-name-required"))
                } else if vault.ssh_keys().iter().any(|(_, k)| k.name == name) {
                    Some(t!("ssh-key-name-taken", name = name))
                } else if add.locked && add.passphrase.is_empty() {
                    Some(t!("ssh-key-passphrase-required"))
                } else {
                    None
                };
                if let Some(problem) = problem {
                    page.message = Some((problem, true));
                    return Task::none();
                }
                page.message = None;
                add.busy = true;
                let (path, passphrase) = (add.path.clone(), add.passphrase.clone());
                return Task::perform(
                    async move {
                        let file = path.clone();
                        // Déchiffrer une clé protégée est lent exprès (bcrypt).
                        let result = tokio::task::spawn_blocking(move || {
                            let passphrase = Some(passphrase.as_str()).filter(|p| !p.is_empty());
                            roselet_core::read_key_file(&file, passphrase)
                                .map(Handoff::new)
                                .map_err(|e| errors::core(&e))
                        })
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()));
                        (path, result)
                    },
                    |(path, result)| KeyMsg::Read(path, result).into(),
                );
            }
            KeyMsg::Read(path, result) => return self.key_read(&path, result),
            KeyMsg::CancelAdd => {
                page.adding = None;
                page.message = None;
            }
            KeyMsg::CopyPublic(id) => {
                if let Some(key) = vault.ssh_key(id) {
                    let public = key.public.clone();
                    page.message = Some((t!("ssh-key-copied", name = key.name.as_str()), false));
                    return iced::clipboard::write(public);
                }
            }
            KeyMsg::AskRemove(id) => {
                page.message = None;
                page.removing = Some(id);
            }
            KeyMsg::CancelRemove => page.removing = None,
            KeyMsg::Remove(id) => return self.remove_key(id),
        }
        Task::none()
    }

    /// Clé lue : rangée dans le trousseau, sauf si l'ajout a été annulé entre-temps.
    fn key_read(
        &mut self,
        path: &Path,
        result: Result<Handoff<StoredKey>, String>,
    ) -> Task<Message> {
        let VaultState::Unlocked(vault) = &mut self.vault else {
            return Task::none();
        };
        let page = &mut self.ssh_keys;
        let Some(add) = page.adding.as_mut().filter(|a| a.busy && a.path == path) else {
            return Task::none();
        };
        add.busy = false;
        let key = match result {
            Ok(handoff) => handoff.take(),
            Err(error) => {
                page.message = Some((error, true));
                return Task::none();
            }
        };
        let Some(key) = key else {
            return Task::none();
        };
        let fingerprint = |public: &str| roselet_core::describe_public_key(public).map(|d| d.1);
        let found = fingerprint(&key.public);
        let twin = vault
            .ssh_keys()
            .into_iter()
            .find(|(_, k)| found.is_some() && fingerprint(&k.public) == found)
            .map(|(_, k)| k.name.clone());
        if let Some(name) = twin {
            page.message = Some((t!("ssh-key-already", name = name.as_str()), true));
            return Task::none();
        }
        let name = add.name.trim().to_owned();
        let id = roselet_core::hosts::new_id(|id| vault.ssh_key(id).is_some());
        let stored = SshKey {
            name: name.clone(),
            public: key.public,
            private: key.private,
        };
        if let Err(e) = vault.set_ssh_key(id, stored) {
            page.message = Some((errors::vault(&e), true));
            return Task::none();
        }
        page.adding = None;
        page.message = Some((t!("ssh-key-added", name = name.as_str()), false));
        self.request_vault_save()
    }

    /// Supprime une clé, sauf si un hôte ou un dossier s'en sert encore.
    fn remove_key(&mut self, id: u64) -> Task<Message> {
        self.ssh_keys.removing = None;
        if self.key_users(id).is_none_or(|users| !users.is_empty()) {
            self.ssh_keys.message = Some((t!("ssh-key-in-use"), true));
            return Task::none();
        }
        let VaultState::Unlocked(vault) = &mut self.vault else {
            return Task::none();
        };
        match vault.remove_ssh_key(id) {
            Ok(_) => self.request_vault_save(),
            Err(e) => {
                self.ssh_keys.message = Some((errors::vault(&e), true));
                Task::none()
            }
        }
    }

    /// Carte « Clés SSH » de la page Trousseau (trousseau ouvert).
    pub(crate) fn ssh_keys_card(&self) -> Element<'_, Message> {
        let t = &self.theme;
        let c = t.colors;
        let page = &self.ssh_keys;
        let choose = page.adding.is_none().then_some(KeyMsg::Choose.into());
        let mut col = column![
            row![
                text(t!("ssh-keys-title")).size(t.text.lg).color(c.text),
                Space::new().width(Length::Fill),
                ui::secondary_button(t, t!("ssh-key-add"), choose),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(t.spacing.x(1.75));
        if let Some(add) = &page.adding {
            col = col.push(self.add_key_view(add));
        }
        match &page.message {
            Some((message, true)) => col = col.push(ui::danger_box(t, message.as_str())),
            Some((message, false)) => {
                col = col.push(text(message.as_str()).size(t.text.md).color(c.text));
            }
            None => {}
        }
        let keys = self.vault.vault().map(|v| v.ssh_keys()).unwrap_or_default();
        if keys.is_empty() && page.adding.is_none() {
            col = col.push(ui::caption(t, t!("ssh-keys-none")));
        }
        for (id, key) in keys {
            col = col.push(self.key_row(id, key));
        }
        container(col)
            .padding([t.spacing.x(2.5), t.spacing.x(3.0)])
            .width(Length::Fill)
            .style(move |_| ui::card(t))
            .into()
    }

    fn add_key_view<'a>(&'a self, add: &'a AddKey) -> Element<'a, Message> {
        let t = &self.theme;
        let submit: Message = KeyMsg::Add.into();
        let mut col = column![
            ui::caption(t, add.path.display().to_string()),
            ui::submit_field(
                t,
                &t!("ssh-key-name"),
                &add.name,
                NAME_INPUT,
                |v| KeyMsg::Name(v).into(),
                submit.clone(),
            ),
        ]
        .spacing(t.spacing.x(1.0))
        .max_width(480);
        if add.locked {
            col = col.push(ui::secret_field(
                t,
                &t!("ssh-key-passphrase"),
                &add.passphrase,
                "ssh-key-passphrase",
                |v| KeyMsg::Passphrase(v).into(),
                submit.clone(),
            ));
        }
        let label = if add.busy {
            t!("ssh-key-reading")
        } else {
            t!("ssh-key-save")
        };
        col.push(ui::caption(t, t!("ssh-key-add-hint")))
            .push(
                row![
                    ui::primary_button(t, label, (!add.busy).then_some(submit)),
                    ui::ghost_button(t, t!("common-cancel"), Some(KeyMsg::CancelAdd.into())),
                ]
                .spacing(t.spacing.x(1.0)),
            )
            .into()
    }

    fn key_row<'a>(&'a self, id: u64, key: &'a SshKey) -> Element<'a, Message> {
        let t = &self.theme;
        let c = t.colors;
        let (kind, fingerprint) =
            roselet_core::describe_public_key(&key.public).unwrap_or_default();
        let users = self.key_users(id);
        let usage = match &users {
            Some(users) if users.is_empty() => t!("ssh-key-unused"),
            Some(users) => t!("ssh-key-used-by", names = users.join(", ")),
            None => String::new(),
        };
        let details = column![
            text(key.name.as_str()).size(t.text.base).color(c.text),
            text(format!("{kind} · {fingerprint}"))
                .size(t.text.sm)
                .font(fonts::MONO)
                .color(c.text_muted),
            text(usage).size(t.text.sm).color(c.text_muted),
        ]
        .spacing(t.spacing.x(0.5))
        .width(Length::Fill);
        let actions = if self.ssh_keys.removing == Some(id) {
            row![
                text(t!("ssh-key-remove-confirm"))
                    .size(t.text.md)
                    .color(c.text),
                ui::danger_button(t, t!("ssh-key-remove"), Some(KeyMsg::Remove(id).into())),
                ui::ghost_button(t, t!("common-cancel"), Some(KeyMsg::CancelRemove.into())),
            ]
        } else {
            let free = users.is_some_and(|users| users.is_empty());
            row![
                ui::link_button(
                    t,
                    t!("ssh-key-copy-public"),
                    Some(KeyMsg::CopyPublic(id).into())
                ),
                ui::link_button(
                    t,
                    t!("ssh-key-remove"),
                    free.then_some(KeyMsg::AskRemove(id).into())
                ),
            ]
        };
        row![
            details,
            actions.spacing(t.spacing.x(2.0)).align_y(Alignment::Center)
        ]
        .spacing(t.spacing.x(2.0))
        .align_y(Alignment::Center)
        .into()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use roselet_core::Folder;
    use roselet_vault::Vault;
    use roselet_vault::secrecy::SecretString;

    use super::*;
    use crate::chain::tests::app as chain_app;
    use crate::form::{AuthChoice, FormMessage, HostForm};
    use crate::locking::{VaultHandoff, VaultMessage};

    const MASTER: &str = "maitre-de-test";

    /// Clé Ed25519 jetable (graine presque nulle), différente pour chaque lettre.
    pub(crate) fn private_key(letter: char) -> String {
        format!(
            "-----BEGIN {kind}-----\nMC4CAQAwBQYDK2VwBCIEIAAA{zeros}AAA{letter}\n-----END {kind}-----\n",
            kind = "PRIVATE KEY",
            zeros = "A".repeat(36)
        )
    }

    fn send(app: &mut App, message: KeyMsg) {
        let _ = app.update(message.into());
    }

    fn message(app: &App) -> (String, bool) {
        app.ssh_keys.message.clone().expect("message attendu")
    }

    /// Hôtes de `chain::tests` et un trousseau ouvert, vide.
    fn app() -> App {
        let mut app = chain_app();
        let file = app.paths.as_ref().unwrap().vault_file.clone();
        let vault = Vault::create(file, SecretString::from(MASTER)).unwrap();
        app.vault = VaultState::Unlocked(Box::new(vault));
        app.lock_screen = None;
        app
    }

    /// Ajoute une clé par la page Trousseau, comme si le dialogue avait donné ce fichier.
    fn add(app: &mut App, name: &str, letter: char) -> Option<u64> {
        let path = app.paths.as_ref().unwrap().vault_file.clone();
        let path = path.with_file_name(format!("id_{letter}"));
        std::fs::write(&path, private_key(letter)).unwrap();
        send(app, KeyMsg::Chosen(Some(path.clone())));
        send(app, KeyMsg::Name(name.into()));
        send(app, KeyMsg::Add);
        if !app.ssh_keys.adding.as_ref()?.busy {
            return None;
        }
        let key = roselet_core::read_key_file(&path, None).unwrap();
        send(app, KeyMsg::Read(path.clone(), Ok(Handoff::new(key))));
        assert!(path.exists(), "le fichier d'origine reste là");
        let keys = app.vault.vault().unwrap().ssh_keys();
        keys.iter().find(|(_, k)| k.name == name).map(|(id, _)| *id)
    }

    fn use_key(app: &mut App, host: u64, id: u64) {
        let store = app.store.as_mut().unwrap();
        store.update(host, |h| h.auth = HostAuth::StoredKey { id });
    }

    #[test]
    fn keys_are_added_once_and_removed_only_when_unused() {
        let mut app = app();
        let id = add(&mut app, "perso", 'A').expect("clé rangée");
        assert!(id >= 1 << 32, "identifiant tiré au hasard");
        assert!(!message(&app).1);
        assert!(app.ssh_keys.adding.is_none());
        let _ = app.keychain_view();

        // Même nom, puis même clé sous un autre nom : refusés.
        assert_eq!(add(&mut app, "perso", 'B'), None);
        assert_eq!(message(&app).0, t!("ssh-key-name-taken", name = "perso"));
        assert_eq!(add(&mut app, "copie", 'A'), None);
        assert_eq!(message(&app).0, t!("ssh-key-already", name = "perso"));
        send(&mut app, KeyMsg::CancelAdd);

        use_key(&mut app, 4, id);
        app.store.as_mut().unwrap().set_folder(Folder {
            path: "Client".into(),
            auth: Some(HostAuth::StoredKey { id }),
            ..Default::default()
        });
        assert_eq!(app.key_users(id).unwrap().len(), 2);
        send(&mut app, KeyMsg::Remove(id));
        assert!(message(&app).1 && app.stored_key(id).is_some());

        let store = app.store.as_mut().unwrap();
        store.update(4, |h| h.auth = HostAuth::Password);
        store.set_folder(Folder {
            path: "Client".into(),
            ..Default::default()
        });
        send(&mut app, KeyMsg::Remove(id));
        assert!(app.stored_key(id).is_none());
    }

    #[test]
    fn connecting_with_a_locked_keychain_asks_for_it_then_goes_on() {
        let mut app = app();
        let id = add(&mut app, "perso", 'A').unwrap();
        use_key(&mut app, 4, id);
        let _ = app.continue_connect(4);
        assert_eq!(app.tabs.len(), 1);
        assert!(app.secret_without_prompt(4).flatten().is_some());

        let _ = app.lock();
        assert!(app.ssh_keys.message.is_none());
        app.lock_screen = None;
        assert!(
            app.secret_without_prompt(4).is_none(),
            "pas de relance auto"
        );
        // « Continuer sans le trousseau » arrête le parcours.
        let _ = app.continue_connect(4);
        assert!(app.lock_screen.as_ref().unwrap().reason.is_some());
        let _ = app.view();
        let _ = app.update(Message::Vault(VaultMessage::Skip));
        assert!(app.lock_screen.is_none() && app.after_unlock.is_none());
        assert_eq!(app.tabs.len(), 1);

        // Ouvert : la connexion reprend seule.
        let _ = app.continue_connect(4);
        let file = app.paths.as_ref().unwrap().vault_file.clone();
        // Les écritures partent en tâche de fond, absentes ici : trousseau refait.
        let mut vault =
            Vault::create(file.with_file_name("autre.age"), SecretString::from(MASTER)).unwrap();
        let key = roselet_core::read_stored_key(&private_key('A')).unwrap();
        let key = SshKey {
            name: "perso".into(),
            public: key.public,
            private: key.private,
        };
        let _ = vault.set_ssh_key(id, key).unwrap();
        let opened = VaultMessage::Unlocked(Ok(VaultHandoff::new(vault)));
        let _ = app.update(Message::Vault(opened));
        assert!(app.lock_screen.is_none());
        assert_eq!(app.tabs.len(), 2);
    }

    #[test]
    fn a_key_missing_from_an_open_keychain_is_said_without_connecting() {
        let mut app = app();
        use_key(&mut app, 4, 1 << 40);
        let _ = app.continue_connect(4);
        assert!(app.tabs.is_empty() && app.lock_screen.is_none());
        assert_eq!(
            app.notice,
            Some((t!("ssh-key-missing", name = "direct"), true))
        );
    }

    #[test]
    fn the_form_offers_stored_keys_and_keeps_the_choice_when_locked() {
        let mut app = app();
        let id = add(&mut app, "perso", 'A').unwrap();
        let _ = app.update(Message::EditHost(4));
        let form = app.form.as_ref().unwrap();
        assert_eq!(form.keys.list.len(), 1);
        let choice = form.keys.list[0].clone();
        for message in [
            FormMessage::Auth(AuthChoice::Key),
            FormMessage::StoredKey(choice),
        ] {
            let _ = app.update(Message::Form(message));
        }
        let _ = app.view();
        let _ = app.update(Message::Form(FormMessage::Save));
        assert!(app.form.is_none(), "pas de fichier de clé exigé");
        let wanted = HostAuth::StoredKey { id };
        assert_eq!(app.host(4).unwrap().auth, wanted);

        let _ = app.lock();
        app.lock_screen = None;
        let host = app.host(4).cloned().unwrap();
        let paths = app.paths.clone().unwrap();
        let mut form = HostForm::edit(&host, paths.home.clone(), paths.known_hosts());
        form.keys = app.key_choices();
        assert!(form.keys.locked && form.keys.list.is_empty());
        assert_eq!(form.to_host().unwrap().auth, wanted);
    }
}
