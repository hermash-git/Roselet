//! Réglages › Synchronisation (étape 42) : l'écran seul, voir `sync_app.rs`. Chaque état est
//! écrit en toutes lettres, jamais par une couleur seule.

use iced::widget::{Space, checkbox, column, container, row, text};
use iced::{Alignment, Element, Length};
use roselet_vault::{Aside, SyncAccount, SyncCode, Vault};

use crate::app::{App, Message};
use crate::locking::{VaultMessage, VaultState};
use crate::storage::{now_secs, relative_time};
use crate::sync_app::{CODE_INPUT, Preview, Step, SyncMsg, SyncPage};
use crate::sync_client::Version;
use crate::{errors, t, ui};

/// Valeurs mises de côté affichées (les plus récentes d'abord).
const MAX_ASIDE: usize = 50;

impl App {
    pub(crate) fn sync_section<'a>(&'a self, page: &'a SyncPage) -> Element<'a, Message> {
        let t = &self.theme;
        let mut col = column![self.heading(t!("settings-section-sync"), t!("sync-hint"))]
            .spacing(t.spacing.x(1.5))
            .max_width(620);
        let action = Message::Vault(VaultMessage::StatusClicked);
        let enabled = self.paths.is_some();
        col = match &self.vault {
            VaultState::Absent => {
                col.push(self.paragraph(t!("sync-needs-keychain")))
                    .push(ui::primary_button(
                        t,
                        t!("vault-create-title"),
                        enabled.then_some(action),
                    ))
            }
            VaultState::Locked => {
                col.push(self.paragraph(t!("sync-keychain-closed")))
                    .push(ui::primary_button(
                        t,
                        t!("vault-unlock"),
                        enabled.then_some(action),
                    ))
            }
            VaultState::Unlocked(vault) => match vault.sync_account() {
                None => col.push(self.sync_first(page)),
                Some(account) => col.push(self.sync_running(page, account)),
            },
        };
        if let Some((message, failed)) = &page.message {
            col = col.push(if *failed {
                ui::danger_box(t, message.as_str())
            } else {
                ui::success_box(t, message.as_str())
            });
        }
        if let VaultState::Unlocked(vault) = &self.vault {
            if !vault.set_aside().is_empty() {
                col = col.push(self.sync_aside(vault));
            }
            if vault.sync_account().is_some() {
                col = col
                    .push(self.sync_versions(page))
                    .push(self.sync_code(page))
                    .push(self.sync_stop(page));
            }
        }
        col.into()
    }

    fn paragraph<'a>(&self, content: String) -> Element<'a, Message> {
        let t = &self.theme;
        text(content).size(t.text.base).color(t.colors.text).into()
    }

    /// Première connexion de cette machine, étape par étape.
    fn sync_first<'a>(&'a self, page: &'a SyncPage) -> Element<'a, Message> {
        let t = &self.theme;
        let col = column![].spacing(t.spacing.x(1.25));
        let waiting = page.wait.is_some();
        let next = |message: SyncMsg| (!waiting).then(|| message.into());
        match &page.step {
            Step::Address => col
                .push(ui::text_field(t, &t!("sync-url"), &page.url, false, |v| {
                    SyncMsg::Url(v).into()
                }))
                .push(ui::secret_field(
                    t,
                    &t!("sync-token"),
                    &page.token,
                    "sync-token",
                    |v| SyncMsg::Token(v).into(),
                    SyncMsg::Connect.into(),
                ))
                .push(ui::caption(t, t!("sync-token-hint")))
                .push(ui::primary_button(
                    t,
                    self.or_waiting(waiting, t!("sync-connect")),
                    next(SyncMsg::Connect),
                ))
                .into(),
            Step::NewCode { code, kept } => col
                .push(self.paragraph(t!("sync-new-code")))
                .push(self.code_card(code))
                .push(ui::warning_box(t, t!("sync-code-warning")))
                .push(
                    checkbox(*kept)
                        .label(t!("sync-code-kept"))
                        .on_toggle(|on| SyncMsg::CodeKept(on).into())
                        .text_size(t.text.base),
                )
                .push(self.sync_buttons(
                    self.or_waiting(waiting, t!("sync-start")),
                    next(SyncMsg::Confirm).filter(|_| *kept),
                ))
                .into(),
            Step::AskCode { input } => col
                .push(self.paragraph(t!("sync-ask-code")))
                .push(ui::submit_field(
                    t,
                    &t!("sync-code"),
                    input,
                    CODE_INPUT,
                    |v| SyncMsg::CodeInput(v).into(),
                    SyncMsg::CheckCode.into(),
                ))
                .push(self.sync_buttons(
                    self.or_waiting(waiting, t!("sync-check-code")),
                    next(SyncMsg::CheckCode),
                ))
                .into(),
            Step::Preview { preview, .. } => col
                .push(self.sync_preview(*preview))
                .push(self.sync_buttons(
                    self.or_waiting(waiting, t!("sync-start")),
                    next(SyncMsg::Confirm),
                ))
                .into(),
        }
    }

    fn or_waiting(&self, waiting: bool, label: String) -> String {
        if waiting { t!("sync-waiting") } else { label }
    }

