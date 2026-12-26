//! Génère les fichiers d'icône (PNG de plusieurs tailles, et un `.ico` pour Windows) à partir du dessin de `logo.rs`, par
//! fonctions de distance avec anticrénelage.
//!
//! `cargo run -p roselet-app --example icon` → `crates/app/assets/icons/`

use std::path::Path;

use roselet_app::logo::{GRID, Shape, layers};

/// Distance signée à une forme (négative à l'intérieur), en unités de la grille.
fn distance(shape: Shape, x: f32, y: f32) -> f32 {
    match shape {
        Shape::Box(left, top, right, bottom, radius) => {
            let dx = (x - (left + right) / 2.0).abs() - (right - left) / 2.0 + radius;
            let dy = (y - (top + bottom) / 2.0).abs() - (bottom - top) / 2.0 + radius;
            dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
        }
        Shape::Circle(cx, cy, radius) => (x - cx).hypot(y - cy) - radius,
        Shape::Line(x0, y0, x1, y1, width) => {
            let (px, py, bx, by) = (x - x0, y - y0, x1 - x0, y1 - y0);
            let t = ((px * bx + py * by) / (bx * bx + by * by)).clamp(0.0, 1.0);
            (px - bx * t).hypot(py - by * t) - width / 2.0
        }
    }
}

/// Image RGBA (alpha non prémultiplié) de `size` pixels de côté.
fn render(size: u32) -> Vec<u8> {
    let pixel = GRID / size as f32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for j in 0..size {
        for i in 0..size {
            let (x, y) = ((i as f32 + 0.5) * pixel, (j as f32 + 0.5) * pixel);
            // Peintre : chaque forme par-dessus les précédentes (couleurs prémultipliées).
            let mut out = [0.0_f32; 4];
            for &(shape, color) in layers(size as f32) {
                let cover = (0.5 - distance(shape, x, y) / pixel).clamp(0.0, 1.0);
                let ink = [color.r, color.g, color.b, 1.0];
                for (o, i) in out.iter_mut().zip(ink) {
                    *o = i * cover + *o * (1.0 - cover);
                }
            }
            let alpha = out[3];
            let straight = |v: f32| if alpha > 0.0 { v / alpha } else { 0.0 };
            for v in [straight(out[0]), straight(out[1]), straight(out[2]), alpha] {
                rgba.push((v * 255.0).round() as u8);
            }
        }
    }
    rgba
}

fn write_png(path: &Path, size: u32, rgba: &[u8]) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).expect("création du PNG"));
    let mut encoder = png::Encoder::new(file, size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("en-tête PNG");
    writer.write_image_data(rgba).expect("données PNG");
}

/// Image `.ico` : lignes de bas en haut en BGRA, puis un masque vide (l'alpha suffit).
fn ico_bitmap(size: u32, rgba: &[u8]) -> Vec<u8> {
    let mask = (size.div_ceil(32) * 4 * size) as usize;
    let mut out = Vec::new();
    // En-tête BITMAPINFOHEADER ; hauteur doublée, car le masque suit l'image.
    for v in [40, size, size * 2, 1 | (32 << 16), 0, 0, 0, 0, 0, 0] {
        out.extend(u32::to_le_bytes(v));
    }
    for row in rgba.chunks_exact(size as usize * 4).rev() {
        for px in row.as_chunks::<4>().0 {
            out.extend([px[2], px[1], px[0], px[3]]);
        }
    }
    out.resize(out.len() + mask, 0);
    out
}

fn write_ico(path: &Path, sizes: &[u32]) {
    let images: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&size| ico_bitmap(size, &render(size)))
        .collect();
    let mut out = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut offset = 6 + 16 * sizes.len();
    for (&size, image) in sizes.iter().zip(&images) {
        // 0 veut dire 256.
        let side = u8::try_from(size).unwrap_or(0);
        out.extend([side, side, 0, 0, 1, 0, 32, 0]);
        out.extend((image.len() as u32).to_le_bytes());
        out.extend((offset as u32).to_le_bytes());
        offset += image.len();
    }
    out.extend(images.concat());
    std::fs::write(path, out).expect("création du .ico");
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
    std::fs::create_dir_all(&dir).expect("dossier des icônes");
    for size in [16, 32, 64, 128, 256, 512] {
        let path = dir.join(format!("{size}x{size}.png"));
        write_png(&path, size, &render(size));
        println!("{}", path.display());
    }
    let path = dir.join("roselet.ico");
    write_ico(&path, &[16, 20, 24, 32, 40, 48, 64, 128, 256]);
    println!("{}", path.display());
}
