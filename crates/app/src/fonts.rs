//! Polices embarquées : Inter (interface) et JetBrains Mono (terminal), licence OFL 1.1.

use std::borrow::Cow;

use iced::Font;
use iced::font::{Style, Weight};
use roselet_terminal::{CellMetrics, Faces};

pub const MONO_REGULAR: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
const MONO_BOLD: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf");
const MONO_ITALIC: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Italic.ttf");
const MONO_BOLD_ITALIC: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-BoldItalic.ttf");
const UI_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const UI_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
const UI_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const UI_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");

/// Icône de la fenêtre (générée par `cargo run -p roselet-app --example icon`).
const ICON_PNG: &[u8] = include_bytes!("../assets/icons/64x64.png");

/// Icône de la fenêtre, décodée depuis le PNG embarqué (`None` si illisible).
pub fn window_icon() -> Option<iced::window::Icon> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(ICON_PNG))
        .read_info()
        .ok()?;
    let mut rgba = vec![0; decoder.output_buffer_size()?];
    let info = decoder.next_frame(&mut rgba).ok()?;
    rgba.truncate(info.buffer_size());
    iced::window::icon::from_rgba(rgba, info.width, info.height).ok()
}

/// Police du terminal (les graisses et l'italique sont choisis par le widget).
pub const MONO: Font = Font::with_name("JetBrains Mono");
/// Police de l'interface.
pub const UI: Font = Font::with_name("Inter");

/// Toutes les polices à charger au démarrage (`application(..).font(..)`).
pub fn all() -> [Cow<'static, [u8]>; 8] {
    [
        MONO_REGULAR.into(),
        as_bold(MONO_BOLD).into(),
        MONO_ITALIC.into(),
        as_bold(MONO_BOLD_ITALIC).into(),
        UI_REGULAR.into(),
        UI_MEDIUM.into(),
        UI_SEMIBOLD.into(),
        UI_BOLD.into(),
    ]
}

/// Le gras de JetBrains Mono déclare une épaisseur de 558, qu'iced ne sait pas demander :
/// on lui fait déclarer 700 (`usWeightClass`, table `OS/2`), sans changer son dessin.
fn as_bold(data: &[u8]) -> Vec<u8> {
    let mut data = data.to_vec();
    let face = ttf_parser::RawFace::parse(&data, 0).ok();
    let table = face.and_then(|face| {
        let tag = ttf_parser::Tag::from_bytes(b"OS/2");
        let records = face.table_records.into_iter();
        records.into_iter().find(|r| r.tag == tag).map(|r| r.offset)
    });
    if let Some(offset) = table
        && let Some(weight) = data.get_mut(offset as usize + 4..offset as usize + 6)
    {
        weight.copy_from_slice(&700u16.to_be_bytes());
    }
    data
}

/// Dimensions d'une cellule du terminal, mesurées sur JetBrains Mono.
pub fn terminal_metrics(font_size: f32) -> CellMetrics {
    CellMetrics::from_font(MONO_REGULAR, font_size).unwrap_or_default()
}

/// Polices monospace installées sur le système (hors police embarquée), triées.
/// Lent (lecture de toutes les polices) : à appeler hors du fil de l'interface.
pub fn system_monospace_families() -> Vec<String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let mut families: Vec<String> = db
        .faces()
        .filter(|face| face.monospaced)
        .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
        .filter(|name| name != crate::settings::DEFAULT_FONT)
        .collect();
    families.sort_by_key(|f| f.to_lowercase());
    families.dedup();
    families
}

/// Mesure une police (embarquée ou système) à une taille donnée et choisit ses faces ; `None`
/// si elle est introuvable, illisible ou inutilisable. Lent pour une police système : hors du
/// fil de l'interface.
pub fn measure_family(family: &str, font_size: f32) -> Option<(CellMetrics, Faces)> {
    if family == crate::settings::DEFAULT_FONT {
        return Some((terminal_metrics(font_size), Faces::new(MONO)));
    }
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let faces = faces_of(&db, family)?;
    let id = db.query(&fontdb::Query {
        families: &[fontdb::Family::Name(family)],
        ..fontdb::Query::default()
    })?;
    // `query` peut retomber sur une autre famille : on vérifie le nom.
    let face = db.face(id)?;
    if !face.families.iter().any(|(name, _)| name == family) {
        return None;
    }
    let metrics = db.with_face_data(id, |data, index| {
        CellMetrics::from_font_face(data, index, font_size)
    })?;
    Some((metrics?, faces))
}

