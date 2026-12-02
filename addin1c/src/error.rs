use std::{error::Error, fmt};

/// Language of messages passed to 1C:Enterprise.
///
/// Set by the platform via `SetUserInterfaceLanguageCode` (when `SetPlatformCapabilities`
/// returns 3 or more) or via `SetLocale` otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Ru,
}

impl Lang {
    /// Two-letter interface language code, e.g. "ru", "en".
    pub fn from_language_code(code: &[u16]) -> Lang {
        if starts_with_ru(code) {
            Lang::Ru
        } else {
            Lang::En
        }
    }

    /// Locale passed to `SetLocale`, e.g. "rus_rus", "usa_usa" (native add-ins)
    /// or "ru_RU" (COM add-ins).
    pub fn from_locale(locale: &[u16]) -> Lang {
        Self::from_language_code(locale)
    }
}

fn starts_with_ru(s: &[u16]) -> bool {
    matches!(s, [r, u, ..] if (*r | 0x20) == b'r' as u16 && (*u | 0x20) == b'u' as u16)
}

/// Kind of a 1C value, used in error messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Undefined,
    Bool,
    /// Integer number (`i32`)
    Integer,
    /// Number (`f64`)
    Number,
    Date,
    String,
    /// String that is not valid UTF-16
    InvalidString,
    Blob,
    /// Type not supported by the library
    Other,
}

impl ValueKind {
    pub fn name(self, lang: Lang) -> &'static str {
        match (lang, self) {
            (Lang::Ru, ValueKind::Undefined) => "Неопределено",
            (Lang::Ru, ValueKind::Bool) => "Булево",
            (Lang::Ru, ValueKind::Integer) => "Число (целое)",
            (Lang::Ru, ValueKind::Number) => "Число",
            (Lang::Ru, ValueKind::Date) => "Дата",
            (Lang::Ru, ValueKind::String) => "Строка",
            (Lang::Ru, ValueKind::InvalidString) => "Строка (некорректная UTF-16)",
            (Lang::Ru, ValueKind::Blob) => "ДвоичныеДанные",
            (Lang::Ru, ValueKind::Other) => "неподдерживаемый тип",
            (Lang::En, ValueKind::Undefined) => "Undefined",
            (Lang::En, ValueKind::Bool) => "Boolean",
            (Lang::En, ValueKind::Integer) => "Number (integer)",
            (Lang::En, ValueKind::Number) => "Number",
            (Lang::En, ValueKind::Date) => "Date",
            (Lang::En, ValueKind::String) => "String",
            (Lang::En, ValueKind::InvalidString) => "String (invalid UTF-16)",
            (Lang::En, ValueKind::Blob) => "BinaryData",
            (Lang::En, ValueKind::Other) => "unsupported type",
        }
    }
}

/// The value has a type other than expected.
#[derive(Debug, Clone)]
pub struct IncompatibleTypeError {
    pub expected: ValueKind,
    pub actual: ValueKind,
    /// Zero-based index of the method parameter, `None` for property values and return values.
    pub param: Option<usize>,
    pub lang: Lang,
}

impl fmt::Display for IncompatibleTypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (expected, actual) = (self.expected.name(self.lang), self.actual.name(self.lang));
        match (self.lang, self.param) {
            (Lang::Ru, Some(p)) => write!(
                f,
                "параметр {}: ожидалось {expected}, получено {actual}",
                p + 1
            ),
            (Lang::Ru, None) => write!(f, "ожидалось {expected}, получено {actual}"),
            (Lang::En, Some(p)) => {
                write!(f, "parameter {}: expected {expected}, got {actual}", p + 1)
            }
            (Lang::En, None) => write!(f, "expected {expected}, got {actual}"),
        }
    }
}

impl Error for IncompatibleTypeError {}

/// Wrong number of parameters passed to a method.
#[derive(Debug, Clone)]
pub struct ParamCountError {
    pub expected: usize,
    pub actual: usize,
    pub lang: Lang,
}

impl fmt::Display for ParamCountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.lang {
            Lang::Ru => write!(
                f,
                "неверное количество параметров: ожидалось {}, передано {}",
                self.expected, self.actual
            ),
            Lang::En => write!(
                f,
                "wrong number of parameters: expected {}, got {}",
                self.expected, self.actual
            ),
        }
    }
}

