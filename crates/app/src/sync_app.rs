//! Synchronisation dans l'app (étape 42) : quand elle part, comment son résultat s'applique,
//! première connexion d'une machine. L'écran est dans `sync_view.rs`, le moteur dans
//! `sync_engine.rs`.
//!
//! Le trousseau doit être ouvert : c'est lui qui garde le jeton et le code, et sans ses secrets
//! un envoi les ferait passer pour supprimés. Le verrouillage abandonne donc la demande en
//! cours. Un résultat s'applique quand rien n'est en train d'être modifié, sans toucher aux
//! sessions ouvertes, et la version commune s'écrit en dernier (voir `sync_engine.rs`).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use iced::Task;
use roselet_core::{HostData, HostStore, Zeroizing};
use roselet_plugin::Approvals;
use roselet_vault::{SyncAccount, SyncCode, Vault};

use crate::app::{App, Message};
use crate::locking::{Handoff, VaultState};
use crate::settings::Settings;
use crate::storage::now_secs;
use crate::sync::{Renumbered, adopt, backup, merge, renumber};
use crate::sync_client::{Client, Remote, ServerError, UrlProblem, Version, check_url};
use crate::sync_engine::{self, SyncError, Synced};
use crate::transfer::Bundle;
use crate::{errors, t};

/// Rythme des vérifications (voir [`App::sync_tick`]).
pub(crate) const TICK: Duration = Duration::from_secs(5);
/// Attente après un changement : une saisie en plusieurs fois part en un seul envoi.
const SETTLE: Duration = Duration::from_secs(4);
const EVERY: Duration = Duration::from_secs(5 * 60);
/// Après un échec passager (serveur injoignable).
const RETRY: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub enum SyncMsg {
    // Première connexion de cette machine
    Url(String),
    Token(String),
    Connect,
    /// Le serveur a répondu ; vrai s'il ne garde encore rien.
    Connected(u64, Result<bool, SyncError>),
    CodeKept(bool),
    CodeInput(String),
    CheckCode,
    CodeChecked(u64, Result<Handoff<Bundle>, SyncError>),
    /// Confirmé : le message `Join` suit, le temps que la fenêtre montre l'attente.
    Confirm,
    Join(u64),
    Cancel,
    // En service
    Now,
    Done(u64, Result<Handoff<Outcome>, SyncError>),
    Apply,
    Tick(Instant),
    Master(String),
    ShowCode,
    HideCode,
    CopyCode,
    AskStop(bool),
    Stop,
    // Retour en arrière
    AsideTake(usize),
    AsideDrop(usize),
    Versions,
    VersionsRead(u64, Result<Vec<Version>, SyncError>),
    AskRevert(Option<u64>),
    Revert(u64),
    Reverted(u64, Result<(), SyncError>),
}

impl From<SyncMsg> for Message {
    fn from(message: SyncMsg) -> Self {
        Message::Sync(message)
    }
}

/// Synchronisation finie côté serveur, à appliquer ici. Pas de `Debug` : elle porte des secrets.
pub struct Outcome {
    /// Ce qui a été envoyé, pour reporter ce qui a changé ici pendant ce temps.
    mine: Bundle,
    synced: Option<Synced>,
}

/// Résultat déjà en mémoire, dont le trousseau est en cours d'écriture.
struct Finishing {
    known: Vec<roselet_core::KnownKey>,
    base: Option<Vec<u8>>,
}

#[derive(Default)]
pub struct SyncState {
    /// Dernier numéro donné : une réponse qui n'a pas le numéro attendu est jetée.
    ticket: u64,
    running: Option<u64>,
    waiting: Option<Outcome>,
    finishing: Option<Finishing>,
    /// Dernier changement d'ici, pas encore envoyé.
    changed: Option<Instant>,
    /// Fin de la dernière tentative.
    checked: Option<Instant>,
    /// Dernière synchronisation réussie (secondes Unix).
    pub(crate) last: Option<u64>,
    pub(crate) problem: Option<SyncError>,
}

impl SyncState {
    fn next(&mut self) -> u64 {
        self.ticket += 1;
        self.ticket
    }

    pub(crate) fn busy(&self) -> bool {
        self.running.is_some() || self.waiting.is_some() || self.finishing.is_some()
    }

    /// Quelque chose a changé ici : partira dans quelques secondes.
    pub(crate) fn touch(&mut self) {
        self.changed = Some(Instant::now());
    }

    /// Trousseau fermé ou synchronisation arrêtée : la demande en cours est abandonnée. Ce qui
    /// est déjà en mémoire (`finishing`) finit de s'écrire.
    pub(crate) fn abandon(&mut self) {
        self.running = None;
        self.waiting = None;
    }

    /// Faut-il synchroniser maintenant ?
    fn due(&self, now: Instant) -> bool {
        let since = |at: Instant| now.saturating_duration_since(at);
        if self.busy() {
            return false;
        }
        match &self.problem {
            Some(problem) if !problem.is_passing() => false,
            Some(_) => self.checked.is_none_or(|at| since(at) >= RETRY),
            None => {
                self.changed.is_some_and(|at| since(at) >= SETTLE)
                    || self.checked.is_none_or(|at| since(at) >= EVERY)
            }
        }
    }
}

/// Ce que la première synchronisation va faire, montré avant toute écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Preview {
    /// Hôtes à ajouter ici, à envoyer aux autres machines, présents des deux côtés.
    pub hosts: [usize; 3],
    pub snippets: [usize; 3],
    /// Valeurs différentes des deux côtés : celles du serveur gagnent.
    pub aside: usize,
    /// D'anciens identifiants vont changer : aucune connexion ne doit être ouverte.
    pub renumber: bool,
}

/// Étape de la première connexion.
#[derive(Default)]
pub(crate) enum Step {
    #[default]
    Address,
    /// Serveur vide : code créé ici, à garder.
    NewCode { code: SyncCode, kept: bool },
    /// Serveur déjà utilisé : code d'une autre machine à saisir.
    AskCode { input: Zeroizing<String> },
    Preview {
        code: SyncCode,
        theirs: Box<Bundle>,
        preview: Preview,
    },
}

/// Section Réglages › Synchronisation. `Default` = rien de saisi ; remise à zéro au verrouillage
/// et quand on change de section.
#[derive(Default)]
pub struct SyncPage {
    pub(crate) url: String,
    pub(crate) token: Zeroizing<String>,
    pub(crate) step: Step,
    /// Réponse attendue (son numéro) : les boutons sont désactivés.
    pub(crate) wait: Option<u64>,
    pub(crate) message: Option<(String, bool)>,
    /// Mot de passe maître retapé pour voir le code.
    pub(crate) master: Zeroizing<String>,
    pub(crate) shown: Option<SyncCode>,
    pub(crate) stopping: bool,
    pub(crate) versions: Option<Vec<Version>>,
    pub(crate) reverting: Option<u64>,
}

