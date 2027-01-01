//! Coffre Bitwarden ou Vaultwarden dans l'app (étape 44) : ouverture, choix d'un élément dans la
//! fiche d'un hôte, lecture du secret à la connexion. La commande `bw` est dans `bitwarden.rs`.
//!
//! La clé de session et les secrets lus restent en mémoire, jusqu'au verrouillage. Une fenêtre
//! reste ouverte pendant toute la lecture : le parcours de connexion l'attend comme une invite
//! de mot de passe, et l'annuler jette la réponse.

use std::collections::HashMap;
use std::sync::Arc;

use iced::widget::{Space, column, row, text};
use iced::{Alignment, Element, Length, Task};
use roselet_core::{BitwardenItem, BitwardenKind, Host, HostAuth, Zeroizing};

use crate::app::{App, Message, Modal};
use crate::bitwarden::{self, Account, BwError, Item, Session};
use crate::locking::Handoff;
use crate::ssh_keys::AfterUnlock;
use crate::{errors, t, ui};

pub(crate) const MASTER_INPUT: &str = "bitwarden-master";
/// Éléments montrés sous la recherche de la fiche d'un hôte.
pub(crate) const MAX_SHOWN: usize = 6;

#[derive(Debug, Clone)]
pub enum BwMsg {
    /// Ouvrir le coffre sans connexion en attente (Réglages, fiche d'un hôte).
    Open,
    Close,
    Refresh,
    Input(String),
    Submit,
    Opened(u64, Result<(Session, bool), BwError>),
    Got(u64, String, Result<Handoff<Zeroizing<String>>, BwError>),
    Listed(u64, Result<Vec<Item>, BwError>),
    Account(Result<Account, BwError>),
    CheckAccount,
    Closed,
}

impl From<BwMsg> for Message {
    fn from(message: BwMsg) -> Self {
        Message::Bitwarden(message)
    }
}

#[derive(Default)]
pub struct BwState {
    /// `bw` a été trouvé au démarrage, ou depuis les Réglages.
    pub(crate) installed: bool,
    session: Option<Session>,
    items: Arc<[Item]>,
    /// Secrets déjà lus, par élément : une reconnexion ne redemande rien.
    secrets: HashMap<String, Zeroizing<String>>,
    /// Compte de `bw` ; `None` tant qu'il n'a pas été lu.
    account: Option<Result<Account, BwError>>,
    checking: bool,
    listing: bool,
    /// Message de la page Réglages (vrai = échec).
    message: Option<(String, bool)>,
    /// Dernier numéro donné : une réponse qui n'a pas le numéro attendu est jetée.
    ticket: u64,
}

/// Fenêtre « Ouvrir le coffre », aussi montrée pendant la lecture d'un secret.
pub struct BwPrompt {
    /// Ce qui reprend ensuite ; `None` : ouverture seule.
    then: Option<AfterUnlock>,
    /// Nom de l'élément attendu.
    item: String,
    master: Zeroizing<String>,
    busy: bool,
    error: Option<String>,
}

impl BwPrompt {
    pub(crate) fn then(&self) -> Option<AfterUnlock> {
        self.then
    }
}

/// Ce que le formulaire d'un hôte peut proposer.
#[derive(Debug, Clone, Default)]
pub struct BwChoices {
    pub installed: bool,
    pub open: bool,
    pub listing: bool,
    pub items: Arc<[Item]>,
}

async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, BwError> + Send + 'static,
) -> Result<T, BwError> {
    match tokio::task::spawn_blocking(job).await {
        Ok(result) => result,
        Err(e) => Err(BwError::Failed(e.to_string())),
    }
}

impl App {
    pub(crate) fn bitwarden_choices(&self) -> BwChoices {
        BwChoices {
            installed: self.bitwarden.installed,
            open: self.bitwarden.session.is_some(),
            listing: self.bitwarden.listing,
            items: self.bitwarden.items.clone(),
        }
    }

    pub(crate) fn bitwarden_open(&self) -> bool {
        self.bitwarden.session.is_some()
    }

    /// Secret déjà lu pour cet élément.
    pub(crate) fn bitwarden_secret(&self, item: &BitwardenItem) -> Option<Zeroizing<String>> {
        self.bitwarden.secrets.get(&item.item).cloned()
    }