    fn sync_buttons<'a>(&self, label: String, action: Option<Message>) -> Element<'a, Message> {
        let t = &self.theme;
        row![
            ui::primary_button(t, label, action),
            ui::ghost_button(t, t!("common-cancel"), Some(SyncMsg::Cancel.into())),
        ]
        .spacing(t.spacing.x(1.0))
        .into()
    }

    fn code_card<'a>(&self, code: &SyncCode) -> Element<'a, Message> {
        let t = &self.theme;
        let radius = t.radius.md;
        let (background, border) = (t.colors.background, t.colors.border);
        container(
            row![
                text(code.grouped().to_string())
                    .font(crate::fonts::MONO)
                    .size(t.text.base)
                    .color(t.colors.text)
                    .width(Length::Fill),
                ui::ghost_button(t, t!("sync-copy"), Some(SyncMsg::CopyCode.into())),
            ]
            .align_y(Alignment::Center),
        )
        .padding([t.spacing.x(1.0), t.spacing.x(1.5)])
        .style(move |_| container::Style {
            border: iced::Border {
                radius: radius.into(),
                ..ui::surface(background, Some(border)).border
            },
            ..ui::surface(background, Some(border))
        })
        .into()
    }

    /// Ce que la première synchronisation va faire, avant toute écriture.
    fn sync_preview<'a>(&self, preview: Preview) -> Element<'a, Message> {
        let t = &self.theme;
        let line = |label: String, [here, there, both]: [usize; 3]| {
            row![
                container(self.label(label)).width(120),
                text(t!("sync-counts", here = here, there = there, both = both))
                    .size(t.text.md)
                    .color(t.colors.text),
            ]
            .spacing(t.spacing.x(1.0))
        };
        let mut col = column![
            self.paragraph(t!("sync-preview")),
            line(t!("transfer-hosts"), preview.hosts),
            line(t!("transfer-snippets"), preview.snippets),
        ]
        .spacing(t.spacing.x(1.0));
        if preview.aside > 0 {
            col = col.push(ui::warning_box(
                t,
                t!("sync-preview-aside", count = preview.aside),
            ));
        }
        if preview.renumber {
            col = col.push(ui::caption(t, t!("sync-preview-renumber")));
        }
        col.push(ui::caption(t, t!("sync-preview-copies"))).into()
    }