impl SyncPage {
    /// Connexion au serveur en cours de saisie, que changer de section effacerait.
    pub(crate) fn in_progress(&self) -> bool {
        !matches!(self.step, Step::Address)
            || self.wait.is_some()
            || !(self.url.is_empty() && self.token.is_empty() && self.master.is_empty())
    }
}

/// Police du terminal : propre à chaque machine, une police absente ici repasserait partout à
/// celle par défaut.
fn without_font(mut settings: Settings) -> Settings {
    settings.terminal_font = Settings::default().terminal_font;
    settings
}

fn client(url: &str, token: &str) -> Result<Client, SyncError> {
    Client::new(url, token).map_err(|_| SyncError::Local(t!("sync-bad-url")))
}

/// Une synchronisation entière avec le vrai serveur (bloquant).
fn run(account: &SyncAccount, file: &Path, mine: Bundle) -> Result<Outcome, SyncError> {
    let client = client(&account.url, &account.token)?;
    let base = read_base(file, account)?;
    let synced = sync_engine::sync(&client, &account.code, base.as_ref(), &mine)?;
    Ok(Outcome { mine, synced })
}

fn read_base(file: &Path, account: &SyncAccount) -> Result<Option<Bundle>, SyncError> {
    sync_engine::read_base(file, &account.code).map_err(|e| SyncError::Local(e.to_string()))
}

/// Lance `job` hors du fil de l'interface.
fn ask<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, SyncError> + Send + 'static,
    then: impl FnOnce(Result<T, SyncError>) -> SyncMsg + Send + 'static,
) -> Task<Message> {
    Task::perform(
        async move {
            tokio::task::spawn_blocking(job)
                .await
                .unwrap_or_else(|e| Err(SyncError::Local(e.to_string())))
        },
        move |result| then(result).into(),
    )
}

fn later(delay: Duration, message: SyncMsg) -> Task<Message> {
    Task::perform(async move { tokio::time::sleep(delay).await }, move |()| {
        message.into()
    })
}

/// [à ajouter ici, à envoyer, communs]
fn compare(mine: HashSet<u64>, theirs: HashSet<u64>) -> [usize; 3] {
    [
        theirs.difference(&mine).count(),
        mine.difference(&theirs).count(),
        mine.intersection(&theirs).count(),
    ]
}

impl App {
    fn sync_page(&mut self) -> Option<&mut SyncPage> {
        self.settings_page.as_mut().map(|p| &mut p.sync)
    }

    fn sync_file(&self) -> Option<PathBuf> {
        let paths = self.paths.as_ref()?;
        Some(paths.vault_file.with_file_name("sync.age"))
    }

    fn sync_account(&self) -> Option<&SyncAccount> {
        self.vault.vault()?.sync_account()
    }

    /// Une synchronisation automatique est possible : la minuterie tourne.
    pub(crate) fn wants_sync_tick(&self) -> bool {
        self.sync_account().is_some()
    }

    /// Ce qui part d'ici ; échoue trousseau fermé (ses secrets paraîtraient supprimés).
    fn sync_bundle(&self) -> Result<Bundle, SyncError> {
        let store = self
            .store
            .as_ref()
            .map_err(|e| SyncError::Local(e.clone()))?;
        let vault = self.vault.vault();
        let vault = vault.ok_or_else(|| SyncError::Local(t!("sync-keychain-closed")))?;
        self.gather(store, vault)
    }

    fn gather(&self, store: &HostStore, vault: &Vault) -> Result<Bundle, SyncError> {
        let known = self.paths.as_ref().map(|p| p.known_hosts());
        let bundle = Bundle::gather(store, Some(vault), &self.settings, known.as_ref());
        let mut bundle = bundle.map_err(SyncError::Local)?;
        bundle.settings = without_font(bundle.settings);
        Ok(bundle)
    }

    pub(crate) fn sync_update(&mut self, message: SyncMsg) -> Task<Message> {
        match message {
            SyncMsg::Now => {
                if let Some(page) = self.sync_page() {
                    page.message = None;
                }
                return self.start_sync();
            }
            SyncMsg::Done(ticket, result) => return self.sync_done(ticket, result),
            SyncMsg::Apply => return self.apply_sync(),
            SyncMsg::Tick(now) => {
                if self.wants_sync_tick() && self.sync.due(now) {
                    return self.start_sync();
                }
            }
            SyncMsg::Stop => return self.stop_sync(),
            SyncMsg::AsideTake(index) => return self.take_aside(index),
            SyncMsg::AsideDrop(index) => return self.drop_aside(index),
            message => return self.sync_page_update(message),
        }
        Task::none()
    }

    // --- En service ---------------------------------------------------------------------

    /// Lance une synchronisation si la machine est reliée à un serveur et le trousseau ouvert.
    pub(crate) fn start_sync(&mut self) -> Task<Message> {
        let (Some(account), Some(file)) = (self.sync_account().cloned(), self.sync_file()) else {
            return Task::none();
        };
        if self.sync.busy() {
            // Repris par la minuterie, une fois celle-ci finie.
            self.sync.touch();
            return Task::none();
        }
        self.sync.changed = None;
        let mine = match self.sync_bundle() {
            Ok(mine) => mine,
            Err(error) => {
                self.sync_failed(error);
                return Task::none();
            }
        };
        let ticket = self.sync.next();
        self.sync.running = Some(ticket);
        ask(
            move || run(&account, &file, mine).map(Handoff::new),
            move |result| SyncMsg::Done(ticket, result),
        )
    }

    fn sync_done(
        &mut self,
        ticket: u64,
        result: Result<Handoff<Outcome>, SyncError>,
    ) -> Task<Message> {
        if self.sync.running != Some(ticket) {
            return Task::none();
        }
        self.sync.running = None;
        match result.map(|handoff| handoff.take()) {
            Ok(Some(outcome)) if outcome.synced.is_some() => {
                self.sync.waiting = Some(outcome);
                self.apply_sync()
            }
            Ok(_) => {
                self.sync_succeeded();
                Task::none()
            }
            Err(error) => {
                self.sync_failed(error);
                Task::none()
            }
        }
    }

    fn sync_succeeded(&mut self) {
        self.sync.checked = Some(Instant::now());
        self.sync.last = Some(now_secs());
        self.sync.problem = None;
    }

    fn sync_failed(&mut self, error: SyncError) {
        self.sync.checked = Some(Instant::now());
        // Ce qui arrête la synchronisation s'annonce une fois ; un serveur injoignable non.
        if !error.is_passing() && self.sync.problem.as_ref() != Some(&error) {
            self.error(t!("sync-stopped", error = errors::sync(&error)));
        }
        self.sync.problem = Some(error);
    }

