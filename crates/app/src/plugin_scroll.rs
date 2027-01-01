//! Défilement des pages de plugin. Un plugin ne donne que le contenu : quand il passe à une
//! autre page (onglet, fiche, confirmation), Roselet l'ouvre en haut au lieu de garder la
//! position de la précédente ; revenir en arrière retrouve l'endroit quitté.

use iced::Task;
use iced::advanced::widget::Id;
use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use roselet_plugin::api::View;

use crate::app::Message;

/// Pages retenues pour y revenir.
const MAX_PAGES: usize = 16;

/// Ce qui distingue une page d'une autre : son premier onglet choisi et ses rangées d'onglets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Mark {
    selected: Option<String>,
    rows: Vec<String>,
}

impl Mark {
    fn of(view: &View) -> Self {
        fn walk(view: &View, mark: &mut Mark) {
            if let View::Tabs { id, selected, .. } = view {
                if mark.rows.is_empty() {
                    mark.selected = Some(selected.clone());
                }
                if !mark.rows.contains(id) {
                    mark.rows.push(id.clone());
                }
            }
            for child in view.children() {
                walk(child, mark);
            }
        }
        let mut mark = Self::default();
        walk(view, &mut mark);
        mark
    }

    /// Même page dont il manquait une partie (chargement, premières mesures).
    fn completes(&self, old: &Self) -> bool {
        (old.rows.is_empty() || self.selected == old.selected)
            && old.rows.iter().all(|row| self.rows.contains(row))
    }
}

/// Position dans la page d'un plugin et dans celles d'avant.
#[derive(Debug, Default)]
pub struct PageScroll {
    mark: Option<Mark>,
    offset: f32,
    before: Vec<(Mark, f32)>,
}

impl PageScroll {
    pub fn moved(&mut self, offset: f32) {
        self.offset = offset;
    }

    /// Nouvelle page reçue : position à prendre (`None` = ne pas bouger).
    pub fn show(&mut self, view: &View) -> Option<f32> {
        let mark = Mark::of(view);
        let old = self.mark.replace(mark.clone())?;
        if old == mark {
            return None;
        }
        if let Some(at) = self.before.iter().rposition(|(page, _)| *page == mark) {
            self.offset = self.before[at].1;
            self.before.truncate(at);
        } else if mark.completes(&old) {
            return None;
        } else {
            self.before.push((old, self.offset));
            if self.before.len() > MAX_PAGES {
                self.before.remove(0);
            }
            self.offset = 0.0;
        }
        Some(self.offset)
    }
}

pub fn page_id(index: usize) -> Id {
    Id::from(format!("plugin-page-{index}"))
}

pub fn scroll_to(index: usize, y: f32) -> Task<Message> {
    iced::widget::operation::scroll_to(page_id(index), AbsoluteOffset { x: 0.0, y })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(rows: &[(&str, &str)]) -> View {
        View::Column {
            children: rows
                .iter()
                .map(|(id, selected)| View::Tabs {
                    id: (*id).into(),
                    items: Vec::new(),
                    selected: (*selected).into(),
                })
                .collect(),
        }
    }

    #[test]
    fn another_page_opens_at_the_top_and_back_finds_the_place() {
        let mut scroll = PageScroll::default();
        let list = page(&[("tab", "networks"), ("filter", "all")]);
        assert_eq!(scroll.show(&list), None);
        scroll.moved(900.0);
        // La même page redessinée, ou un filtre, ne bouge pas.
        assert_eq!(scroll.show(&list), None);
        assert_eq!(
            scroll.show(&page(&[("tab", "networks"), ("filter", "used")])),
            None
        );
        // Confirmation affichée seule, puis retour à la liste.
        assert_eq!(scroll.show(&page(&[("tab", "networks")])), Some(0.0));
        assert_eq!(scroll.show(&list), Some(900.0));
        // Fiche ouverte, retour, autre fiche : en haut à chaque fois.
        let detail = page(&[("tab", "networks"), ("pane", "log")]);
        assert_eq!(scroll.show(&detail), Some(0.0));
        scroll.moved(300.0);
        assert_eq!(scroll.show(&list), Some(900.0));
        assert_eq!(scroll.show(&detail), Some(0.0));
        // Autre onglet.
        assert_eq!(scroll.show(&page(&[("tab", "images")])), Some(0.0));
    }

    #[test]
    fn a_page_that_fills_in_does_not_jump() {
        let mut scroll = PageScroll::default();
        assert_eq!(scroll.show(&View::Space), None);
        scroll.moved(40.0);
        assert_eq!(scroll.show(&page(&[("tab", "overview")])), None);
        assert_eq!(
            scroll.show(&page(&[("tab", "overview"), ("top-by", "cpu")])),
            None
        );
        // Une page sans onglet ne bouge jamais d'elle-même.
        let mut plain = PageScroll::default();
        assert_eq!(plain.show(&View::Space), None);
        assert_eq!(plain.show(&View::Divider), None);
    }

    #[test]
    fn the_pages_kept_are_bounded() {
        let mut scroll = PageScroll::default();
        for i in 0..100 {
            let _ = scroll.show(&page(&[("tab", &i.to_string())]));
        }
        assert_eq!(scroll.before.len(), MAX_PAGES);
    }
}
