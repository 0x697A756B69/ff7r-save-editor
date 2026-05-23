//! Optional portraits supplied by the user.
//!
//! The application ships no game artwork. The user drops their own images in one
//! fixed folder; this module reads only that folder, only files whose name is on a
//! whitelist, and returns them as data URLs. The UI never provides a path.

use std::fs;
use std::io::Read;
use std::path::Path;

use serde::Serialize;

use crate::access::AppError;

/// Largest accepted image (5 MiB).
pub const MAX_PORTRAIT_BYTES: u64 = 5 * 1024 * 1024;

/// Character names the UI may ask for (file stem, lower case).
pub const PORTRAIT_NAMES: [&str; 7] = [
    "cloud", "barret", "tifa", "aerith", "redxiii", "yuffie", "sonon",
];

/// Accepted extensions.
pub const PORTRAIT_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// One portrait ready for the UI.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PortraitDto {
    /// Whitelisted character name.
    pub name: String,
    /// `data:` URL of the image.
    pub data_url: String,
}

/// Image type recognized from magic bytes.
fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

/// Validates a file name of the form `<whitelisted name>.<whitelisted extension>`.
///
/// # Errors
/// `path_traversal` for separators or dots in the stem, `not_allowed` otherwise.
pub fn check_file_name(file_name: &str) -> Result<(&str, &str), AppError> {
    if file_name.contains(['/', '\\', ':', '\0']) || file_name.contains("..") {
        return Err(AppError::new("path_traversal", "separator in file name"));
    }
    let (stem, ext) = file_name
        .rsplit_once('.')
        .ok_or_else(|| AppError::new("not_allowed", "no extension"))?;
    if !PORTRAIT_NAMES.contains(&stem) {
        return Err(AppError::new("not_allowed", "unknown portrait name"));
    }
    if !PORTRAIT_EXTENSIONS.contains(&ext) {
        return Err(AppError::new("not_allowed", "extension not accepted"));
    }
    Ok((stem, ext))
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn sextet(v: u32, shift: u32) -> char {
    let idx = usize::try_from((v >> shift) & 63).unwrap_or(0);
    char::from(ALPHABET.get(idx).copied().unwrap_or(b'='))
}

/// Standard base64 with padding.
pub fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3).saturating_mul(4));
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk.first().copied().unwrap_or(0));
        let b1 = u32::from(chunk.get(1).copied().unwrap_or(0));
        let b2 = u32::from(chunk.get(2).copied().unwrap_or(0));
        let v = (b0 << 16) | (b1 << 8) | b2;
        out.push(sextet(v, 18));
        out.push(sextet(v, 12));
        out.push(if chunk.len() > 1 { sextet(v, 6) } else { '=' });
        out.push(if chunk.len() > 2 { sextet(v, 0) } else { '=' });
    }
    out
}

/// Reads one portrait from `dir`, checking name, kind, size and magic bytes.
///
/// # Errors
/// Returns an [`AppError`] for the first rule violated.
pub fn read_portrait(dir: &Path, file_name: &str) -> Result<PortraitDto, AppError> {
    let (stem, ext) = check_file_name(file_name)?;
    let path = dir.join(file_name);
    let meta =
        fs::symlink_metadata(&path).map_err(|e| AppError::new("io", e.kind().to_string()))?;
    if !meta.is_file() {
        return Err(AppError::new("not_allowed", "not a regular file"));
    }
    if meta.len() > MAX_PORTRAIT_BYTES {
        return Err(AppError::new("too_large", format!("{} bytes", meta.len())));
    }
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|f| {
            f.take(MAX_PORTRAIT_BYTES.saturating_add(1))
                .read_to_end(&mut bytes)
        })
        .map_err(|e| AppError::new("io", e.kind().to_string()))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_PORTRAIT_BYTES {
        return Err(AppError::new("too_large", "image over 5 MiB"));
    }
    let mime = sniff(&bytes).ok_or_else(|| AppError::new("not_an_image", "unknown magic bytes"))?;
    let declared_ok = matches!(
        (ext, mime),
        ("png", "image/png") | ("jpg" | "jpeg", "image/jpeg") | ("webp", "image/webp")
    );
    if !declared_ok {
        return Err(AppError::new(
            "not_an_image",
            "extension does not match content",
        ));
    }
    Ok(PortraitDto {
        name: stem.to_owned(),
        data_url: format!("data:{mime};base64,{}", base64(&bytes)),
    })
}

/// Loads every valid portrait of `dir`. Missing folder or invalid files are skipped:
/// the UI then falls back to its built-in emblem.
pub fn load_dir(dir: &Path) -> Vec<PortraitDto> {
    let mut found = Vec::new();
    for name in PORTRAIT_NAMES {
        for ext in PORTRAIT_EXTENSIONS {
            if let Ok(p) = read_portrait(dir, &format!("{name}.{ext}")) {
                found.push(p);
                break;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ff7r-portraits-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

    #[test]
    fn base64_matches_reference() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn traversal_is_refused() {
        for bad in [
            "../cloud.png",
            "..\\cloud.png",
            "a/cloud.png",
            "C:cloud.png",
            "cloud..png",
        ] {
            assert_eq!(
                check_file_name(bad).unwrap_err().code,
                "path_traversal",
                "{bad}"
            );
        }
    }

    #[test]
    fn unknown_name_or_extension_refused() {
        assert_eq!(
            check_file_name("sephiroth.png").unwrap_err().code,
            "not_allowed"
        );
        assert_eq!(
            check_file_name("cloud.gif").unwrap_err().code,
            "not_allowed"
        );
        assert_eq!(check_file_name("cloud").unwrap_err().code, "not_allowed");
        assert!(check_file_name("redxiii.webp").is_ok());
    }

    #[test]
    fn valid_png_is_returned_as_data_url() {
        let d = tmp("ok");
        fs::write(d.join("cloud.png"), PNG).unwrap();
        let all = load_dir(&d);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, "cloud");
        assert!(
            all[0]
                .data_url
                .starts_with("data:image/png;base64,iVBORw0KGgo")
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn wrong_magic_bytes_refused() {
        let d = tmp("magic");
        fs::write(d.join("tifa.png"), b"GIF89a not a png").unwrap();
        assert_eq!(
            read_portrait(&d, "tifa.png").unwrap_err().code,
            "not_an_image"
        );
        fs::write(d.join("barret.jpg"), PNG).unwrap();
        assert_eq!(
            read_portrait(&d, "barret.jpg").unwrap_err().code,
            "not_an_image"
        );
        assert!(load_dir(&d).is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn oversized_image_refused() {
        let d = tmp("big");
        let mut data = PNG.to_vec();
        data.resize(usize::try_from(MAX_PORTRAIT_BYTES).unwrap() + 1, 0);
        fs::write(d.join("aerith.png"), data).unwrap();
        assert_eq!(
            read_portrait(&d, "aerith.png").unwrap_err().code,
            "too_large"
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn missing_folder_gives_empty_list() {
        assert!(load_dir(Path::new("does-not-exist-ff7r")).is_empty());
    }
}