    /// Quelque chose est en cours de modification, que le résultat changerait sous les doigts :
    /// un formulaire enregistré ensuite écraserait ce qu'une autre machine vient d'envoyer.
    fn is_editing(&self) -> bool {
        self.form.is_some()
            || self.modal.is_some()
            || self.snippets.draft.is_some()
            || self.tunnels.form.is_some()
            || self.create_vault.is_some()
            || self.settings_page.as_ref().is_some_and(|page| {
                page.transfer.has_preview() || !matches!(page.sync.step, Step::Address)
            })
    }

    /// Un tunnel en marche est désigné par son rang : ses voisins ne doivent pas bouger.
    fn moves_running_tunnels(&self, list: &HostData) -> bool {
        let tunnels = |id: u64| {
            let host = list.hosts.iter().find(|h| h.id == id);
            host.map(|h| h.tunnels.as_slice()).unwrap_or_default()
        };
        let Ok(store) = &self.store else {
            return false;
        };
        self.tunnels.links.keys().any(|&id| {
            store
                .raw(id)
                .is_some_and(|host| host.tunnels.as_slice() != tunnels(id))
        })
    }

    /// Applique le résultat en attente dès que possible.
    fn apply_sync(&mut self) -> Task<Message> {
        let Some(synced) = self.sync.waiting.as_ref().and_then(|o| o.synced.as_ref()) else {
            return Task::none();
        };
        if self.save_queue.busy() {
            return later(Duration::from_millis(200), SyncMsg::Apply);
        }
        if self.is_editing() || self.moves_running_tunnels(&synced.merged.bundle.list) {
            return later(Duration::from_secs(1), SyncMsg::Apply);
        }
        let Some(outcome) = self.sync.waiting.take() else {
            return Task::none();
        };
        match self.adopt_outcome(outcome) {
            Ok(tasks) => tasks,
            Err(error) => {
                self.sync_failed(error);
                Task::none()
            }
        }
    }

    /// Prend le résultat en mémoire et lance l'écriture du trousseau ; la suite est dans
    /// [`App::sync_saved`].
    fn adopt_outcome(&mut self, outcome: Outcome) -> Result<Task<Message>, SyncError> {
        let Some(synced) = outcome.synced else {
            return Ok(Task::none());
        };
        let now = self.sync_bundle()?;
        let merged = sync_engine::catch_up(&outcome.mine, &now, synced.merged)?;
        let aside = merged.aside.len();
        let mut tasks = Vec::new();
        if aside > 0 || !sync_engine::same(&merged.bundle, &now) {
            let (Ok(store), VaultState::Unlocked(vault)) = (&mut self.store, &mut self.vault)
            else {
                return Ok(Task::none());
            };
            let before: Vec<u64> = store.export().hosts.iter().map(|h| h.id).collect();
            let old = |vault: &Vault, id| (id, vault.get(id));
            let secrets: Vec<_> = self.remembered.keys().map(|&id| old(vault, id)).collect();
            let actions: Vec<_> = self
                .remembered_actions
                .keys()
                .map(|&id| (id, vault.action(id)))
                .collect();
            // L'écriture est refaite par la file, avec l'état le plus récent.
            let _ = adopt(&merged.bundle, merged.aside, store, vault)
                .map_err(|e| SyncError::Local(errors::vault(&e)))?;
            // Un secret mémorisé pour la session passe avant le trousseau : oublié s'il a changé.
            for (id, old) in secrets {
                if vault.get(id) != old {
                    self.remembered.remove(&id);
                }
            }
            for (id, old) in actions {
                if vault.action(id) != old {
                    self.remembered_actions.remove(&id);
                }
            }
            let gone: Vec<u64> = before
                .into_iter()
                .filter(|&id| store.raw(id).is_none())
                .collect();
            for id in gone {
                if self.selected == Some(id) {
                    self.selected = None;
                }
                tasks.push(self.forget_deleted_host(id));
            }
            if merged.bundle.settings != now.settings {
                let mut settings = merged.bundle.settings.clone();
                settings.terminal_font = self.settings.terminal_font.clone();
                tasks.push(self.apply_settings(settings));
            } else {
                self.refresh_highlights();
            }
            self.resize_tabs();
        }
        if aside > 0 {
            self.info(t!("sync-aside-notice", count = aside));
        }
        // Toujours, même sans changement ici : une écriture précédente a pu échouer, et la
        // version commune ne doit jamais être en avance sur les fichiers.
        self.sync.finishing = Some(Finishing {
            known: merged.bundle.known_keys(),
            base: synced.base,
        });
        tasks.push(self.request_vault_save());
        if !self.save_queue.busy() {
            self.sync.finishing = None;
            return Err(SyncError::Local(t!("sync-not-saved")));
        }
        Ok(Task::batch(tasks))
    }

    /// Le trousseau vient d'être écrit (ou pas) : liste d'hôtes, réglages, clés de serveur, et
    /// en dernier la version commune.
    pub(crate) fn sync_saved(&mut self, result: &Result<(), String>) {
        let Some(done) = self.sync.finishing.take() else {
            return;
        };
        match result.clone().and_then(|()| self.finish_sync(&done)) {
            Ok(()) => self.sync_succeeded(),
            Err(error) => self.sync_failed(SyncError::Local(error)),
        }
    }

    fn finish_sync(&mut self, done: &Finishing) -> Result<(), String> {
        self.save_store()?;
        if let Some(path) = &self.settings_path {
            self.settings.save(path).map_err(|e| e.to_string())?;
        }
        if let Some(paths) = &self.paths {
            let known = paths.known_hosts();
            let _ = known.merge(&done.known).map_err(|e| errors::core(&e))?;
        }
        if let (Some(base), Some(file)) = (&done.base, self.sync_file()) {
            sync_engine::write_base(&file, base).map_err(|e| errors::vault(&e))?;
        }
        Ok(())
    }

    /// Ne synchronise plus cette machine : rien d'autre n'est supprimé, ni ici ni ailleurs.
    fn stop_sync(&mut self) -> Task<Message> {
        let VaultState::Unlocked(vault) = &mut self.vault else {
            return Task::none();
        };
        if vault.set_sync_account(None).is_err() {
            return Task::none();
        }
        self.sync.abandon();
        // La suite s'écrit, sauf la version commune : elle ne servirait plus.
        if let Some(done) = &mut self.sync.finishing {
            done.base = None;
        }
        self.sync.last = None;
        self.sync.problem = None;
        self.sync.changed = None;
        self.sync.checked = None;
        let forgotten = self.forget_base();
        if let Some(page) = self.sync_page() {
            *page = SyncPage::default();
            page.message = Some(match forgotten {
                Ok(()) => (t!("sync-stopped-here"), false),
                Err(error) => (error, true),
            });
        }
        self.request_vault_save()
    }

