//! Endroits visités : boutons « précédent » et « suivant » de la souris, Alt+← et Alt+→.
//!
//! Un seul point d'enregistrement ([`App::visited`], après chaque message) : toute façon de
//! changer de page compte, sans avoir à y penser ailleurs. Un endroit disparu (onglet fermé,
//! plugin retiré) est sauté.

use iced::{Event, Task, keyboard, mouse};
use keyboard::key::{Key, Named};

use crate::app::{App, Message, Page, TabKind};
use crate::plugins::PluginPage;
use crate::session::TabId;
use crate::settings_view::{Section, SettingsMsg};

/// Endroits retenus dans chaque sens.
const MAX_PLACES: usize = 50;

/// Un plugin est retenu par ses identifiants : ses indices changent après une recherche.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    Page(Page),
    Tab(TabId),
    Settings(Section),
    Plugin { id: String, section: String },
}

#[derive(Debug, Default)]
pub struct History {
    back: Vec<Place>,
    forward: Vec<Place>,
    /// Le message en cours est lui-même un retour : ne pas l'enregistrer.
    moved: bool,
}

/// Boutons latéraux de la souris, même au-dessus d'un terminal (qui ne les envoie jamais).
pub fn mouse_buttons(
    event: Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Back)) => {
            Some(Message::Navigate { back: true })
        }
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Forward)) => {
            Some(Message::Navigate { back: false })
        }
        _ => None,
    }
}

/// Touche de navigation : `Some(true)` = précédent. Alt+flèche reste au shell.
pub(crate) fn shortcut(key: &Key, modifiers: keyboard::Modifiers, terminal: bool) -> Option<bool> {
    let alt = modifiers == keyboard::Modifiers::ALT && !terminal;
    match key {
        Key::Named(Named::BrowserBack) => Some(true),
        Key::Named(Named::BrowserForward) => Some(false),
        Key::Named(Named::ArrowLeft) if alt => Some(true),
        Key::Named(Named::ArrowRight) if alt => Some(false),
        _ => None,
    }
}

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        let from = self.place();
        let task = self.handle(message);
        self.visited(from);
        task
    }

    fn place(&self) -> Place {
        if let Some(id) = self.active.filter(|id| self.kind_of(*id).is_some()) {
            return Place::Tab(id);
        }
        match self.page {
            Page::Settings => Place::Settings(self.settings_section()),
            Page::Plugin(page) => match self.plugins.page(page) {
                Some((entry, section)) => Place::Plugin {
                    id: entry.found.manifest.id.clone(),
                    section: section.id.clone(),
                },
                None => Place::Page(Page::Plugins),
            },
            page => Place::Page(page),
        }
    }

    fn settings_section(&self) -> Section {
        let page = self.settings_page.as_ref();
        page.map(|page| page.section).unwrap_or_default()
    }

    fn visited(&mut self, from: Place) {
        if std::mem::take(&mut self.history.moved) {
            return;
        }
        let to = self.place();
        // Endroit disparu (onglet fermé) : ce n'est pas un déplacement de l'utilisateur.
        if from == to || !self.exists(&from) {
            return;
        }
        // Volets : passer de l'un à l'autre n'est pas changer de page.
        let in_panes = |place: &Place| match place {
            Place::Tab(id) => self.kind_of(*id) == Some(TabKind::Terminal),
            place => *place == Place::Page(Page::Terminal),
        };
        if self.panes.is_some() && in_panes(&from) && in_panes(&to) {
            return;
        }
        remember(&mut self.history.back, from);
        self.history.forward.clear();
    }

    fn exists(&self, place: &Place) -> bool {
        match place {
            // Page vide d'un type d'onglet : avec des onglets, elle n'existe plus.
            Place::Page(Page::Terminal) => self.tabs.is_empty(),
            Place::Page(Page::Sftp) => self.sftp_tabs.is_empty(),
            Place::Page(_) | Place::Settings(_) => true,
            Place::Tab(id) => self.kind_of(*id).is_some(),
            Place::Plugin { id, section } => self.plugin_place(id, section).is_some(),
        }
    }

    /// Section d'un plugin lancé, affichée comme page (pas en fenêtre surgissante).
    fn plugin_place(&self, id: &str, section: &str) -> Option<PluginPage> {
        let mut sections = self.plugins.sections().into_iter().map(|(page, _)| page);
        sections.find(|page| {
            let found = self.plugins.page(*page);
            found.is_some_and(|(e, s)| e.found.manifest.id == id && s.id == section)
                && self.section_display(*page) == roselet_plugin::SectionDisplay::Page
        })
    }

    /// Une fenêtre, un formulaire ou une question attend une réponse : ne pas bouger dessous.
    fn navigation_blocked(&self) -> bool {
        self.lock_screen.is_some()
            || self.create_vault.is_some()
            || self.modal.is_some()
            || self.palette.is_some()
            || self.form.is_some()
            || self.tunnels.form.is_some()
            || self.snippets.confirm.is_some()
            || self.panes.as_ref().is_some_and(|p| p.drag.is_some())
    }

    /// Changer de section des réglages efface un export, un import ou une connexion au serveur
    /// de synchronisation en cours de saisie.
    fn would_erase(&self, place: &Place) -> bool {
        let page = self.settings_page.as_ref();
        matches!(place, Place::Settings(section) if *section != self.settings_section())
            && page.is_some_and(|page| page.transfer.in_progress() || page.sync.in_progress())
    }

    /// Va à l'endroit précédent ou suivant, dans le plugin affiché d'abord s'il a une page de ce
    /// côté. Ne ferme jamais rien.
    pub(crate) fn navigate(&mut self, back: bool) -> Task<Message> {
        if self.navigation_blocked() {
            return Task::none();
        }
        let shown = match (self.plugin_popup, self.current_page()) {
            (Some(page), _) | (None, Page::Plugin(page)) => Some(page),
            _ => None,
        };
        if shown.is_some_and(|page| self.plugins.navigate(usize::from(page.entry), back))
            || self.plugin_popup.is_some()
        {
            return Task::none();
        }
        let here = self.place();
        loop {
            let places = match back {
                true => &mut self.history.back,
                false => &mut self.history.forward,
            };
            let Some(place) = places.pop() else {
                return Task::none();
            };
            if place == here || !self.exists(&place) {
                continue;
            }
            if self.would_erase(&place) {
                let places = match back {
                    true => &mut self.history.back,
                    false => &mut self.history.forward,
                };
                places.push(place);
                return Task::none();
            }
            let other = match back {
                true => &mut self.history.forward,
                false => &mut self.history.back,
            };
            remember(other, here);
            self.history.moved = true;
            return self.go(place);
        }
    }

    fn go(&mut self, place: Place) -> Task<Message> {
        match place {
            Place::Page(page) => self.show_page(page),
            Place::Tab(id) => {
                self.set_active(Some(id));
                Task::none()
            }
            Place::Settings(section) => {
                let open = self.open_settings();
                if section == self.settings_section() {
                    return open;
                }
                Task::batch([open, self.settings_update(SettingsMsg::Section(section))])
            }
            Place::Plugin { id, section } => match self.plugin_place(&id, &section) {
                Some(page) => self.show_page(Page::Plugin(page)),
                None => Task::none(),
            },
        }
    }
}