    /// Machine reliée : état et bouton.
    fn sync_running<'a>(
        &'a self,
        page: &'a SyncPage,
        account: &'a SyncAccount,
    ) -> Element<'a, Message> {
        let t = &self.theme;
        let state = if self.sync.busy() {
            t!("sync-state-running")
        } else if let Some(problem) = &self.sync.problem {
            let error = errors::sync(problem);
            if problem.is_passing() {
                t!("sync-state-retry", error = error)
            } else {
                t!("sync-state-stopped", error = error)
            }
        } else if self.sync.last.is_some() {
            t!("sync-state-ok")
        } else {
            t!("sync-state-never")
        };
        let mut card = column![self.label(account.url.clone()), self.paragraph(state),]
            .spacing(t.spacing.x(0.75));
        if let Some(last) = self.sync.last {
            let when = relative_time(now_secs(), last);
            card = card.push(ui::caption(t, t!("sync-last", when = when)));
        }
        let idle = !self.sync.busy() && page.wait.is_none();
        card = card.push(ui::secondary_button(
            t,
            t!("sync-now"),
            idle.then(|| SyncMsg::Now.into()),
        ));
        container(card)
            .padding(t.spacing.x(2.0))
            .width(Length::Fill)
            .style(move |_| ui::card(t))
            .into()
    }

    fn sync_code<'a>(&'a self, page: &'a SyncPage) -> Element<'a, Message> {
        let t = &self.theme;
        let col = column![
            Space::new().height(t.spacing.x(1.0)),
            self.heading(t!("sync-code"), t!("sync-code-hint")),
        ]
        .spacing(t.spacing.x(1.0));
        match &page.shown {
            Some(code) => col.push(self.code_card(code)).push(ui::link_button(
                t,
                t!("common-hide"),
                Some(SyncMsg::HideCode.into()),
            )),
            None => col
                .push(
                    container(ui::secret_field(
                        t,
                        &t!("settings-master-current"),
                        &page.master,
                        "sync-master",
                        |v| SyncMsg::Master(v).into(),
                        SyncMsg::ShowCode.into(),
                    ))
                    .max_width(480),
                )
                .push(ui::secondary_button(
                    t,
                    t!("sync-show-code"),
                    Some(SyncMsg::ShowCode.into()),
                )),
        }
        .into()
    }

    fn sync_versions<'a>(&'a self, page: &'a SyncPage) -> Element<'a, Message> {
        let t = &self.theme;
        let mut col = column![
            Space::new().height(t.spacing.x(1.0)),
            self.heading(t!("sync-versions"), t!("sync-versions-hint")),
        ]
        .spacing(t.spacing.x(1.0));
        let waiting = page.wait.is_some();
        let Some(versions) = &page.versions else {
            return col
                .push(ui::secondary_button(
                    t,
                    self.or_waiting(waiting, t!("sync-versions-show")),
                    (!waiting).then(|| SyncMsg::Versions.into()),
                ))
                .into();
        };
        for (index, version) in versions.iter().enumerate() {
            col = col.push(self.version_row(page, index == 0, version));
        }
        col.into()
    }

    fn version_row<'a>(
        &self,
        page: &SyncPage,
        current: bool,
        version: &Version,
    ) -> Element<'a, Message> {
        let t = &self.theme;
        let line = t!(
            "sync-version",
            number = version.version.to_string(),
            when = relative_time(now_secs(), version.at),
            machine = version.machine.as_str()
        );
        let number = version.version;
        let action: Element<'a, Message> = if current {
            self.label(t!("sync-version-current"))
        } else if page.reverting == Some(number) {
            row![
                ui::danger_button(
                    t,
                    t!("sync-revert-confirm"),
                    page.wait.is_none().then(|| SyncMsg::Revert(number).into()),
                ),
                ui::ghost_button(
                    t,
                    t!("common-cancel"),
                    Some(SyncMsg::AskRevert(None).into())
                ),
            ]
            .spacing(t.spacing.x(0.5))
            .into()
        } else {
            ui::link_button(
                t,
                t!("sync-revert"),
                page.wait
                    .is_none()
                    .then(|| SyncMsg::AskRevert(Some(number)).into()),
            )
        };
        row![
            text(line)
                .size(t.text.md)
                .color(t.colors.text)
                .width(Length::Fill),
            action,
        ]
        .spacing(t.spacing.x(1.0))
        .align_y(Alignment::Center)
        .into()
    }

    /// Mes changements écartés parce qu'une autre machine avait changé la même chose.
    fn sync_aside<'a>(&'a self, vault: &'a Vault) -> Element<'a, Message> {
        let t = &self.theme;
        let all = vault.set_aside();
        let mut col = column![
            Space::new().height(t.spacing.x(1.0)),
            self.heading(t!("sync-aside", count = all.len()), t!("sync-aside-hint")),
        ]
        .spacing(t.spacing.x(1.0));
        for (index, aside) in all.iter().enumerate().rev().take(MAX_ASIDE) {
            col = col.push(self.aside_row(index, aside));
        }
        col.into()
    }

    fn aside_row<'a>(&self, index: usize, aside: &Aside) -> Element<'a, Message> {
        let t = &self.theme;
        let what = match aside.kind.as_str() {
            "host" => t!("sync-kind-host", name = aside.name.as_str()),
            "folder" => t!("sync-kind-folder", name = aside.name.as_str()),
            "snippet" => t!("sync-kind-snippet", name = aside.name.as_str()),
            "host-secret" => t!("sync-kind-host-secret", name = aside.name.as_str()),
            "action-secret" => t!("sync-kind-action-secret", name = aside.name.as_str()),
            "ssh-key" => t!("sync-kind-ssh-key", name = aside.name.as_str()),
            _ => t!("sync-kind-settings"),
        };
        let mut lines = column![
            text(what).size(t.text.base).color(t.colors.text),
            ui::caption(t, relative_time(now_secs(), aside.at)),
        ]
        .spacing(t.spacing.x(0.25))
        .width(Length::Fill);
        for (field, value) in crate::sync::describe(aside) {
            let value = value.unwrap_or_else(|| t!("sync-aside-empty"));
            lines = lines.push(
                text(format!("{field} = {value}"))
                    .font(crate::fonts::MONO)
                    .size(t.text.sm)
                    .color(t.colors.text_muted),
            );
        }
        let idle = !self.sync.busy();
        container(
            row![
                lines,
                ui::secondary_button(
                    t,
                    t!("sync-aside-take"),
                    idle.then(|| SyncMsg::AsideTake(index).into())
                ),
                ui::ghost_button(
                    t,
                    t!("sync-aside-drop"),
                    idle.then(|| SyncMsg::AsideDrop(index).into())
                ),
            ]
            .spacing(t.spacing.x(1.0))
            .align_y(Alignment::Center),
        )
        .padding(t.spacing.x(1.5))
        .width(Length::Fill)
        .style({
            let card = ui::card(t);
            move |_| card
        })
        .into()
    }

    fn sync_stop<'a>(&'a self, page: &SyncPage) -> Element<'a, Message> {
        let t = &self.theme;
        let col = column![Space::new().height(t.spacing.x(1.0))].spacing(t.spacing.x(1.0));
        if !page.stopping {
            return col
                .push(ui::link_button(
                    t,
                    t!("sync-stop"),
                    Some(SyncMsg::AskStop(true).into()),
                ))
                .into();
        }
        col.push(ui::warning_box(t, t!("sync-stop-warning")))
            .push(
                row![
                    ui::danger_button(t, t!("sync-stop"), Some(SyncMsg::Stop.into())),
                    ui::ghost_button(t, t!("common-cancel"), Some(SyncMsg::AskStop(false).into())),
                ]
                .spacing(t.spacing.x(1.0)),
            )
            .into()
    }
}