    fn forget_base(&self) -> Result<(), String> {
        match self.sync_file().map(std::fs::remove_file) {
            Some(Err(e)) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }

    // --- Première connexion ---------------------------------------------------------------

    fn sync_page_update(&mut self, message: SyncMsg) -> Task<Message> {
        let ticket = self.sync.next();
        let account = self.sync_account().cloned();
        let master = |typed: &str| {
            let vault = self.vault.vault();
            vault.is_some_and(|vault| vault.verify_master(typed))
        };
        let master_ok = match &message {
            SyncMsg::ShowCode => self
                .settings_page
                .as_ref()
                .is_some_and(|p| master(&p.sync.master)),
            _ => false,
        };
        let file = self.sync_file();
        let Some(page) = self.sync_page() else {
            return Task::none();
        };
        match message {
            SyncMsg::Url(url) => page.url = url,
            SyncMsg::Token(token) => page.token = Zeroizing::new(token),
            SyncMsg::Connect => {
                if page.wait.is_some() {
                    return Task::none();
                }
                page.message = None;
                let url = match check_url(&page.url) {
                    Ok(url) => url,
                    Err(problem) => {
                        let text = match problem {
                            UrlProblem::Invalid => t!("sync-bad-url"),
                            UrlProblem::NotEncrypted => t!("sync-not-encrypted"),
                        };
                        page.message = Some((text, true));
                        return Task::none();
                    }
                };
                let token = Zeroizing::new(page.token.trim().to_owned());
                if token.is_empty() {
                    page.message = Some((t!("sync-no-token"), true));
                    return Task::none();
                }
                page.url.clone_from(&url);
                page.token = token.clone();
                page.wait = Some(ticket);
                return ask(
                    move || Ok(client(&url, &token)?.versions()?.is_empty()),
                    move |result| SyncMsg::Connected(ticket, result),
                );
            }
            SyncMsg::Connected(ticket, result) => {
                if page.wait != Some(ticket) {
                    return Task::none();
                }
                page.wait = None;
                match result {
                    Ok(true) => {
                        page.step = Step::NewCode {
                            code: SyncCode::random(),
                            kept: false,
                        }
                    }
                    Ok(false) => {
                        page.step = Step::AskCode {
                            input: Zeroizing::default(),
                        };
                        return iced::widget::operation::focus(CODE_INPUT);
                    }
                    Err(error) => page.message = Some((errors::sync(&error), true)),
                }
            }
            SyncMsg::CodeKept(on) => {
                if let Step::NewCode { kept, .. } = &mut page.step {
                    *kept = on;
                }
            }
            SyncMsg::CodeInput(text) => {
                if let Step::AskCode { input } = &mut page.step {
                    *input = Zeroizing::new(text);
                }
            }
            SyncMsg::CheckCode => {
                let Step::AskCode { input } = &page.step else {
                    return Task::none();
                };
                if page.wait.is_some() {
                    return Task::none();
                }
                let Some(code) = SyncCode::parse(input) else {
                    page.message = Some((t!("sync-bad-code"), true));
                    return Task::none();
                };
                page.message = None;
                page.wait = Some(ticket);
                let (url, token) = (page.url.clone(), page.token.clone());
                return ask(
                    move || {
                        let client = client(&url, &token)?;
                        let found = sync_engine::fetch(&client, &code, None)?;
                        // Le serveur gardait une version à l'étape d'avant.
                        let (bundle, _) = found.ok_or(ServerError::NotRoselet)?;
                        Ok(Handoff::new(bundle))
                    },
                    move |result| SyncMsg::CodeChecked(ticket, result),
                );
            }
            SyncMsg::CodeChecked(ticket, result) => {
                if page.wait != Some(ticket) {
                    return Task::none();
                }
                page.wait = None;
                let theirs = result.map(|handoff| handoff.take());
                self.show_preview(theirs);
            }
            SyncMsg::Confirm => {
                let ready = match &page.step {
                    Step::NewCode { kept, .. } => *kept,
                    Step::Preview { .. } => true,
                    _ => false,
                };
                if ready && page.wait.is_none() {
                    page.message = None;
                    page.wait = Some(ticket);
                    return later(Duration::from_millis(100), SyncMsg::Join(ticket));
                }
            }
            SyncMsg::Join(ticket) => {
                if page.wait == Some(ticket) {
                    return self.join(ticket);
                }
            }
            SyncMsg::Cancel => {
                page.step = Step::Address;
                page.wait = None;
                page.message = None;
            }
            SyncMsg::Master(text) => page.master = Zeroizing::new(text),
            SyncMsg::ShowCode => {
                page.master = Zeroizing::default();
                if master_ok {
                    page.message = None;
                    page.shown = account.map(|a| a.code);
                } else {
                    page.message = Some((t!("settings-master-wrong"), true));
                }
            }
            SyncMsg::HideCode => page.shown = None,
            SyncMsg::CopyCode => {
                let code = match (&page.step, &page.shown) {
                    (Step::NewCode { code, .. }, _) | (_, Some(code)) => code,
                    _ => return Task::none(),
                };
                return iced::clipboard::write(code.grouped().to_string());
            }
            SyncMsg::AskStop(on) => page.stopping = on,
            SyncMsg::Versions => {
                let Some(account) = account else {
                    return Task::none();
                };
                if page.wait.is_some() {
                    return Task::none();
                }
                page.wait = Some(ticket);
                page.message = None;
                page.reverting = None;
                return ask(
                    move || Ok(client(&account.url, &account.token)?.versions()?),
                    move |result| SyncMsg::VersionsRead(ticket, result),
                );
            }
            SyncMsg::VersionsRead(ticket, result) => {
                if page.wait != Some(ticket) {
                    return Task::none();
                }
                page.wait = None;
                match result {
                    Ok(versions) => page.versions = Some(versions),
                    Err(error) => page.message = Some((errors::sync(&error), true)),
                }
            }
            SyncMsg::AskRevert(version) => page.reverting = version,
            SyncMsg::Revert(version) => {
                let (Some(account), Some(file)) = (account, file) else {
                    return Task::none();
                };
                if page.wait.is_some() {
                    return Task::none();
                }
                page.wait = Some(ticket);
                page.reverting = None;
                page.message = None;
                return ask(
                    move || {
                        let seen = read_base(&file, &account)?.map_or(0, |b| b.sync_version);
                        let client = client(&account.url, &account.token)?;
                        sync_engine::revert(&client, &account.code, version, seen)
                    },
                    move |result| SyncMsg::Reverted(ticket, result),
                );
            }
            SyncMsg::Reverted(ticket, result) => {
                if page.wait != Some(ticket) {
                    return Task::none();
                }
                page.wait = None;
                page.versions = None;
                page.message = Some(match &result {
                    Ok(()) => (t!("sync-reverted"), false),
                    Err(error) => (errors::sync(error), true),
                });
                if result.is_ok() {
                    // Occupé : la minuterie prendra la suite.
                    return self.start_sync();
                }
            }
            _ => {}
        }
        Task::none()
    }

    fn show_preview(&mut self, theirs: Result<Option<Bundle>, SyncError>) {
        let result = theirs.and_then(|theirs| {
            let theirs = theirs.ok_or(ServerError::NotRoselet)?;
            Ok((self.preview(&theirs)?, theirs))
        });
        let Some(page) = self.sync_page() else {
            return;
        };
        let code = match &page.step {
            Step::AskCode { input } => SyncCode::parse(input),
            _ => None,
        };
        match (result, code) {
            (Ok((preview, theirs)), Some(code)) => {
                page.step = Step::Preview {
                    code,
                    theirs: Box::new(theirs),
                    preview,
                }
            }
            (Err(error), _) => page.message = Some((errors::sync(&error), true)),
            // Code modifié pendant la vérification.
            (Ok(_), None) => page.message = Some((t!("sync-bad-code"), true)),
        }
    }

    /// Joue la première fusion sur une copie.
    fn preview(&self, theirs: &Bundle) -> Result<Preview, SyncError> {
        let mut store = self.store.clone().map_err(SyncError::Local)?;
        let vault = self.vault.vault();
        let vault = vault.ok_or_else(|| SyncError::Local(t!("sync-keychain-closed")))?;
        let ids = store.renumber(Some(&theirs.list));
        let vault = vault.renumbered(&ids.hosts, &ids.secrets, false);
        let mine = self.gather(&store, &vault)?;
        let merged = merge(None, &mine, theirs)?;
        let hosts = |b: &Bundle| b.list.hosts.iter().map(|h| h.id).collect();
        let snippets = |b: &Bundle| b.list.snippets.iter().map(|s| s.id).collect();
        Ok(Preview {
            hosts: compare(hosts(&mine), hosts(theirs)),
            snippets: compare(snippets(&mine), snippets(theirs)),
            aside: merged.aside.len(),
            renumber: !ids.is_empty(),
        })
    }

    /// Une connexion ouverte garde l'identifiant de son hôte.
    fn has_connections(&self) -> bool {
        self.tabs.iter().any(|tab| tab.connection.host_id != 0)
            || !self.sftp_tabs.is_empty()
            || !self.tunnels.links.is_empty()
            || !self.probing.is_empty()
            || !self.opening.is_empty()
            || self.chain.is_some()
            || self.is_closing()
    }

    /// Relie cette machine au serveur, puis lance la première synchronisation. Bloque
    /// l'interface une à deux secondes si d'anciens identifiants sont à remplacer : une seule
    /// fois, et rien ne peut changer pendant ce temps.
    fn join(&mut self, ticket: u64) -> Task<Message> {
        if self.save_queue.busy() {
            return later(Duration::from_millis(200), SyncMsg::Join(ticket));
        }
        let result = self.link();
        let Some(page) = self.sync_page() else {
            return Task::none();
        };
        page.wait = None;
        match result {
            Ok(warnings) => {
                let failed = !warnings.is_empty();
                let mut lines = vec![t!("sync-linked")];
                lines.extend(warnings);
                *page = SyncPage {
                    message: Some((lines.join("\n"), failed)),
                    ..SyncPage::default()
                };
                let save = self.request_vault_save();
                self.sync.problem = None;
                Task::batch([save, self.start_sync()])
            }
            Err(error) => {
                page.message = Some((error, true));
                Task::none()
            }
        }
    }

    /// Remplace les anciens identifiants, copie les fichiers et retient le serveur. En cas
    /// d'échec, rien n'a changé. Renvoie ce qui n'est pas grave mais reste à dire.
    fn link(&mut self) -> Result<Vec<String>, String> {
        let page = self.settings_page.as_ref().map(|p| &p.sync);
        let page = page.ok_or_else(String::new)?;
        let (code, known) = match &page.step {
            Step::NewCode { code, .. } => (code.clone(), None),
            Step::Preview { code, theirs, .. } => (code.clone(), Some(&theirs.list)),
            _ => return Err(String::new()),
        };
        let account = SyncAccount {
            url: page.url.clone(),
            token: page.token.clone(),
            code,
        };
        let store = self.store.clone()?;
        let vault = self.vault.vault();
        let vault = vault.ok_or_else(|| t!("sync-keychain-closed"))?;
        let mut warnings = Vec::new();
        if store.clone().renumber(known).is_empty() {
            self.forget_base()?;
            if known.is_some() {
                for file in [store.path(), vault.path()] {
                    backup(file).map_err(|e| t!("sync-backup-failed", error = e.to_string()))?;
                }
            }
        } else {
            if self.has_connections() {
                return Err(t!("sync-close-sessions"));
            }
            if let Err(error) = &self.plugins.approvals {
                return Err(error.clone());
            }
            self.forget_base()?;
            let file = self.plugins.approvals_file.clone();
            // Relu plutôt que retiré de l'app : un échec laisse tout en place.
            let approvals = Approvals::load(&file)?;
            let done = renumber(store, vault, approvals, known)?;
            warnings = self.take_renumbered(done);
        }
        if let VaultState::Unlocked(vault) = &mut self.vault {
            let _ = vault
                .set_sync_account(Some(account))
                .map_err(|e| errors::vault(&e))?;
        }
        Ok(warnings)
    }

    /// Prend les nouveaux identifiants ; tout ce qui retenait les anciens est oublié.
    fn take_renumbered(&mut self, done: Renumbered) -> Vec<String> {
        self.store = Ok(done.store);
        self.vault = VaultState::Unlocked(Box::new(done.vault));
        self.selected = None;
        self.menu = None;
        self.remembered.clear();
        self.remembered_actions.clear();
        self.remembered_sudo.clear();
        self.exec_opening.clear();
        self.tunnel_opening.clear();
        self.tunnels.runs.clear();
        self.tunnels.selected = None;
        self.docker.links.clear();
        self.docker.opening.clear();
        self.plugins.replace_approvals(done.approvals);
        self.refresh_plugin_hosts();
        done.warnings
    }

    // --- Valeurs mises de côté -------------------------------------------------------------

    fn drop_aside(&mut self, index: usize) -> Task<Message> {
        let VaultState::Unlocked(vault) = &mut self.vault else {
            return Task::none();
        };
        match vault.drop_aside(index) {
            Ok(_) => self.request_vault_save(),
            Err(e) => {
                self.error(errors::vault(&e));
                Task::none()
            }
        }
    }

    /// Reprend une valeur écartée : elle remplace celle d'ici et partira vers les autres
    /// machines. Retirée de la liste seulement une fois reprise.
    fn take_aside(&mut self, index: usize) -> Task<Message> {
        let aside = self.vault.vault().and_then(|v| v.set_aside().get(index));
        let Some(aside) = aside.cloned() else {
            return Task::none();
        };
        let taken = match aside.kind.as_str() {
            "settings" => crate::sync::restore(&self.settings, &aside.value)
                .map(|settings| self.apply_settings(settings))
                .ok_or_else(|| t!("sync-aside-unreadable")),
            _ => self.put_back(&aside).map(|()| Task::none()),
        };
        match taken {
            Ok(task) => {
                self.info(t!("sync-aside-taken"));
                Task::batch([task, self.drop_aside(index)])
            }
            Err(error) => {
                self.error(error);
                Task::none()
            }
        }
    }

    fn put_back(&mut self, aside: &roselet_vault::Aside) -> Result<(), String> {
        let before = self.store.clone()?;
        let (Ok(store), VaultState::Unlocked(vault)) = (&mut self.store, &mut self.vault) else {
            return Err(t!("sync-keychain-closed"));
        };
        let secret = crate::sync::put_back(aside, store, vault)?;
        if secret {
            if let Ok(id) = aside.item.parse::<u64>() {
                self.remembered.remove(&id);
                self.remembered_actions.remove(&id);
            }
            return Ok(());
        }
        let saved = match store.first_jump_error() {
            Some(_) => Err(t!("app-jump-loop")),
            None => self.save_store(),
        };
        if let Err(error) = saved {
            self.store = Ok(before);
            return Err(error);
        }
        self.refresh_highlights();
        self.resize_tabs();
        Ok(())
    }
}

pub(crate) const CODE_INPUT: &str = "sync-code-input";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locking::VaultMessage;
    use crate::settings_view::{Section, SettingsMsg};
    use crate::sync_engine::tests::Memory;
    use crate::transfer::tests::{MASTER, host};