    /// Le serveur a refusé ce secret : il a pu changer dans le coffre, on le relira.
    pub(crate) fn forget_bitwarden_secret(&mut self, host_id: u64) {
        if let Some(HostAuth::Bitwarden(item)) = self.host(host_id).map(|h| h.auth.clone()) {
            self.bitwarden.secrets.remove(&item.item);
        }
    }

    /// Suite du parcours d'un hôte dont le secret est dans le coffre Bitwarden.
    pub(crate) fn connect_with_bitwarden(
        &mut self,
        host: &Host,
        item: &BitwardenItem,
    ) -> Task<Message> {
        match self.bitwarden_secret(item) {
            Some(secret) => self.open_tab(host, Some(secret)),
            None => self.ask_bitwarden(item, AfterUnlock::Connect(host.id)),
        }
    }

    /// Lit l'élément (coffre fermé : le mot de passe maître est demandé d'abord), puis `then`
    /// reprend.
    pub(crate) fn ask_bitwarden(
        &mut self,
        item: &BitwardenItem,
        then: AfterUnlock,
    ) -> Task<Message> {
        let prompt = BwPrompt {
            then: Some(then),
            item: item.name.clone(),
            master: Zeroizing::default(),
            busy: false,
            error: None,
        };
        self.modal = Some(Modal::Bitwarden(prompt));
        self.bitwarden_read()
    }

    /// Fenêtre ouverte : lit l'élément attendu si le coffre est ouvert, sinon attend le mot de
    /// passe maître.
    fn bitwarden_read(&mut self) -> Task<Message> {
        let Some(Modal::Bitwarden(prompt)) = &self.modal else {
            return Task::none();
        };
        let Some(session) = self.bitwarden.session.clone() else {
            return iced::widget::operation::focus(MASTER_INPUT);
        };
        let wanted = prompt.then.and_then(|then| self.bitwarden_wanted(then));
        let Some(BitwardenItem { item, kind, .. }) = wanted else {
            self.modal = None;
            return Task::none();
        };
        if let Some(Modal::Bitwarden(prompt)) = &mut self.modal {
            prompt.busy = true;
            prompt.error = None;
        }
        self.bitwarden.ticket += 1;
        let ticket = self.bitwarden.ticket;
        let id = item.clone();
        Task::perform(
            blocking(move || bitwarden::secret(&session, &id, kind).map(Handoff::new)),
            move |result| BwMsg::Got(ticket, item.clone(), result).into(),
        )
    }

    /// Élément que l'hôte du parcours utilise maintenant.
    fn bitwarden_wanted(&self, then: AfterUnlock) -> Option<BitwardenItem> {
        let host = match then {
            AfterUnlock::Connect(host) => host,
            AfterUnlock::Reconnect(id) => {
                self.tabs
                    .iter()
                    .map(|t| (t.id, t.connection.host_id))
                    .chain(self.sftp_tabs.iter().map(|t| (t.id, t.connection.host_id)))
                    .find(|(tab, _)| *tab == id)?
                    .1
            }
        };
        match &self.host(host)?.auth {
            HostAuth::Bitwarden(item) => Some(item.clone()),
            _ => None,
        }
    }

    /// Ferme le coffre : clé de session et secrets effacés ici, puis `bw lock`.
    pub(crate) fn close_bitwarden(&mut self) -> Task<Message> {
        let was_open = self.bitwarden.session.take().is_some();
        self.bitwarden.secrets.clear();
        self.bitwarden.items = Arc::default();
        self.bitwarden.listing = false;
        self.bitwarden.message = None;
        self.bitwarden.ticket += 1;
        self.refresh_form_inherited();
        if !was_open {
            return Task::none();
        }
        Task::perform(blocking(bitwarden::lock), |_| BwMsg::Closed.into())
    }

    /// Lit la liste des éléments (`fresh` : après l'avoir relue sur le serveur).
    fn bitwarden_list(&mut self, fresh: bool) -> Task<Message> {
        let Some(session) = self.bitwarden.session.clone() else {
            return Task::none();
        };
        self.bitwarden.listing = true;
        self.bitwarden.ticket += 1;
        let ticket = self.bitwarden.ticket;
        self.refresh_form_inherited();
        Task::perform(
            blocking(move || {
                if fresh {
                    bitwarden::sync(&session)?;
                }
                bitwarden::items(&session)
            }),
            move |result| BwMsg::Listed(ticket, result).into(),
        )
    }

