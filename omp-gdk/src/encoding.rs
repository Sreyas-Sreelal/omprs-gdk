use std::cell::Cell;
use std::ffi::CString;
/// Character encoding used when marshaling strings between Rust (`UTF-8`) and
/// the open.mp / SA-MP client (which expects single-byte Windows ANSI code pages
/// for non-ASCII text such as Cyrillic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CodePage {
    /// Windows-1251 (Cyrillic)
    Windows1251,
    /// UTF-8 passthrough (default)
    UTF8,
}

impl From<CodePage> for &'static encoding_rs::Encoding {
    fn from(code_page: CodePage) -> Self {
        match code_page {
            CodePage::Windows1251 => encoding_rs::WINDOWS_1251,
            CodePage::UTF8 => encoding_rs::UTF_8,
        }
    }
}

thread_local! {
    static ACTIVE_ENCODING: Cell<&'static encoding_rs::Encoding> =
        const { Cell::new(encoding_rs::UTF_8) };
}

/// Sets the active [`CodePage`] used to encode outgoing `&str` arguments and
/// decode incoming [`StringView`](crate::types::stringview::StringView) data
/// on the current server thread.
///
/// Defaults to [`CodePage::UTF8`]. Call this once during startup (for example
/// inside your `#[main]` function) if your server targets clients running under
/// a non-UTF-8 Windows ANSI code page such as [`CodePage::Windows1251`].
///
/// ```no_run
/// use omp_gdk::{set_code_page, CodePage};
///
/// set_code_page(CodePage::Windows1251);
/// ```
pub fn set_code_page(code_page: CodePage) {
    ACTIVE_ENCODING.set(code_page.into());
}

pub fn encode_string(input: &str) -> CString {
    let encoding = ACTIVE_ENCODING.get();
    let (encoded, _, _) = encoding.encode(input);

    CString::new(
        &encoded[..encoded
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(encoded.len())],
    )
    .unwrap()
}

pub fn decode_string(input: &[u8]) -> String {
    let encoding = ACTIVE_ENCODING.get();
    let (decoded, _) = encoding.decode_without_bom_handling(input);
    decoded.into_owned()
}
