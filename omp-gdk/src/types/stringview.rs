#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct StringView {
    size: usize,
    data: *const std::ffi::c_char,
}

impl Default for StringView {
    fn default() -> Self {
        Self::new(std::ptr::null(), 0)
    }
}

impl StringView {
    pub fn new(data: *const std::ffi::c_char, size: usize) -> Self {
        StringView { data, size }
    }

    pub fn get_data(&self) -> String {
        if self.data.is_null() || self.size == 0 {
            return String::new();
        }
        let bytes = unsafe { std::slice::from_raw_parts(self.data.cast::<u8>(), self.size) };
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        crate::encoding::decode_string(&bytes[..end])
    }
}

impl From<&str> for StringView {
    fn from(value: &str) -> Self {
        StringView {
            data: value.as_ptr().cast(),
            size: value.len(),
        }
    }
}