    /// Machine complète, avec un accord de plugin sur l'hôte n° 1.
    fn machine(hosts: Vec<roselet_core::Host>, secrets: &[(u64, &str)]) -> App {
        let mut app = crate::transfer::tests::machine(hosts, secrets);
        let root = app.paths.as_ref().unwrap().hosts_file.parent().unwrap();
        let root = root.to_owned();
        let approvals = "[plugin.docker]\nsha256 = \"\"\nasked = []\ngranted = []\n\
                         enabled = true\ndocker_hosts = [1]\n";
        std::fs::write(root.join("plugins.toml"), approvals).unwrap();
        app.plugins = crate::plugins::PluginsState::detect(app.paths.as_ref(), Some(&root));
        app
    }

    fn send(app: &mut App, message: SyncMsg) {
        let _ = app.update(message.into());
    }

    fn page(app: &App) -> &SyncPage {
        &app.settings_page.as_ref().unwrap().sync
    }

    /// Joue les écritures du trousseau, que les tests ne laissent pas partir seules.
    fn write(app: &mut App) {
        while app.save_queue.busy() {
            if let Some(vault) = app.vault.vault() {
                vault.save_job().unwrap().write().unwrap();
            }
            let _ = app.update(Message::Vault(VaultMessage::Saved(Ok(()))));
        }
    }