/// Faces d'une police installée, chacune avec l'épaisseur et le style qu'elle déclare vraiment
/// (voir [`Faces`]). Sans gras, le texte gras reste normal plutôt que de changer de police.
/// `None` si même la face normale a une épaisseur qu'iced ne sait pas demander.
fn faces_of(db: &fontdb::Database, family: &str) -> Option<Faces> {
    let find = |weight, style| {
        let id = db.query(&fontdb::Query {
            families: &[fontdb::Family::Name(family)],
            weight,
            style,
            ..fontdb::Query::default()
        })?;
        let face = db.face(id)?;
        Some(Font {
            weight: exact(face.weight)?,
            style: match face.style {
                fontdb::Style::Normal => Style::Normal,
                fontdb::Style::Italic => Style::Italic,
                fontdb::Style::Oblique => Style::Oblique,
            },
            ..font_for(family)
        })
    };
    let normal = find(fontdb::Weight::NORMAL, fontdb::Style::Normal)?;
    let bold = find(fontdb::Weight::BOLD, fontdb::Style::Normal).unwrap_or(normal);
    Some(Faces {
        normal,
        bold,
        italic: find(fontdb::Weight::NORMAL, fontdb::Style::Italic).unwrap_or(normal),
        bold_italic: find(fontdb::Weight::BOLD, fontdb::Style::Italic).unwrap_or(bold),
    })
}

fn exact(weight: fontdb::Weight) -> Option<Weight> {
    Some(match weight.0 {
        100 => Weight::Thin,
        200 => Weight::ExtraLight,
        300 => Weight::Light,
        400 => Weight::Normal,
        500 => Weight::Medium,
        600 => Weight::Semibold,
        700 => Weight::Bold,
        800 => Weight::ExtraBold,
        900 => Weight::Black,
        _ => return None,
    })
}

