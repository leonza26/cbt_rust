use std::io::Cursor;

use image::ImageFormat;
use image::imageops::FilterType;

/// Mengonversi gambar (PNG/JPG/GIF/BMP/WebP) ke format WebP ringan untuk LAN sekolah.
pub fn encode_image_to_webp(bytes: &[u8]) -> laravel::Result<Vec<u8>> {
    let mut img = image::load_from_memory(bytes)
        .map_err(|err| laravel::Error::msg(format!("Gambar tidak valid atau rusak: {err}")))?;

    if img.width() > 1600 || img.height() > 1600 {
        img = img.resize(1600, 1600, FilterType::Lanczos3);
    }

    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::WebP)
        .map_err(|err| laravel::Error::msg(format!("Gagal mengonversi gambar ke WebP: {err}")))?;

    Ok(out.into_inner())
}

pub fn slugify_directory(raw: &str) -> String {
    let mut slug = String::with_capacity(raw.len());
    let mut prev_dash = false;

    for ch in raw.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }

    let trimmed = slug.trim_matches('-').to_owned();
    if trimmed.is_empty() {
        format!("dir-{}", laravel::str::random(6).to_ascii_lowercase())
    } else {
        trimmed.chars().take(100).collect()
    }
}

pub fn is_supported_image_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp"
    )
}

pub fn normalize_audio_ext(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "mp3" => Some("mp3"),
        "wav" => Some("wav"),
        "ogg" | "oga" => Some("ogg"),
        "m4a" => Some("m4a"),
        _ => None,
    }
}