    /// Répond à la synchronisation lancée par `app`.
    fn answer(app: &mut App, server: &Memory) {
        let state = (&page(app).message, &app.notice, &app.sync.problem);
        let ticket = app
            .sync
            .running
            .unwrap_or_else(|| panic!("rien de lancé : {state:?}"));
        let account = app.sync_account().unwrap().clone();
        let mine = app.sync_bundle().unwrap();
        let base = read_base(&app.sync_file().unwrap(), &account).unwrap();
        let result = sync_engine::sync(server, &account.code, base.as_ref(), &mine)
            .map(|synced| Handoff::new(Outcome { mine, synced }));
        send(app, SyncMsg::Done(ticket, result));
    }

    fn sync(app: &mut App, server: &Memory) {
        send(app, SyncMsg::Now);
        answer(app, server);
        write(app);
        send(app, SyncMsg::Apply);
        write(app);
        assert_eq!(app.sync.problem, None);
        assert!(!app.sync.busy());
        let _ = app.view();
    }

    /// Saisit l'adresse et le jeton, et fait répondre le serveur.
    fn connect(app: &mut App, server: &Memory) {
        let _ = app.update(Message::OpenSettingsAt(Section::Sync));
        send(app, SyncMsg::Url("serveur.exemple/".into()));
        send(app, SyncMsg::Token(" jeton ".into()));
        send(app, SyncMsg::Connect);
        assert_eq!(page(app).url, "https://serveur.exemple");
        let ticket = page(app).wait.unwrap();
        send(app, SyncMsg::Connected(ticket, Ok(server.count() == 0)));
        let _ = app.view();
    }

    fn confirm(app: &mut App, server: &Memory) {
        send(app, SyncMsg::Confirm);
        let ticket = page(app).wait.expect("confirmation acceptée");
        send(app, SyncMsg::Join(ticket));
        write(app);
        answer(app, server);
        write(app);
        assert_eq!(app.sync.problem, None);
        let _ = app.view();
    }

    /// Première machine : renvoie le code.
    fn first(app: &mut App, server: &Memory) -> String {
        connect(app, server);
        let Step::NewCode { code, .. } = &page(app).step else {
            panic!("serveur vide");
        };
        let code = code.grouped().to_string();
        // Rien ne part tant que le code n'est pas gardé.
        send(app, SyncMsg::Confirm);
        assert_eq!(page(app).wait, None);
        send(app, SyncMsg::CodeKept(true));
        confirm(app, server);
        code
    }

    fn check(app: &mut App, server: &Memory, code: &str) {
        connect(app, server);
        send(app, SyncMsg::CodeInput(code.into()));
        send(app, SyncMsg::CheckCode);
        let ticket = page(app).wait.unwrap();
        let code = SyncCode::parse(code).unwrap();
        let theirs = sync_engine::fetch(server, &code, None);
        let theirs = theirs.map(|found| Handoff::new(found.unwrap().0));
        send(app, SyncMsg::CodeChecked(ticket, theirs));
        let _ = app.view();
    }

    fn preview(app: &App) -> Preview {
        match &page(app).step {
            Step::Preview { preview, .. } => *preview,
            _ => panic!("pas d'aperçu : {:?}", page(app).message),
        }
    }

    fn join(app: &mut App, server: &Memory, code: &str) {
        check(app, server, code);
        confirm(app, server);
    }

    fn names(app: &App) -> Vec<String> {
        let store = app.store.as_ref().unwrap();
        let mut names: Vec<_> = store.hosts().iter().map(|h| h.name.clone()).collect();
        names.sort_unstable();
        names
    }

    fn id(app: &App, name: &str) -> u64 {
        let store = app.store.as_ref().unwrap();
        store.hosts().iter().find(|h| h.name == name).unwrap().id
    }

    fn secret(app: &App, name: &str) -> Option<String> {
        let secret = app.vault.vault()?.get(id(app, name))?;
        Some(secret.to_string())
    }

    fn change(app: &mut App, name: &str, f: impl FnOnce(&mut roselet_core::Host)) {
        let id = id(app, name);
        assert!(app.store.as_mut().unwrap().update(id, f));
        app.save_store().unwrap();
    }