fn remember(places: &mut Vec<Place>, place: Place) {
    places.push(place);
    if places.len() > MAX_PLACES {
        places.remove(0);
    }
}

#[cfg(test)]
mod tests {
    use iced::keyboard::Modifiers;

    use super::*;
    use crate::settings::Settings;

    fn app() -> App {
        let settings = Settings {
            local_shell: "/bin/sh -i".into(),
            ..Settings::default()
        };
        App::with(None, settings, None)
    }

    fn show(app: &mut App, page: Page) {
        let _ = app.update(Message::ShowPage(page));
    }

    fn go(app: &mut App, back: bool) -> Page {
        let _ = app.update(Message::Navigate { back });
        app.current_page()
    }

    #[test]
    fn back_and_forward_follow_the_visited_pages() {
        let mut app = app();
        assert_eq!(go(&mut app, true), Page::Hosts, "rien à reprendre");
        show(&mut app, Page::Tunnels);
        show(&mut app, Page::Tunnels);
        let _ = app.update(Message::OpenSettingsAt(Section::Security));
        let _ = app.update(Message::Settings(SettingsMsg::Section(Section::Updates)));
        show(&mut app, Page::Keychain);

        assert_eq!(go(&mut app, true), Page::Settings);
        assert_eq!(app.settings_section(), Section::Updates);
        assert_eq!(go(&mut app, true), Page::Settings);
        assert_eq!(app.settings_section(), Section::Security);
        assert_eq!(go(&mut app, true), Page::Tunnels);
        assert_eq!(go(&mut app, true), Page::Hosts);
        assert_eq!(go(&mut app, true), Page::Hosts, "au début");

        assert_eq!(go(&mut app, false), Page::Tunnels);
        assert_eq!(go(&mut app, false), Page::Settings);
        assert_eq!(app.settings_section(), Section::Security);
        // Aller ailleurs oublie la suite, comme dans un navigateur.
        show(&mut app, Page::Plugins);
        assert_eq!(go(&mut app, false), Page::Plugins);
        assert_eq!(go(&mut app, true), Page::Settings);
    }

