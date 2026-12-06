//! Validasi input sederhana yang mengumpulkan semua error per field, lalu
//! menghasilkan `400 VALIDATION_ERROR` dengan `details: { field: [pesan] }`.

use std::collections::BTreeMap;

use serde_json::json;

use super::{AppError, AppResult};

#[derive(Debug, Default)]
pub struct Validator {
    errors: BTreeMap<String, Vec<String>>,
}

impl Validator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mencatat `message` untuk `field` jika `ok` bernilai false.
    pub fn check(&mut self, ok: bool, field: &str, message: impl Into<String>) -> &mut Self {
        if !ok {
            self.add(field, message);
        }
        self
    }

    pub fn add(&mut self, field: &str, message: impl Into<String>) -> &mut Self {
        self.errors
            .entry(field.to_owned())
            .or_default()
            .push(message.into());
        self
    }

    /// Panjang string (dihitung per karakter, setelah trim) harus di antara `min` dan `max`.
    pub fn length(&mut self, value: &str, field: &str, min: usize, max: usize) -> &mut Self {
        let len = value.trim().chars().count();
        self.check(
            (min..=max).contains(&len),
            field,
            if min == max {
                format!("must be exactly {min} characters")
            } else if min <= 1 {
                format!("must be between 1 and {max} characters")
            } else {
                format!("must be between {min} and {max} characters")
            },
        )
    }

    /// URL opsional: kosong boleh; jika diisi harus URL http(s) atau path lokal situs
    /// (mis. `/posters/film.jpg`), tanpa spasi, maksimal 500 karakter.
    pub fn optional_url(&mut self, value: Option<&str>, field: &str) -> &mut Self {
        if let Some(v) = value.map(str::trim).filter(|v| !v.is_empty()) {
            let absolute = v.starts_with("https://") || v.starts_with("http://");
            // "//host" adalah URL lain-domain tanpa skema; hanya izinkan path satu garis miring.
            let local_path = v.starts_with('/') && !v.starts_with("//");
            self.check(
                (absolute || local_path) && v.len() <= 500 && !v.chars().any(char::is_whitespace),
                field,
                "must be an http(s) URL or a site path like /posters/file.jpg (max 500 characters)",
            );
        }
        self
    }

    pub fn finish(&self) -> AppResult<()> {
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(AppError::Validation(json!(self.errors)))
        }
    }
}

/// Validasi email sederhana (tanpa regex): satu `@`, bagian lokal dan domain tidak kosong,
/// domain mengandung titik, tanpa spasi, maksimal 191 karakter (batas kolom UNIQUE).
pub fn is_valid_email(email: &str) -> bool {
    let email = email.trim();
    if email.len() > 191 || email.chars().any(char::is_whitespace) {
        return false;
    }
    let mut parts = email.split('@');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(local), Some(domain), None) => {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !domain.contains("..")
        }
        _ => false,
    }
}

/// Slug URL: huruf kecil ASCII, angka, dan tanda hubung. "Orbit Sunyi!" → "orbit-sunyi".
pub fn slugify(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let mut dash = false;
    for c in input.trim().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !slug.is_empty() {
            slug.push('-');
            dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "item".to_owned()
    } else {
        slug
    }
}

/// Meng-escape `%`, `_`, dan `\` agar aman dipakai sebagai pola `LIKE`.
pub fn like_pattern(term: &str) -> String {
    let escaped = term
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_rules() {
        assert!(is_valid_email("rina@example.com"));
        assert!(is_valid_email("a.b+c@sub.example.co.id"));
        for bad in [
            "",
            "rina",
            "rina@",
            "@x.com",
            "a@b",
            "a@@b.com",
            "a b@c.com",
            "a@.com",
            "a@b..com",
        ] {
            assert!(!is_valid_email(bad), "{bad} should be invalid");
        }
    }

    #[test]
    fn slugify_handles_symbols_and_spaces() {
        assert_eq!(slugify("Orbit Sunyi"), "orbit-sunyi");
        assert_eq!(slugify("  Lari -- Sampai Senja!! "), "lari-sampai-senja");
        assert_eq!(slugify("Fiksi Ilmiah 2"), "fiksi-ilmiah-2");
        assert_eq!(slugify("!!!"), "item");
    }

    #[test]
    fn like_pattern_escapes_wildcards() {
        assert_eq!(like_pattern("50%_off"), "%50\\%\\_off%");
    }

    #[test]
    fn validator_collects_errors() {
        let mut v = Validator::new();
        v.length("", "title", 1, 10)
            .check(false, "durationMinutes", "too long")
            .optional_url(Some("ftp://x"), "posterUrl")
            .optional_url(Some(""), "trailerUrl");
        let AppError::Validation(details) = v.finish().unwrap_err() else {
            panic!("expected validation error")
        };
        assert!(details.get("title").is_some());
        assert!(details.get("durationMinutes").is_some());
        assert!(details.get("posterUrl").is_some());
        assert!(details.get("trailerUrl").is_none());
    }
}