    /// Fichiers de copie laissés à côté de la liste d'hôtes.
    fn copies(app: &App) -> usize {
        let dir = app.paths.as_ref().unwrap().hosts_file.parent().unwrap();
        let files = std::fs::read_dir(dir).unwrap();
        let bak = |f: &std::fs::DirEntry| f.file_name().to_string_lossy().ends_with(".bak");
        files.flatten().filter(bak).count()
    }

    #[test]
    fn two_machines_are_linked_and_follow_each_other() {
        let server = Memory::default();
        let mut pc = machine(
            vec![host(1, "web", "10.0.0.1"), host(2, "db", "10.0.0.2")],
            &[(1, "secret-web")],
        );
        let code = first(&mut pc, &server);
        assert_eq!(server.count(), 1);
        assert!(id(&pc, "web") > u64::from(u32::MAX), "ancien identifiant");
        assert_eq!(secret(&pc, "web").as_deref(), Some("secret-web"));
        // L'accès Docker accordé à « web » l'a suivi, en mémoire comme sur le disque.
        let on_disk = Approvals::load(&pc.plugins.approvals_file).unwrap();
        for approvals in [pc.plugins.approvals.as_ref().unwrap(), &on_disk] {
            let docker = approvals.get("docker").unwrap();
            assert_eq!(docker.docker_hosts, [id(&pc, "web")]);
        }

        // L'autre machine a déjà « web », et un hôte à elle avec le même numéro que « db ».
        let mut portable = machine(
            vec![host(1, "web", "10.0.0.1"), host(2, "nas", "10.0.0.3")],
            &[(2, "secret-nas")],
        );
        let before = std::fs::read(&portable.paths.as_ref().unwrap().hosts_file).unwrap();
        check(&mut portable, &server, &code);
        assert_eq!(
            preview(&portable),
            Preview {
                hosts: [1, 1, 1],
                snippets: [0; 3],
                aside: 0,
                renumber: true,
            }
        );
        // L'aperçu n'a rien écrit.
        let hosts_file = portable.paths.as_ref().unwrap().hosts_file.clone();
        assert_eq!(std::fs::read(&hosts_file).unwrap(), before);
        assert_eq!(copies(&portable), 0);
        confirm(&mut portable, &server);
        assert!(copies(&portable) >= 2);
        assert_eq!(names(&portable), ["db", "nas", "web"]);
        assert_eq!(secret(&portable, "web").as_deref(), Some("secret-web"));
        assert_eq!(secret(&portable, "nas").as_deref(), Some("secret-nas"));

        sync(&mut pc, &server);
        assert_eq!(names(&pc), ["db", "nas", "web"]);
        assert_eq!(secret(&pc, "nas").as_deref(), Some("secret-nas"));
        assert_eq!(server.count(), 2);

        // Sur le disque aussi : liste, trousseau, version commune.
        let paths = pc.paths.as_ref().unwrap();
        assert_eq!(HostStore::load(&paths.hosts_file).unwrap().hosts().len(), 3);
        let master = roselet_vault::secrecy::SecretString::from(MASTER);
        let vault = Vault::unlock(paths.vault_file.clone(), master).unwrap();
        assert!(vault.get(id(&pc, "nas")).is_some());
        let account = vault.sync_account().unwrap();
        assert_eq!(&*account.token, "jeton");
        let base = read_base(&pc.sync_file().unwrap(), account).unwrap();
        assert_eq!(base.unwrap().sync_version, 2);

        // Une suppression suit, avec son secret, et rien ne repart ensuite.
        pc.remembered
            .insert(id(&pc, "nas"), Zeroizing::new("x".into()));
        let nas = id(&portable, "nas");
        portable.store.as_mut().unwrap().remove(nas).unwrap();
        portable.save_store().unwrap();
        let _ = portable.forget_deleted_host(nas);
        write(&mut portable);
        sync(&mut portable, &server);
        sync(&mut pc, &server);
        assert_eq!(names(&pc), ["db", "web"]);
        assert!(pc.vault.vault().unwrap().get(nas).is_none());
        assert!(pc.remembered.is_empty());
        assert_eq!(server.count(), 3);
        sync(&mut pc, &server);
        sync(&mut portable, &server);
        assert_eq!(server.count(), 3);
    }

    #[test]
    fn a_value_set_aside_can_be_taken_back() {
        let server = Memory::default();
        let mut pc = machine(vec![host(0, "web", "10.0.0.1")], &[]);
        let code = first(&mut pc, &server);
        let mut portable = machine(Vec::new(), &[]);
        join(&mut portable, &server, &code);

        change(&mut pc, "web", |h| h.user = "pc".into());
        change(&mut portable, "web", |h| h.user = "portable".into());
        sync(&mut pc, &server);
        sync(&mut portable, &server);
        let user = |app: &App| app.store.as_ref().unwrap().hosts()[0].user.clone();
        assert_eq!(user(&portable), "pc");
        let aside = portable.vault.vault().unwrap().set_aside();
        assert_eq!(aside.len(), 1);
        assert_eq!(
            crate::sync::describe(&aside[0]),
            [("user".to_owned(), Some("portable".to_owned()))]
        );
        assert!(portable.notice.is_some());

        send(&mut portable, SyncMsg::AsideTake(0));
        write(&mut portable);
        assert_eq!(user(&portable), "portable");
        assert!(portable.vault.vault().unwrap().set_aside().is_empty());
        sync(&mut portable, &server);
        sync(&mut pc, &server);
        assert_eq!(user(&pc), "portable");
        assert!(pc.vault.vault().unwrap().set_aside().is_empty());
    }

    #[test]
    fn secrets_and_settings_set_aside_come_back_too() {
        let server = Memory::default();
        let mut pc = machine(vec![host(0, "web", "10.0.0.1")], &[]);
        let code = first(&mut pc, &server);
        let mut portable = machine(Vec::new(), &[]);
        join(&mut portable, &server, &code);
        let web = id(&pc, "web");
        for (app, value, size) in [(&mut pc, "du-pc", 15), (&mut portable, "du-portable", 17)] {
            let _ = app.store_secret(web, Zeroizing::new(value.into()));
            app.settings.terminal_font_size = size;
            app.save_settings();
            write(app);
        }
        // Une police peut manquer sur l'autre machine : chacune garde la sienne.
        pc.settings.terminal_font = "Police du PC".into();
        sync(&mut pc, &server);
        sync(&mut portable, &server);
        assert_eq!(secret(&portable, "web").as_deref(), Some("du-pc"));
        assert_eq!(portable.settings.terminal_font_size, 15);
        assert_ne!(portable.settings.terminal_font, "Police du PC");
        assert_eq!(pc.settings.terminal_font, "Police du PC");

        let aside = portable.vault.vault().unwrap().set_aside();
        let kinds: Vec<_> = aside.iter().map(|a| a.kind.as_str()).collect();
        assert_eq!(kinds, ["host-secret", "settings"]);
        // Un secret n'est jamais montré.
        assert!(crate::sync::describe(&aside[0]).is_empty());
        send(&mut portable, SyncMsg::AsideTake(0));
        send(&mut portable, SyncMsg::AsideTake(0));
        write(&mut portable);
        assert_eq!(secret(&portable, "web").as_deref(), Some("du-portable"));
        assert_eq!(portable.settings.terminal_font_size, 17);
        assert!(portable.vault.vault().unwrap().set_aside().is_empty());
    }