    /// Compte de `bw`, lu quand sa section des Réglages s'affiche.
    pub(crate) fn check_bitwarden(&mut self) -> Task<Message> {
        self.bitwarden.installed = bitwarden::find().is_some();
        if !self.bitwarden.installed || self.bitwarden.checking {
            return Task::none();
        }
        self.bitwarden.checking = true;
        Task::perform(blocking(bitwarden::account), |r| BwMsg::Account(r).into())
    }

    pub(crate) fn bitwarden_update(&mut self, message: BwMsg) -> Task<Message> {
        match message {
            BwMsg::Open => {
                if self.bitwarden.session.is_some() {
                    return self.bitwarden_list(false);
                }
                self.bitwarden.message = None;
                self.modal = Some(Modal::Bitwarden(BwPrompt {
                    then: None,
                    item: String::new(),
                    master: Zeroizing::default(),
                    busy: false,
                    error: None,
                }));
                return iced::widget::operation::focus(MASTER_INPUT);
            }
            BwMsg::Close => return self.close_bitwarden(),
            BwMsg::Refresh => {
                self.bitwarden.message = None;
                // Un secret changé dans le coffre doit être relu.
                self.bitwarden.secrets.clear();
                return self.bitwarden_list(true);
            }
            BwMsg::Input(value) => {
                let value = Zeroizing::new(value);
                if let Some(Modal::Bitwarden(prompt)) = &mut self.modal
                    && !prompt.busy
                {
                    prompt.master = value;
                }
            }
            BwMsg::Submit => {
                let Some(Modal::Bitwarden(prompt)) = &mut self.modal else {
                    return Task::none();
                };
                if prompt.busy || prompt.master.is_empty() || self.bitwarden.session.is_some() {
                    return Task::none();
                }
                let master = std::mem::take(&mut prompt.master);
                prompt.busy = true;
                prompt.error = None;
                self.bitwarden.ticket += 1;
                let ticket = self.bitwarden.ticket;
                return Task::perform(
                    blocking(move || bitwarden::unlock(&master)),
                    move |result| BwMsg::Opened(ticket, result).into(),
                );
            }
            BwMsg::Opened(ticket, result) => {
                if ticket != self.bitwarden.ticket {
                    return Task::none();
                }
                let Some(Modal::Bitwarden(prompt)) = &mut self.modal else {
                    return Task::none();
                };
                prompt.busy = false;
                match result {
                    Ok((session, fresh)) => {
                        let then = prompt.then;
                        self.bitwarden.session = Some(session);
                        self.bitwarden.installed = true;
                        if !fresh {
                            let text = t!("bw-offline");
                            self.info(text.clone());
                            self.bitwarden.message = Some((text, true));
                        }
                        if then.is_some() {
                            return self.bitwarden_read();
                        }
                        self.modal = None;
                        return self.bitwarden_list(false);
                    }
                    Err(e) => {
                        prompt.error = Some(errors::bitwarden(&e));
                        return iced::widget::operation::focus(MASTER_INPUT);
                    }
                }
            }
            BwMsg::Got(ticket, item, result) => {
                if ticket != self.bitwarden.ticket {
                    return Task::none();
                }
                let Some(Modal::Bitwarden(prompt)) = &mut self.modal else {
                    return Task::none();
                };
                prompt.busy = false;
                match result {
                    Ok(handoff) => {
                        let then = prompt.then;
                        self.modal = None;
                        if let Some(secret) = handoff.take() {
                            self.bitwarden.secrets.insert(item, secret);
                            return match then {
                                Some(AfterUnlock::Connect(host)) => self.continue_connect(host),
                                Some(AfterUnlock::Reconnect(tab)) => self.reconnect(tab),
                                None => Task::none(),
                            };
                        }
                    }
                    Err(e) => {
                        prompt.error = Some(errors::bitwarden(&e));
                        if e == BwError::Locked {
                            // Rouvert ou fermé ailleurs : le mot de passe est redemandé ici.
                            self.bitwarden.session = None;
                            return iced::widget::operation::focus(MASTER_INPUT);
                        }
                    }
                }
            }
            BwMsg::Listed(ticket, result) => {
                if ticket != self.bitwarden.ticket {
                    return Task::none();
                }
                self.bitwarden.listing = false;
                match result {
                    Ok(items) => self.bitwarden.items = items.into(),
                    Err(e) => {
                        if e == BwError::Locked {
                            self.bitwarden.session = None;
                            self.bitwarden.items = Arc::default();
                        }
                        let text = errors::bitwarden(&e);
                        // La section des Réglages n'est pas à l'écran depuis une fiche d'hôte.
                        if self.form.is_some() {
                            self.error(text.clone());
                        }
                        self.bitwarden.message = Some((text, true));
                    }
                }
                self.refresh_form_inherited();
            }
            BwMsg::CheckAccount => return self.check_bitwarden(),
            BwMsg::Account(result) => {
                self.bitwarden.checking = false;
                self.bitwarden.account = Some(result);
            }
            BwMsg::Closed => {}
        }
        Task::none()
    }