    #[test]
    fn closed_tabs_are_skipped_and_nothing_is_closed() {
        let mut app = app();
        let _ = app.update(Message::OpenLocal);
        let first = app.active.unwrap();
        let _ = app.update(Message::OpenLocal);
        let second = app.active.unwrap();
        show(&mut app, Page::Hosts);
        let _ = app.update(Message::Close(second));
        show(&mut app, Page::Snippets);
        show(&mut app, Page::Hosts);
        assert_eq!(go(&mut app, true), Page::Snippets);
        while app.active.is_none() && !app.history.back.is_empty() {
            go(&mut app, true);
        }
        assert_eq!(app.active, Some(first), "l'onglet fermé est sauté");
        assert_eq!(app.tabs.len(), 1);
    }

    #[test]
    fn an_open_form_or_a_started_export_blocks_the_buttons() {
        let mut app = app();
        let _ = app.update(Message::OpenSettingsAt(Section::Security));
        let _ = app.update(Message::Settings(SettingsMsg::Section(Section::Sync)));
        let page = app.settings_page.as_mut().unwrap();
        page.sync.url = "https://jarvis".into();
        assert_eq!(go(&mut app, true), Page::Settings);
        assert_eq!(app.settings_section(), Section::Sync);
        // Le retour refusé n'est pas perdu.
        app.settings_page.as_mut().unwrap().sync.url.clear();
        go(&mut app, true);
        assert_eq!(app.settings_section(), Section::Security);

        let _ = app.open_palette();
        assert_eq!(go(&mut app, true), Page::Settings);
        assert!(app.palette.is_some());
        app.palette = None;
        assert_eq!(go(&mut app, true), Page::Hosts);
    }

    #[test]
    fn a_plugin_with_pages_moves_first_then_the_app_does() {
        use crate::plugins::{PluginMsg, tests::install, tests::temp_dir};
        use roselet_plugin::api::{Event, History};
        let root = temp_dir();
        let mut app = app();
        app.plugins = install(&root, "");
        let _ = app.update(Message::Plugin(PluginMsg::Ask(0)));
        let _ = app.update(Message::Plugin(PluginMsg::Approve));
        let plugin = app.plugins.sections()[0].0;
        show(&mut app, Page::Tunnels);
        show(&mut app, Page::Plugin(plugin));
        let moves = |app: &App| {
            let run = app.plugins.entries[0].run.as_ref().unwrap();
            let sent = run.pending.iter();
            sent.filter(|e| matches!(e, Event::Navigate { .. })).count()
        };
        let set = |app: &mut App, back, forward| {
            let run = app.plugins.entries[0].run.as_mut().unwrap();
            run.history = History { back, forward };
        };
        // Plugin qui n'annonce rien (API 0.1 à 0.5) : il ne reçoit jamais l'événement.
        assert_eq!(go(&mut app, true), Page::Tunnels);
        assert_eq!(go(&mut app, false), Page::Plugin(plugin));
        assert_eq!(moves(&app), 0);

        set(&mut app, true, false);
        assert_eq!(go(&mut app, true), Page::Plugin(plugin));
        assert_eq!(moves(&app), 1);
        // Ailleurs, le plugin n'est pas concerné.
        show(&mut app, Page::Hosts);
        assert_eq!(go(&mut app, true), Page::Plugin(plugin));
        assert_eq!(moves(&app), 1);
        // Au début des pages du plugin : retour dans Roselet.
        set(&mut app, false, true);
        assert_eq!(go(&mut app, true), Page::Tunnels);
        assert_eq!(moves(&app), 1);
        go(&mut app, false);
        assert_eq!(go(&mut app, false), Page::Plugin(plugin));
        assert_eq!(moves(&app), 2);

        // Fenêtre surgissante : ses pages seulement, jamais celles de derrière.
        show(&mut app, Page::Hosts);
        app.plugin_popup = Some(plugin);
        assert_eq!(go(&mut app, true), Page::Hosts);
        assert_eq!(moves(&app), 2);
        go(&mut app, false);
        assert_eq!(moves(&app), 3);
        assert_eq!(app.plugin_popup, Some(plugin));
    }

    #[test]
    fn alt_arrows_stay_with_the_shell() {
        let left = Key::Named(Named::ArrowLeft);
        assert_eq!(shortcut(&left, Modifiers::ALT, false), Some(true));
        assert_eq!(shortcut(&left, Modifiers::ALT, true), None);
        assert_eq!(shortcut(&left, Modifiers::empty(), false), None);
        let ctrl_alt = Modifiers::ALT | Modifiers::CTRL;
        assert_eq!(shortcut(&left, ctrl_alt, false), None);
        let next = Key::Named(Named::BrowserForward);
        assert_eq!(shortcut(&next, Modifiers::empty(), true), Some(false));
    }
}
