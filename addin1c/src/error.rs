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

/// An error that can give its message in the user's language.
///
/// `Display` gives the English message (as usual in Rust), [`LocalizedError::message`] -
/// the message in the given language. To pass your own type implementing this trait
/// to the library, box it with [`localized`].
pub trait LocalizedError: Error {
    fn message(&self, lang: Lang) -> String;
}

/// Boxes an error implementing [`LocalizedError`] so that the library can find its translation
/// (a plain `Box<dyn Error>` loses the information that the type implements the trait).
pub fn localized<E: LocalizedError + 'static>(err: E) -> Box<dyn Error> {
    Box::new(LocalizedBox(Box::new(err)))
}

#[derive(Debug)]
struct LocalizedBox(Box<dyn LocalizedError>);

impl fmt::Display for LocalizedBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Error for LocalizedBox {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}

/// The message of the error in the given language.
///
/// Errors of the library, [`Localized`], [`Context`] and errors boxed with [`localized`]
/// are translated; for other errors the `Display` text is used (usually English).
pub fn localize(err: &(dyn Error + 'static), lang: Lang) -> String {
    if let Some(e) = err.downcast_ref::<AddinError>() {
        return localize(e.inner(), lang);
    }
    if let Some(e) = err.downcast_ref::<Context>() {
        return e.message(lang);
    }
    if let Some(e) = err.downcast_ref::<Localized>() {
        return e.message(lang);
    }
    if let Some(e) = err.downcast_ref::<LocalizedBox>() {
        return e.0.message(lang);
    }
    if let Some(e) = err.downcast_ref::<IncompatibleTypeError>() {
        return e.message(lang);
    }
    if let Some(e) = err.downcast_ref::<ParamCountError>() {
        return e.message(lang);
    }
    if let Some(e) = err.downcast_ref::<PanicError>() {
        return e.message(lang);
    }
    err.to_string()
}

/// An error with the message in Russian and English, see [`addin_error!`](crate::addin_error).
#[derive(Debug, Clone)]
pub struct Localized {
    pub ru: String,
    pub en: String,
}

impl Localized {
    pub fn new(ru: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            ru: ru.into(),
            en: en.into(),
        }
    }

    fn text(&self, lang: Lang) -> &str {
        match lang {
            Lang::Ru => &self.ru,
            Lang::En => &self.en,
        }
    }
}

impl fmt::Display for Localized {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.en)
    }
}

impl Error for Localized {}

impl LocalizedError for Localized {
    fn message(&self, lang: Lang) -> String {
        self.text(lang).to_owned()
    }
}

/// An error with the message in Russian and English: `Box<dyn Error>`.
///
/// ```ignore
/// return Err(addin_error!(ru: "Не найден ключ {key}", en: "Key {key} not found"));
/// ```
///
/// Format arguments may be passed after the messages; they are evaluated once for each language,
/// so prefer variables captured in the format string.
#[macro_export]
macro_rules! addin_error {
    (ru: $ru:literal, en: $en:literal $(, $arg:expr)* $(,)?) => {
        ::std::boxed::Box::<dyn ::std::error::Error>::from($crate::Localized::new(
            ::std::format!($ru $(, $arg)*),
            ::std::format!($en $(, $arg)*),
        ))
    };
}

/// An error with a translated description of what failed: `<context>: <original error>`.
///
/// Created by [`ResultExt::context`]. The original error is translated if possible
/// (see [`localize`]), otherwise its text is used as is: the user reads the main thing in
/// their language, and the original text remains as a detail for diagnostics.
#[derive(Debug)]
pub struct Context {
    pub text: Localized,
    inner: Box<dyn Error>,
}

impl Context {
    pub fn new(text: Localized, inner: Box<dyn Error>) -> Self {
        Self { text, inner }
    }

    pub fn inner(&self) -> &(dyn Error + 'static) {
        self.inner.as_ref()
    }
}

impl fmt::Display for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.text.en, self.inner)
    }
}

impl Error for Context {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.inner.as_ref())
    }
}

impl LocalizedError for Context {
    fn message(&self, lang: Lang) -> String {
        format!("{}: {}", self.text.text(lang), localize(self.inner(), lang))
    }
}

/// Adds a translated description to an error.
///
/// ```ignore
/// let config: Config = serde_json::from_str(&text)
///     .context("Некорректные настройки", "Invalid settings")?;
/// // ru: "Некорректные настройки: expected value at line 1 column 5"
/// ```
pub trait ResultExt<T> {
    fn context(self, ru: impl Into<String>, en: impl Into<String>) -> Result<T, Box<dyn Error>>;

    /// Like [`ResultExt::context`], the description is created only on error.
    fn with_context<R: Into<String>, E: Into<String>>(
        self,
        f: impl FnOnce() -> (R, E),
    ) -> Result<T, Box<dyn Error>>;
}

impl<T, E: Into<Box<dyn Error>>> ResultExt<T> for Result<T, E> {
    fn context(self, ru: impl Into<String>, en: impl Into<String>) -> Result<T, Box<dyn Error>> {
        self.map_err(|e| Context::new(Localized::new(ru, en), e.into()).into())
    }

    fn with_context<R: Into<String>, En: Into<String>>(
        self,
        f: impl FnOnce() -> (R, En),
    ) -> Result<T, Box<dyn Error>> {
        self.map_err(|e| {
            let (ru, en) = f();
            Context::new(Localized::new(ru, en), e.into()).into()
        })
    }
}

/// The value has a type other than expected.
#[derive(Debug, Clone)]
pub struct IncompatibleTypeError {
    pub expected: ValueKind,
    pub actual: ValueKind,
    /// Zero-based index of the method parameter, `None` for property values and return values.
    pub param: Option<usize>,
}