    pub(crate) fn bitwarden_prompt<'a>(&'a self, prompt: &'a BwPrompt) -> Element<'a, Message> {
        let t = &self.theme;
        let c = t.colors;
        let open = self.bitwarden.session.is_some();
        let mut col = column![
            text(t!("bw-open-title")).size(t.text.h4).color(c.text),
            ui::caption(
                t,
                if prompt.item.is_empty() {
                    t!("bw-open-hint")
                } else {
                    t!("bw-open-for-item", name = prompt.item.as_str())
                }
            ),
        ]
        .spacing(t.spacing.x(2.0));
        if prompt.busy {
            let doing = if open {
                t!("bw-reading")
            } else {
                t!("bw-opening")
            };
            col = col.push(text(doing).size(t.text.base).color(c.text));
        } else if !open {
            col = col.push(ui::secret_field(
                t,
                &t!("bw-master"),
                prompt.master.as_str(),
                MASTER_INPUT,
                |value| BwMsg::Input(value).into(),
                BwMsg::Submit.into(),
            ));
        }
        if let Some(error) = &prompt.error {
            col = col.push(ui::danger_box(t, error.as_str()));
        }
        let mut buttons = row![
            Space::new().width(Length::Fill),
            ui::ghost_button(t, t!("common-cancel"), Some(Message::CancelModal)),
        ]
        .spacing(t.spacing.x(1.0));
        if !open {
            let ready = !prompt.busy && !prompt.master.is_empty();
            buttons = buttons.push(ui::primary_button(
                t,
                t!("bw-open"),
                ready.then(|| BwMsg::Submit.into()),
            ));
        }
        col.push(buttons).into()
    }

    /// Réglages › Vaultwarden / Bitwarden.
    pub(crate) fn bitwarden_section(&self) -> Element<'_, Message> {
        let t = &self.theme;
        let state = &self.bitwarden;
        let line = |content: String| text(content).size(t.text.base).color(t.colors.text);
        let mut col = column![self.heading(t!("settings-section-bitwarden"), t!("bw-hint"))]
            .spacing(t.spacing.x(1.5))
            .max_width(620);
        let check = || {
            ui::secondary_button(
                t,
                t!("bw-check"),
                (!state.checking).then(|| BwMsg::CheckAccount.into()),
            )
        };
        let commands = |lines: String| {
            text(lines)
                .font(crate::fonts::MONO)
                .size(t.text.md)
                .color(t.colors.text)
        };
        let local = || {
            ui::secondary_button(
                t,
                t!("local-open"),
                self.paths.is_some().then_some(Message::OpenLocal),
            )
        };
        if !state.installed {
            col = col
                .push(line(t!("bw-missing")))
                .push(commands(install_command().to_owned()))
                .push(line(t!("bw-restart")))
                .push(row![local(), check()].spacing(t.spacing.x(1.0)));
        } else {
            match &state.account {
                None => col = col.push(line(t!("bw-checking"))),
                Some(Err(BwError::LoggedOut)) => {
                    col = col
                        .push(line(t!("bw-logged-out")))
                        .push(commands(
                            "bw config server https://vault.example.com\nbw login".to_owned(),
                        ))
                        .push(ui::caption(t, t!("bw-https")))
                        .push(row![local(), check()].spacing(t.spacing.x(1.0)));
                }
                Some(Err(e)) => {
                    col = col
                        .push(ui::danger_box(t, errors::bitwarden(e)))
                        .push(check());
                }
                Some(Ok(account)) => {
                    col = col.push(line(t!(
                        "bw-account",
                        email = account.email.as_str(),
                        server = account.server.as_str()
                    )));
                    if state.session.is_none() {
                        col = col.push(line(t!("bw-closed"))).push(ui::primary_button(
                            t,
                            t!("bw-open"),
                            Some(BwMsg::Open.into()),
                        ));
                    } else {
                        col = col
                            .push(line(if state.listing {
                                t!("bw-listing")
                            } else {
                                t!("bw-opened", count = state.items.len())
                            }))
                            .push(
                                row![
                                    ui::secondary_button(
                                        t,
                                        t!("bw-refresh"),
                                        (!state.listing).then(|| BwMsg::Refresh.into()),
                                    ),
                                    ui::secondary_button(
                                        t,
                                        t!("bw-close"),
                                        Some(BwMsg::Close.into()),
                                    ),
                                ]
                                .spacing(t.spacing.x(1.0))
                                .align_y(Alignment::Center),
                            );
                    }
                }
            }
        }
        if let Some((message, failed)) = &state.message {
            col = col.push(if *failed {
                ui::warning_box(t, message.as_str())
            } else {
                ui::success_box(t, message.as_str())
            });
        }
        col.push(ui::caption(t, t!("bw-memory"))).into()
    }
}