/// `Font` pour une famille choisie à l'exécution. iced exige un nom `'static` : chaque nom
/// est conservé une seule fois dans une table (quelques octets par police choisie).
fn font_for(family: &str) -> Font {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    if family == crate::settings::DEFAULT_FONT {
        return MONO;
    }
    static NAMES: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut names = NAMES
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let name = *names
        .entry(family.to_owned())
        .or_insert_with(|| Box::leak(family.to_owned().into_boxed_str()));
    Font::with_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Noms de famille d'une police (ID 1 et typographique ID 16), tels que fontdb les voit.
    fn families(data: &[u8]) -> Vec<String> {
        let face = ttf_parser::Face::parse(data, 0).unwrap();
        face.names()
            .into_iter()
            .filter(|n| matches!(n.name_id, 1 | 16) && n.is_unicode())
            .filter_map(|n| n.to_string())
            .collect()
    }

    #[test]
    fn family_names_match_font_constants() {
        for data in &all()[..4] {
            assert!(families(data).iter().any(|f| f == "JetBrains Mono"));
        }
        for data in &all()[4..] {
            assert!(
                families(data).iter().any(|f| f == "Inter"),
                "{:?}",
                families(data)
            );
        }
    }

    #[test]
    fn embedded_font_is_always_measurable_and_unknown_fonts_are_not() {
        let (m, _) = measure_family(crate::settings::DEFAULT_FONT, 16.0).unwrap();
        assert!((m.width - 9.6).abs() < 1e-3, "{m:?}");
        assert!(measure_family("Police Qui N'Existe Pas 123", 14.0).is_none());
        assert_eq!(font_for(crate::settings::DEFAULT_FONT), MONO);
        assert_eq!(font_for("Fira Code"), font_for("Fira Code"));
    }

    use iced::advanced::graphics::text::{cosmic_text, to_attributes};

    /// Famille qui dessine un mot, avec les polices de `fonts` et, comme sous Windows, une
    /// police de secours proportionnelle dans toutes les épaisseurs.
    fn drawn_with(fonts: &[Cow<'static, [u8]>], font: Font) -> String {
        let mut db = fontdb::Database::new();
        for data in [UI_REGULAR, UI_SEMIBOLD, UI_BOLD] {
            db.load_font_data(data.to_vec());
        }
        let spare: Vec<_> = db.faces().cloned().collect();
        for mut face in spare {
            // Premiers secours de cosmic-text sous Windows, Linux et macOS.
            let names = ["Segoe UI", "Noto Sans", "DejaVu Sans", ".SF NS"];
            face.families = names
                .map(|name| (name.to_owned(), fontdb::Language::English_UnitedStates))
                .to_vec();
            db.remove_face(face.id);
            db.push_face_info(face);
        }
        for data in fonts {
            db.load_font_data(data.to_vec());
        }
        let mut system = cosmic_text::FontSystem::new_with_locale_and_db("fr".into(), db);
        let metrics = cosmic_text::Metrics::new(14.0, 18.0);
        let mut buffer = cosmic_text::Buffer::new(&mut system, metrics);
        let attrs = to_attributes(font);
        let basic = cosmic_text::Shaping::Basic;
        buffer.set_text(&mut system, "roselet", &attrs, basic, None);
        buffer.shape_until_scroll(&mut system, false);
        let run = buffer.layout_runs().next().unwrap();
        let face = system.db().face(run.glyphs[0].font_id).unwrap();
        face.families[0].0.clone()
    }

    /// Défaut vu sous Windows : le gras partait en police proportionnelle.
    #[test]
    fn every_terminal_face_is_drawn_with_the_terminal_font() {
        let fonts = &all()[..4];
        let Faces {
            normal,
            bold,
            italic,
            bold_italic,
        } = Faces::new(MONO);
        for font in [normal, bold, italic, bold_italic] {
            assert_eq!(drawn_with(fonts, font), "JetBrains Mono", "{font:?}");
        }
        // Le montage montre bien le défaut : sans correction, la police de secours est prise.
        assert_eq!(drawn_with(&[MONO_BOLD.into()], bold), "Segoe UI");
    }

    #[test]
    fn installed_fonts_ask_for_the_faces_they_have() {
        let faces = |fonts: &[&[u8]]| {
            let mut db = fontdb::Database::new();
            for data in fonts {
                db.load_font_data(data.to_vec());
            }
            faces_of(&db, "JetBrains Mono")
        };
        // Ni gras ni italique : la face normale partout.
        let alone = faces(&[MONO_REGULAR]).unwrap();
        assert_eq!(
            [alone.bold, alone.italic, alone.bold_italic],
            [alone.normal; 3]
        );
        // Un gras à 558, impossible à demander : texte gras en normal, dans la même police.
        let odd = faces(&[MONO_REGULAR, MONO_BOLD]).unwrap();
        assert_eq!(odd.bold, odd.normal);
        let bold = as_bold(MONO_BOLD);
        let full = faces(&[MONO_REGULAR, &bold, MONO_ITALIC]).unwrap();
        assert_eq!(full.bold.weight, Weight::Bold);
        assert_eq!(full.italic.style, Style::Italic);
        assert_eq!(faces(&[MONO_BOLD]), None);
    }

    #[test]
    fn window_icon_decodes() {
        assert!(window_icon().is_some());
    }

    #[test]
    fn jetbrains_mono_metrics() {
        let m = terminal_metrics(14.0);
        println!("{m:?}");
        assert!((m.width - 8.4).abs() < 1e-3, "{m:?}");
        assert!(m.height >= 17.0 && m.height <= 20.0, "{m:?}");
        // Toutes les graisses ont la même avance : pas de dérive entre gras et normal.
        for data in &all()[..4] {
            assert_eq!(CellMetrics::from_font(data, 14.0).unwrap().width, m.width);
        }
    }
}