    #[test]
    fn locking_drops_the_answer_and_a_form_delays_it() {
        let server = Memory::default();
        let mut pc = machine(vec![host(0, "web", "10.0.0.1")], &[]);
        let code = first(&mut pc, &server);
        let mut portable = machine(Vec::new(), &[]);
        join(&mut portable, &server, &code);
        change(&mut pc, "web", |h| h.user = "nouveau".into());
        sync(&mut pc, &server);
        let user = |app: &App| app.store.as_ref().unwrap().hosts()[0].user.clone();

        // Formulaire ouvert : le résultat attend qu'il se ferme.
        let web = id(&portable, "web");
        let _ = portable.update(Message::EditHost(web));
        send(&mut portable, SyncMsg::Now);
        answer(&mut portable, &server);
        assert!(portable.sync.waiting.is_some());
        assert_eq!(user(&portable), "u");
        portable.form = None;
        send(&mut portable, SyncMsg::Apply);
        write(&mut portable);
        assert_eq!(user(&portable), "nouveau");

        // Verrouillé pendant la demande : la réponse est jetée, rien ne part sans secrets.
        change(&mut pc, "web", |h| h.user = "encore".into());
        sync(&mut pc, &server);
        send(&mut portable, SyncMsg::Now);
        let ticket = portable.sync.running.unwrap();
        let account = portable.sync_account().unwrap().clone();
        let mine = portable.sync_bundle().unwrap();
        let base = read_base(&portable.sync_file().unwrap(), &account).unwrap();
        let synced = sync_engine::sync(&server, &account.code, base.as_ref(), &mine).unwrap();
        let _ = portable.lock();
        assert!(!portable.sync.busy() && !portable.wants_sync_tick());
        let late = Ok(Handoff::new(Outcome { mine, synced }));
        send(&mut portable, SyncMsg::Done(ticket, late));
        assert_eq!(user(&portable), "nouveau");
        send(&mut portable, SyncMsg::Now);
        assert!(!portable.sync.busy());
        assert!(portable.sync_bundle().is_err());
    }

    /// Le trousseau n'a pas pu s'écrire : la version commune ne bouge pas, et la fois suivante
    /// refait le travail.
    #[test]
    fn a_failed_write_never_advances_the_common_version() {
        let server = Memory::default();
        let mut pc = machine(vec![host(0, "web", "10.0.0.1")], &[]);
        let code = first(&mut pc, &server);
        let mut portable = machine(Vec::new(), &[]);
        join(&mut portable, &server, &code);
        change(&mut pc, "web", |h| h.user = "nouveau".into());
        sync(&mut pc, &server);

        let version = |app: &App| {
            let base = read_base(&app.sync_file().unwrap(), app.sync_account().unwrap());
            base.unwrap().unwrap().sync_version
        };
        assert_eq!(version(&portable), 1);
        send(&mut portable, SyncMsg::Now);
        answer(&mut portable, &server);
        let failed = VaultMessage::Saved(Err("disque plein".into()));
        let _ = portable.update(Message::Vault(failed));
        assert!(matches!(portable.sync.problem, Some(SyncError::Local(_))));
        assert_eq!(version(&portable), 1);
        write(&mut portable);
        sync(&mut portable, &server);
        assert_eq!(version(&portable), 2);
    }

    #[test]
    fn old_identifiers_wait_for_sessions_to_close() {
        let server = Memory::default();
        let mut pc = machine(vec![host(1, "web", "10.0.0.1")], &[]);
        connect(&mut pc, &server);
        send(&mut pc, SyncMsg::CodeKept(true));
        pc.probing.insert(1);
        send(&mut pc, SyncMsg::Confirm);
        let ticket = page(&pc).wait.unwrap();
        send(&mut pc, SyncMsg::Join(ticket));
        assert!(page(&pc).message.as_ref().unwrap().1);
        assert!(pc.sync_account().is_none() && !pc.sync.busy());
        assert_eq!(id(&pc, "web"), 1);
    }

    #[test]
    fn the_code_needs_the_master_password_and_stopping_forgets_the_server() {
        let server = Memory::default();
        let mut pc = machine(vec![host(0, "web", "10.0.0.1")], &[]);
        let code = first(&mut pc, &server);
        send(&mut pc, SyncMsg::Master("faux".into()));
        send(&mut pc, SyncMsg::ShowCode);
        assert!(page(&pc).shown.is_none());
        send(&mut pc, SyncMsg::Master(MASTER.into()));
        send(&mut pc, SyncMsg::ShowCode);
        assert_eq!(*page(&pc).shown.as_ref().unwrap().grouped(), code);
        // Changer de section l'efface.
        let _ = pc.update(Message::Settings(SettingsMsg::Section(Section::Security)));
        assert!(page(&pc).shown.is_none());

        let base = pc.sync_file().unwrap();
        assert!(base.exists());
        send(&mut pc, SyncMsg::AskStop(true));
        let _ = pc.view();
        send(&mut pc, SyncMsg::Stop);
        write(&mut pc);
        assert!(pc.sync_account().is_none() && !base.exists());
        assert_eq!(names(&pc), ["web"]);
        send(&mut pc, SyncMsg::Now);
        assert!(!pc.sync.busy());
    }

    #[test]
    fn it_goes_out_after_a_change_then_every_few_minutes() {
        let now = Instant::now();
        let ago = |secs| now.checked_sub(Duration::from_secs(secs));
        let state = |changed, checked, problem| SyncState {
            changed,
            checked,
            problem,
            ..SyncState::default()
        };
        let unreachable = || SyncError::Server(ServerError::Unreachable(String::new()));
        assert!(state(None, None, None).due(now));
        assert!(!state(None, ago(20), None).due(now));
        assert!(state(None, ago(300), None).due(now));
        // Juste après un changement, on attend la fin de la saisie.
        assert!(!state(ago(1), ago(20), None).due(now));
        assert!(state(ago(5), ago(20), None).due(now));
        // Serveur injoignable : un essai par minute, pas à chaque changement.
        assert!(!state(ago(5), ago(20), Some(unreachable())).due(now));
        assert!(state(None, ago(60), Some(unreachable())).due(now));
        // Ce qui demande un geste ne se relance pas tout seul.
        for problem in [
            SyncError::Server(ServerError::Refused),
            SyncError::WrongCode,
            SyncError::Newer,
            SyncError::WentBack { seen: 2, found: 1 },
        ] {
            assert!(!state(ago(5), ago(9999), Some(problem)).due(now));
        }
    }
}