/// Installation de `bw` sur ce système (commandes de la documentation de Bitwarden et de winget).
fn install_command() -> &'static str {
    if cfg!(windows) {
        "winget install Bitwarden.CLI"
    } else if cfg!(target_os = "macos") {
        "brew install bitwarden-cli"
    } else {
        "npm install -g @bitwarden/cli"
    }
}

/// « mot de passe » ou « clé SSH ».
pub(crate) fn kind_label(kind: BitwardenKind) -> String {
    match kind {
        BitwardenKind::Password => t!("auth-password"),
        BitwardenKind::Key => t!("auth-key"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::tests::app;
    use crate::form::{AuthChoice, FormMessage};

    const LOGIN: &str = crate::bitwarden::tests::LOGIN;
    const KEY: &str = crate::bitwarden::tests::KEY;

    fn link(item: &str, kind: BitwardenKind) -> BitwardenItem {
        BitwardenItem {
            item: item.into(),
            name: "web".into(),
            kind,
        }
    }

    fn use_item(app: &mut App, host: u64, item: BitwardenItem) {
        let store = app.store.as_mut().unwrap();
        assert!(store.update(host, |h| h.auth = HostAuth::Bitwarden(item.clone())));
    }

    fn open(app: &mut App) {
        app.bitwarden.session = Some(crate::bitwarden::tests::session());
    }

    fn got(app: &mut App, item: &str, secret: &str) {
        let result = Ok(Handoff::new(Zeroizing::new(secret.to_owned())));
        let _ = app.bitwarden_update(BwMsg::Got(app.bitwarden.ticket, item.into(), result));
    }

    fn prompt(app: &App) -> &BwPrompt {
        match &app.modal {
            Some(Modal::Bitwarden(prompt)) => prompt,
            _ => panic!("fenêtre du coffre attendue"),
        }
    }

    #[test]
    fn a_connection_opens_the_vault_reads_the_item_then_goes_on() {
        let mut app = app();
        use_item(&mut app, 4, link(LOGIN, BitwardenKind::Password));
        let _ = app.continue_connect(4);
        assert!(!prompt(&app).busy, "mot de passe maître attendu");
        assert!(app.tabs.is_empty());

        // Mauvais mot de passe : la fenêtre reste, et rien n'est gardé.
        let _ = app.bitwarden_update(BwMsg::Input("faux".into()));
        let _ = app.bitwarden_update(BwMsg::Submit);
        assert!(prompt(&app).busy && prompt(&app).master.is_empty());
        let ticket = app.bitwarden.ticket;
        let _ = app.bitwarden_update(BwMsg::Opened(ticket, Err(BwError::WrongPassword)));
        assert!(prompt(&app).error.is_some() && !prompt(&app).busy);

        // Bon mot de passe : l'élément est lu sans autre question, puis l'onglet s'ouvre.
        let session = crate::bitwarden::tests::session();
        let _ = app.bitwarden_update(BwMsg::Opened(ticket, Ok((session, true))));
        assert!(prompt(&app).busy);
        got(&mut app, LOGIN, "hunter2");
        assert!(app.modal.is_none());
        assert_eq!(app.tabs.len(), 1);

        // Secret gardé en mémoire : deuxième connexion et reconnexion sans rien demander.
        let _ = app.continue_connect(4);
        assert_eq!(app.tabs.len(), 2);
        assert!(app.secret_without_prompt(4).is_some());

        // Verrouillage : plus rien en mémoire.
        let _ = app.lock();
        assert!(!app.bitwarden_open() && app.bitwarden.secrets.is_empty());
        assert!(app.secret_without_prompt(4).is_none());
    }

    #[test]
    fn a_cancelled_or_late_answer_is_thrown_away() {
        let mut app = app();
        use_item(&mut app, 4, link(LOGIN, BitwardenKind::Password));
        open(&mut app);
        let _ = app.continue_connect(4);
        let ticket = app.bitwarden.ticket;
        let _ = app.update(Message::CancelModal);
        assert!(app.modal.is_none());
        let late = Ok(Handoff::new(Zeroizing::new("hunter2".to_owned())));
        let _ = app.bitwarden_update(BwMsg::Got(ticket, LOGIN.into(), late));
        assert!(app.tabs.is_empty() && app.bitwarden.secrets.is_empty());
    }

    #[test]
    fn a_vault_closed_elsewhere_is_asked_again() {
        let mut app = app();
        use_item(&mut app, 4, link(LOGIN, BitwardenKind::Password));
        open(&mut app);
        let _ = app.continue_connect(4);
        let ticket = app.bitwarden.ticket;
        let _ = app.bitwarden_update(BwMsg::Got(ticket, LOGIN.into(), Err(BwError::Locked)));
        assert!(!app.bitwarden_open() && prompt(&app).error.is_some());
        assert!(prompt(&app).then().is_some(), "la connexion reprendra");

        // Élément disparu : le coffre reste ouvert, seul « Annuler » reste.
        open(&mut app);
        let _ = app.bitwarden_read();
        let ticket = app.bitwarden.ticket;
        let _ = app.bitwarden_update(BwMsg::Got(ticket, LOGIN.into(), Err(BwError::NotFound)));
        assert!(app.bitwarden_open() && prompt(&app).error.is_some());
    }

    #[test]
    fn a_jump_host_uses_its_own_item() {
        let mut app = app();
        use_item(&mut app, 1, link(LOGIN, BitwardenKind::Password));
        use_item(&mut app, 2, link(KEY, BitwardenKind::Key));
        open(&mut app);
        assert_eq!(app.start_chain(2), Ok(1));
        let _ = app.continue_connect(1);
        assert!(app.chain_pending(2), "le parcours attend la lecture");
        got(&mut app, LOGIN, "du rebond");
        assert!(app.tabs.is_empty(), "rebond franchi, cible à vérifier");
        let _ = app.continue_connect(2);
        got(&mut app, KEY, "de la cible");
        assert_eq!(app.tabs.len(), 1);
        let (secret, jumps) = app.tabs[0].secret.take_all();
        assert_eq!(secret.unwrap().as_str(), "de la cible");
        assert_eq!(jumps[0].as_ref().unwrap().as_str(), "du rebond");
    }

    #[test]
    fn the_host_form_picks_an_item_and_saves_no_secret() {
        let mut app = app();
        open(&mut app);
        let ticket = app.bitwarden.ticket;
        let item = |id: &str, name: &str, reprompt| Item {
            id: id.into(),
            name: name.into(),
            user: "admin".into(),
            kind: BitwardenKind::Password,
            reprompt,
        };
        let list = vec![item(LOGIN, "Serveur web", false), item(KEY, "Gardé", true)];
        let _ = app.bitwarden_update(BwMsg::Listed(ticket, Ok(list)));
        let _ = app.update(Message::EditHost(4));
        let _ = app.update(Message::Form(FormMessage::Auth(AuthChoice::Bitwarden)));
        let form = app.form.as_ref().unwrap();
        assert!(form.to_host().is_none(), "aucun élément choisi");
        // Un élément protégé par une nouvelle saisie ne se choisit pas.
        let _ = app.update(Message::Form(FormMessage::BitwardenItem(KEY.into())));
        assert!(app.form.as_ref().unwrap().to_host().is_none());
        let _ = app.update(Message::Form(FormMessage::BitwardenItem(LOGIN.into())));
        let host = app.form.as_ref().unwrap().to_host().unwrap();
        let wanted = BitwardenItem {
            name: "Serveur web".into(),
            ..link(LOGIN, BitwardenKind::Password)
        };
        assert_eq!(host.auth, HostAuth::Bitwarden(wanted));
        let _ = app.update(Message::Form(FormMessage::Save));
        assert!(app.form.is_none());
        let file = std::fs::read_to_string(app.paths.as_ref().unwrap().hosts_file.clone());
        let file = file.unwrap();
        assert!(file.contains("method = \"bitwarden\"") && file.contains(LOGIN));
    }
}
