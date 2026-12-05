use std::cell::Cell;
use std::ffi::CString;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CodePage {
    Windows1251,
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