impl LocalizedError for IncompatibleTypeError {
    fn message(&self, lang: Lang) -> String {
        let (expected, actual) = (self.expected.name(lang), self.actual.name(lang));
        match (lang, self.param) {
            (Lang::Ru, Some(p)) => {
                format!(
                    "параметр {}: ожидалось {expected}, получено {actual}",
                    p + 1
                )
            }
            (Lang::Ru, None) => format!("ожидалось {expected}, получено {actual}"),
            (Lang::En, Some(p)) => {
                format!("parameter {}: expected {expected}, got {actual}", p + 1)
            }
            (Lang::En, None) => format!("expected {expected}, got {actual}"),
        }
    }
}

impl fmt::Display for IncompatibleTypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Lang::En))
    }
}

impl Error for IncompatibleTypeError {}

/// Wrong number of parameters passed to a method.
#[derive(Debug, Clone)]
pub struct ParamCountError {
    pub expected: usize,
    pub actual: usize,
}

impl LocalizedError for ParamCountError {
    fn message(&self, lang: Lang) -> String {
        match lang {
            Lang::Ru => format!(
                "неверное количество параметров: ожидалось {}, передано {}",
                self.expected, self.actual
            ),
            Lang::En => format!(
                "wrong number of parameters: expected {}, got {}",
                self.expected, self.actual
            ),
        }
    }
}

impl fmt::Display for ParamCountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Lang::En))
    }
}

impl Error for ParamCountError {}

/// Panic inside a method or property handler.
#[derive(Debug, Clone)]
pub struct PanicError {
    pub message: String,
}

impl LocalizedError for PanicError {
    fn message(&self, lang: Lang) -> String {
        match lang {
            Lang::Ru => format!("паника: {}", self.message),
            Lang::En => format!("panic: {}", self.message),
        }
    }
}

impl fmt::Display for PanicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&LocalizedError::message(self, Lang::En))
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
/// what failed, the name of the method/property and the user's language.
///
/// `Display` gives the message of the original error in the user's language (see [`localize`]),
/// e.g. `параметр 2: ожидалось Число (целое), получено Строка`: the place of the error
/// is visible in the 1C call stack. [`AddinError::message`] gives it in any language.
/// The original error is available via [`AddinError::inner`] or [`Error::source`].
#[derive(Debug)]
pub struct AddinError {
    pub target: ErrorTarget,
    /// Name of the method or property in the user's language.
    pub name: String,
    /// The user's language.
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

    /// The message in the given language.
    pub fn message(&self, lang: Lang) -> String {
        localize(self.inner(), lang)
    }
}

impl fmt::Display for AddinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(self.lang))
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

    fn type_error() -> IncompatibleTypeError {
        IncompatibleTypeError {
            expected: ValueKind::Integer,
            actual: ValueKind::String,
            param: Some(1),
        }
    }

    #[test]
    fn library_errors() {
        let err = AddinError::new(
            ErrorTarget::Method,
            "Метод1".into(),
            Lang::Ru,
            type_error().into(),
        );
        assert_eq!(
            err.to_string(),
            "параметр 2: ожидалось Число (целое), получено Строка"
        );
        assert_eq!(
            err.message(Lang::En),
            "parameter 2: expected Number (integer), got String"
        );
        // Display of library errors is English
        assert_eq!(
            type_error().to_string(),
            "parameter 2: expected Number (integer), got String"
        );
    }

    #[test]
    fn own_errors() {
        let key = "abc";
        let err = crate::addin_error!(ru: "Не найден ключ {key}", en: "Key {key} not found");
        assert_eq!(localize(err.as_ref(), Lang::Ru), "Не найден ключ abc");
        assert_eq!(localize(err.as_ref(), Lang::En), "Key abc not found");
        assert_eq!(err.to_string(), "Key abc not found");

        let err = crate::addin_error!(ru: "Ошибка {}", en: "Error {}", 42);
        assert_eq!(localize(err.as_ref(), Lang::Ru), "Ошибка 42");
    }

    #[derive(Debug)]
    struct MyError;

    impl fmt::Display for MyError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("my error")
        }
    }

    impl Error for MyError {}

    impl LocalizedError for MyError {
        fn message(&self, lang: Lang) -> String {
            match lang {
                Lang::Ru => "моя ошибка".into(),
                Lang::En => "my error".into(),
            }
        }
    }

    #[test]
    fn custom_localized_error() {
        let err = localized(MyError);
        assert_eq!(localize(err.as_ref(), Lang::Ru), "моя ошибка");
        assert_eq!(err.to_string(), "my error");
    }

    #[test]
    fn context() {
        let res: Result<i32, _> = "x".parse::<i32>();
        let err = res
            .context("Некорректное число", "Invalid number")
            .unwrap_err();
        assert_eq!(
            localize(err.as_ref(), Lang::Ru),
            "Некорректное число: invalid digit found in string"
        );
        assert_eq!(
            err.to_string(),
            "Invalid number: invalid digit found in string"
        );

        // nested context: the inner localized error is translated too
        let res: Result<(), Box<dyn Error>> = Err(type_error().into());
        let err = res
            .context("Ошибка чтения", "Read error")
            .with_context(|| ("Не удалось загрузить", "Failed to load"))
            .unwrap_err();
        assert_eq!(
            localize(err.as_ref(), Lang::Ru),
            "Не удалось загрузить: Ошибка чтения: параметр 2: ожидалось Число (целое), получено Строка"
        );
    }
}
