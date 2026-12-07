use std::{ops::Deref, slice::from_raw_parts};

#[derive(PartialEq)]
pub struct CStr1C([u16]);

impl CStr1C {
    /// Wraps a raw 1C string with a safe string wrapper.
    ///
    /// # SAFETY
    ///
    /// Slice must be a nul-terminated string.
    pub const unsafe fn from_bytes_unchecked(bytes: &[u16]) -> &Self {
        debug_assert!(!bytes.is_empty() && bytes[bytes.len() - 1] == 0);
        unsafe { &*(bytes as *const [u16] as *const CStr1C) }
    }

    /// Wraps a raw 1C string with a safe string wrapper.
    ///
    /// # SAFETY
    ///
    /// The memory pointed to by ptr must contain a valid nul-terminated string.
    pub unsafe fn from_ptr<'a>(s: *const u16) -> &'a Self {
        let mut len = 0;
        while *s.add(len) != 0 {
            len += 1;
        }
        len += 1;

        CStr1C::from_bytes_unchecked(from_raw_parts(s, len))
    }

    /// Returns the string without the trailing nul.
    pub fn as_slice_without_nul(&self) -> &[u16] {
        match self.0.split_last() {
            Some((0, rest)) => rest,
            _ => &self.0,
        }
    }

    /// Compares two strings ignoring case (Unicode-aware, including Cyrillic).
    pub fn eq_ignore_case(&self, other: &CStr1C) -> bool {
        let a = self.as_slice_without_nul();
        let b = other.as_slice_without_nul();
        if a == b {
            return true;
        }
        // Fast path: walk both strings char by char, lowercasing only differing chars.
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            let (x, y) = (a[i], b[j]);
            if x == y && !is_surrogate(x) {
                i += 1;
                j += 1;
                continue;
            }
            if x < 0x80 && y < 0x80 {
                if !(x as u8).eq_ignore_ascii_case(&(y as u8)) {
                    return false;
                }
                i += 1;
                j += 1;
                continue;
            }
            let (cx, lx) = decode_char(&a[i..]);
            let (cy, ly) = decode_char(&b[j..]);
            if cx != cy {
                let (mut lowx, mut lowy) = (cx.to_lowercase(), cy.to_lowercase());
                if lowx.len() != 1 || lowy.len() != 1 {
                    // a char lowercases to several chars (e.g. 'İ'): compare the rest fully
                    return to_lowercase_chars(&a[i..]).eq(to_lowercase_chars(&b[j..]));
                }
                if lowx.next() != lowy.next() {
                    return false;
                }
            }
            i += lx;
            j += ly;
        }
        i == a.len() && j == b.len()
    }
}

fn is_surrogate(c: u16) -> bool {
    (0xD800..0xE000).contains(&c)
}

/// The first char of the string and its length in UTF-16 units.
fn decode_char(s: &[u16]) -> (char, usize) {
    match char::decode_utf16(s.iter().copied()).next() {
        Some(Ok(c)) => (c, c.len_utf16()),
        _ => (char::REPLACEMENT_CHARACTER, 1),
    }
}

fn to_lowercase_chars(s: &[u16]) -> impl Iterator<Item = char> + '_ {
    char::decode_utf16(s.iter().copied())
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .flat_map(char::to_lowercase)
}

impl AsRef<CStr1C> for CStr1C {
    fn as_ref(&self) -> &CStr1C {
        self
    }
}

impl Deref for CStr1C {
    type Target = [u16];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub struct CString1C(Vec<u16>);

impl CString1C {
    pub fn new(str: &str) -> Self {
        let mut buf = Vec::with_capacity(str.len() + 1);
        buf.extend(str.encode_utf16());
        buf.push(0);
        Self(buf)
    }
}

impl Deref for CString1C {
    type Target = CStr1C;

    fn deref(&self) -> &Self::Target {
        unsafe { CStr1C::from_bytes_unchecked(self.0.as_ref()) }
    }
}

impl AsRef<CStr1C> for CString1C {
    fn as_ref(&self) -> &CStr1C {
        self
    }
}

impl From<&str> for CString1C {
    fn from(value: &str) -> Self {
        CString1C::new(value)
    }
}

/// Null terminated utf-16 static string, used for names
#[macro_export]
macro_rules! cstr1c {
    ($text:expr) => {
        const { unsafe { addin1c::CStr1C::from_bytes_unchecked(&addin1c::utf16_null!($text)) } }
    };
}

#[cfg(test)]
mod tests {
    use super::{to_lowercase_chars, CStr1C, CString1C};

    #[test]
    fn eq_ignore_case() {
        let a = CString1C::new("МойМетод1");
        assert!(a.eq_ignore_case(&CString1C::new("моймЕТОД1")));
        assert!(a.eq_ignore_case(&CString1C::new("МОЙМЕТОД1")));
        assert!(!a.eq_ignore_case(&CString1C::new("МойМетод2")));
        assert!(!a.eq_ignore_case(&CString1C::new("МойМетод")));
        assert!(CString1C::new("Ёлка").eq_ignore_case(&CString1C::new("ёЛКА")));
        assert!(CString1C::new("Method").eq_ignore_case(&CString1C::new("METHOD")));
    }

    /// The fast path gives the same result as the full comparison of lowercased strings.
    #[test]
    fn eq_ignore_case_matches_reference() {
        fn reference(a: &[u16], b: &[u16]) -> bool {
            to_lowercase_chars(a).eq(to_lowercase_chars(b))
        }
        let words: Vec<Vec<u16>> = [
            "",
            "a",
            "A",
            "ab",
            "AB",
            "aB",
            "abc",
            "Метод",
            "МЕТОД",
            "метод",
            "Метод1",
            "МетодА",
            "Ёлка",
            "ёЛКА",
            "елка",
            "İ",
            "i\u{307}",
            "i",
            "I",
            "ß",
            "SS",
            "ss",
            "\u{10400}",
            "\u{10428}",
            "x\u{10400}y",
            "X\u{10428}Y",
            "ǅ",
            "ǆ",
            "Ǆ",
            "Σ",
            "σ",
            "ς",
        ]
        .iter()
        .map(|w| w.encode_utf16().collect())
        .chain([
            vec![0xD800],
            vec![0xDC00],
            vec![0x41, 0xD800],
            vec![0x61, 0xDC00],
            vec![0xD801, 0xDC00],
            vec![0xD801, 0xDC28],
        ])
        .collect();
        for a in &words {
            for b in &words {
                let (ca, cb) = (with_nul(a), with_nul(b));
                let (ca, cb) = unsafe {
                    (
                        CStr1C::from_bytes_unchecked(&ca),
                        CStr1C::from_bytes_unchecked(&cb),
                    )
                };
                assert_eq!(ca.eq_ignore_case(cb), reference(a, b), "{a:x?} vs {b:x?}");
            }
        }
    }

    fn with_nul(s: &[u16]) -> Vec<u16> {
        let mut v = s.to_vec();
        v.push(0);
        v
    }
}