impl Error for ParamCountError {}

/// Panic inside a method or property handler.
#[derive(Debug, Clone)]
pub struct PanicError {
    pub message: String,
    pub lang: Lang,
}

impl fmt::Display for PanicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.lang {
            Lang::Ru => write!(f, "паника: {}", self.message),
            Lang::En => write!(f, "panic: {}", self.message),
        }
    }
}

impl Error for PanicError {}

/// What failed: a method call or a property access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorTarget {
    Method,
    PropertyGet,
    PropertySet,
}

/// Error of a [`SimpleAddin`](crate::SimpleAddin) method or property with context:
/// what failed and the name of the method/property in the user's language.
///
/// `Display` gives only the message of the original error, e.g.
/// `параметр 2: ожидалось Число (целое), получено Строка`: the place of the error
/// is visible in the 1C call stack. The original error is available via
/// [`AddinError::inner`] or [`Error::source`].
#[derive(Debug)]
pub struct AddinError {
    pub target: ErrorTarget,
    /// Name of the method or property in the user's language.
    pub name: String,
    pub lang: Lang,
    inner: Box<dyn Error>,
}

impl AddinError {
    pub fn new(target: ErrorTarget, name: String, lang: Lang, inner: Box<dyn Error>) -> Self {
        Self {
            target,
            name,
            lang,
            inner,
        }
    }

    pub fn inner(&self) -> &(dyn Error + 'static) {
        self.inner.as_ref()
    }

    pub fn into_inner(self) -> Box<dyn Error> {
        self.inner
    }
}

impl fmt::Display for AddinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl Error for AddinError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.inner.as_ref())
    }
}

/// Message codes for [`Connection::add_error`](crate::Connection::add_error) (`ADDIN_E_*`).
pub mod message_code {
    /// Message without an icon
    pub const NONE: u16 = 1000;
    /// Message with the ">" icon
    pub const ORDINARY: u16 = 1001;
    /// Message with the "!" icon
    pub const ATTENTION: u16 = 1002;
    /// Message with the "!!" icon
    pub const IMPORTANT: u16 = 1003;
    /// Message with the "!!!" icon
    pub const VERY_IMPORTANT: u16 = 1004;
    /// Message with the "i" icon
    pub const INFO: u16 = 1005;
    /// Error message ("!!!" icon in 1C:Enterprise 8)
    pub const FAIL: u16 = 1006;
    /// Modal message box with the exclamation icon
    pub const MSGBOX_ATTENTION: u16 = 1007;
    /// Modal message box with the information icon
    pub const MSGBOX_INFO: u16 = 1008;
    /// Modal message box with the error icon
    pub const MSGBOX_FAIL: u16 = 1009;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Vec<u16> {
        v.encode_utf16().collect()
    }

    #[test]
    fn lang_detection() {
        assert_eq!(Lang::from_language_code(&s("ru")), Lang::Ru);
        assert_eq!(Lang::from_language_code(&s("en")), Lang::En);
        assert_eq!(Lang::from_language_code(&s("")), Lang::En);
        assert_eq!(Lang::from_locale(&s("rus_rus")), Lang::Ru);
        assert_eq!(Lang::from_locale(&s("ru_RU")), Lang::Ru);
        assert_eq!(Lang::from_locale(&s("usa_usa")), Lang::En);
    }

    #[test]
    fn messages() {
        let err = IncompatibleTypeError {
            expected: ValueKind::Integer,
            actual: ValueKind::String,
            param: Some(1),
            lang: Lang::Ru,
        };
        let err = AddinError::new(ErrorTarget::Method, "Метод1".into(), Lang::Ru, err.into());
        assert_eq!(
            err.to_string(),
            "параметр 2: ожидалось Число (целое), получено Строка"
        );
        assert_eq!(err.name, "Метод1");

        let err = IncompatibleTypeError {
            expected: ValueKind::Bool,
            actual: ValueKind::Undefined,
            param: None,
            lang: Lang::En,
        };
        assert_eq!(err.to_string(), "expected Boolean, got Undefined");
    }
}
