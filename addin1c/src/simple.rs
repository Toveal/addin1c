use std::{
    any::Any,
    error::Error,
    panic::{catch_unwind, AssertUnwindSafe},
};

use crate::{
    error::{message_code, AddinError, ErrorTarget, Lang, PanicError, ParamCountError},
    ffi::{self},
    variant::CallContext,
    CStr1C, CString1C, Connection, Variant,
};

#[allow(dead_code)]
pub enum Methods<T> {
    Method0(fn(&mut T, &mut Variant) -> AddinResult),
    Method1(fn(&mut T, &mut Variant, &mut Variant) -> AddinResult),
    Method2(fn(&mut T, &mut Variant, &mut Variant, &mut Variant) -> AddinResult),
    Method3(fn(&mut T, &mut Variant, &mut Variant, &mut Variant, &mut Variant) -> AddinResult),
    Method4(
        fn(
            &mut T,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
        ) -> AddinResult,
    ),
    Method5(
        fn(
            &mut T,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
        ) -> AddinResult,
    ),
    Method6(
        fn(
            &mut T,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
        ) -> AddinResult,
    ),
    #[allow(clippy::type_complexity)]
    Method7(
        fn(
            &mut T,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
            &mut Variant,
        ) -> AddinResult,
    ),
}

pub type AddinResult = Result<(), Box<dyn std::error::Error>>;

impl<T> Methods<T> {
    fn params(&self) -> usize {
        match self {
            Methods::Method0(_) => 0,
            Methods::Method1(_) => 1,
            Methods::Method2(_) => 2,
            Methods::Method3(_) => 3,
            Methods::Method4(_) => 4,
            Methods::Method5(_) => 5,
            Methods::Method6(_) => 6,
            Methods::Method7(_) => 7,
        }
    }

    fn call(&self, addin: &mut T, params: &mut [Variant], val: &mut Variant) -> AddinResult {
        let actual = params.len();
        match (self, params) {
            (Methods::Method0(f), []) => f(addin, val),
            (Methods::Method1(f), [p1]) => f(addin, p1, val),
            (Methods::Method2(f), [p1, p2]) => f(addin, p1, p2, val),
            (Methods::Method3(f), [p1, p2, p3]) => f(addin, p1, p2, p3, val),
            (Methods::Method4(f), [p1, p2, p3, p4]) => f(addin, p1, p2, p3, p4, val),
            (Methods::Method5(f), [p1, p2, p3, p4, p5]) => f(addin, p1, p2, p3, p4, p5, val),
            (Methods::Method6(f), [p1, p2, p3, p4, p5, p6]) => {
                f(addin, p1, p2, p3, p4, p5, p6, val)
            }
            (Methods::Method7(f), [p1, p2, p3, p4, p5, p6, p7]) => {
                f(addin, p1, p2, p3, p4, p5, p6, p7, val)
            }
            _ => Err(ParamCountError {
                expected: self.params(),
                actual,
            }
            .into()),
        }
    }
}

pub struct MethodInfo<T> {
    /// English name (alias 0)
    pub name: &'static CStr1C,
    /// Local (Russian) name (alias 1), optional
    pub name_ru: Option<&'static CStr1C>,
    /// `true` - do not reset the last error before the call (`save_error(None)`),
    /// e.g. for a method that returns the last error.
    pub keep_error: bool,
    pub method: Methods<T>,
}

pub struct PropInfo<T> {
    /// English name (alias 0)
    pub name: &'static CStr1C,
    /// Local (Russian) name (alias 1), optional
    pub name_ru: Option<&'static CStr1C>,
    pub getter: Option<fn(&mut T, &mut Variant) -> AddinResult>,
    pub setter: Option<fn(&mut T, &Variant) -> AddinResult>,
}

/// Compares names of methods/properties.
/// With the `ignore-case` feature the comparison is case-insensitive.
#[inline]
fn names_eq(a: &CStr1C, b: &CStr1C) -> bool {
    #[cfg(feature = "ignore-case")]
    {
        a.eq_ignore_case(b)
    }
    #[cfg(not(feature = "ignore-case"))]
    {
        a == b
    }
}

/// Finds an item by English name first, then by local (Russian) name.
/// One pass: an English match wins over a local match of an earlier item.
fn find_by_name<I>(
    items: &[I],
    name: &CStr1C,
    get: impl Fn(&I) -> (&'static CStr1C, Option<&'static CStr1C>),
) -> Option<usize> {
    let mut local = None;
    for (i, x) in items.iter().enumerate() {
        let (en, ru) = get(x);
        if names_eq(en, name) {
            return Some(i);
        }
        if local.is_none() && ru.is_some_and(|n| names_eq(n, name)) {
            local = Some(i);
        }
    }
    local
}

/// alias 0 - English name, alias 1 - local name (falls back to English).
fn name_by_alias(
    name: &'static CStr1C,
    name_ru: Option<&'static CStr1C>,
    alias: usize,
) -> Option<&'static CStr1C> {
    match alias {
        0 => Some(name),
        1 => Some(name_ru.unwrap_or(name)),
        _ => None,
    }
}

/// Name of a method/property in the user's language.
fn display_name(name: &CStr1C, name_ru: Option<&CStr1C>, lang: Lang) -> String {
    let name = match lang {
        Lang::Ru => name_ru.unwrap_or(name),
        Lang::En => name,
    };
    String::from_utf16_lossy(name.as_slice_without_nul())
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<&str>() {
        Ok(s) => (*s).to_owned(),
        Err(payload) => match payload.downcast::<String>() {
            Ok(s) => *s,
            Err(_) => "Unknown error".to_owned(),
        },
    }
}

/// Runs a handler: catches panics, adds context to the error, reports it and saves it.
///
/// If `reset_error` is `true`, the saved error is reset before the call. It is not reset before
/// property getters and methods with `keep_error`: otherwise reading the last error would clear it.
fn run_handler<T: Addin>(
    addin: &mut T,
    ctx: CallContext,
    target: ErrorTarget,
    name: (&CStr1C, Option<&CStr1C>),
    reset_error: bool,
    f: impl FnOnce(&mut T) -> AddinResult,
) -> bool {
    if reset_error {
        addin.save_error(None);
    }
    let err = match catch_unwind(AssertUnwindSafe(|| f(addin))) {
        Ok(Ok(())) => return true,
        Ok(Err(err)) => err,
        Err(payload) => PanicError {
            message: panic_message(payload),
        }
        .into(),
    };
    let err = AddinError::new(
        target,
        display_name(name.0, name.1, ctx.lang),
        ctx.lang,
        err,
    );
    // the user's code may panic too: the panic must not cross the FFI boundary
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(connection) = ctx.connection {
            addin.report_error(connection, &err);
        }
        addin.save_error(Some(Box::new(err)));
    }));
    false
}

#[allow(unused_variables)]
pub trait Addin {
    fn name() -> &'static CStr1C;

    fn init(&mut self, interface: &'static Connection) -> bool {
        true
    }

    fn get_info() -> u16 {
        2000
    }

    /// Receives the last error (`None` before each call).
    ///
    /// The error is an [`AddinError`] with the method/property name; the original error
    /// is available via [`AddinError::inner`].
    fn save_error(&mut self, err: Option<Box<dyn Error>>) {}

    /// Reports an error of a method or property to the platform.
    ///
    /// By default calls [`Connection::add_error`] with [`message_code::FAIL`] and a non-zero
    /// `scode`, so 1C raises an exception with the error text.
    /// Override with an empty implementation to disable.
    fn report_error(&mut self, connection: &Connection, error: &AddinError) {
        connection.add_error(
            message_code::FAIL,
            Self::name(),
            CString1C::new(&error.to_string()),
            1,
        );
    }

    fn methods() -> &'static [MethodInfo<Self>]
    where
        Self: Sized,
    {
        &[]
    }

    fn properties() -> &'static [PropInfo<Self>]
    where
        Self: Sized,
    {
        &[]
    }
}

#[allow(unused_variables)]
impl<T: Addin + 'static> ffi::Addin for T {
    fn register_extension_as(&mut self) -> &'static CStr1C {
        T::name()
    }

    fn init(&mut self, interface: &'static Connection) -> bool {
        self.init(interface)
    }

    fn get_info(&mut self) -> u16 {
        T::get_info()
    }

    fn get_n_props(&mut self) -> usize {
        T::properties().len()
    }

    fn find_prop(&mut self, name: &CStr1C) -> Option<usize> {
        find_by_name(T::properties(), name, |x| (x.name, x.name_ru))
    }

    fn get_prop_name(&mut self, num: usize, alias: usize) -> Option<&'static CStr1C> {
        let prop = T::properties().get(num)?;
        name_by_alias(prop.name, prop.name_ru, alias)
    }

    fn get_prop_val(&mut self, num: usize, val: &mut Variant) -> bool {
        let Some(property) = T::properties().get(num) else {
            return false;
        };
        let Some(getter) = property.getter else {
            return false;
        };
        let name = (property.name, property.name_ru);
        run_handler(
            self,
            val.ctx,
            ErrorTarget::PropertyGet,
            name,
            false,
            |addin| getter(addin, val),
        )
    }

    fn set_prop_val(&mut self, num: usize, val: &Variant) -> bool {
        let Some(property) = T::properties().get(num) else {
            return false;
        };
        let Some(setter) = property.setter else {
            return false;
        };
        let name = (property.name, property.name_ru);
        run_handler(
            self,
            val.ctx,
            ErrorTarget::PropertySet,
            name,
            true,
            |addin| setter(addin, val),
        )
    }

    fn is_prop_readable(&mut self, num: usize) -> bool {
        T::properties().get(num).is_some_and(|x| x.getter.is_some())
    }

    fn is_prop_writable(&mut self, num: usize) -> bool {
        T::properties().get(num).is_some_and(|x| x.setter.is_some())
    }

    fn get_n_methods(&mut self) -> usize {
        T::methods().len()
    }

    fn find_method(&mut self, name: &CStr1C) -> Option<usize> {
        find_by_name(T::methods(), name, |x| (x.name, x.name_ru))
    }

    fn get_method_name(&mut self, num: usize, alias: usize) -> Option<&'static CStr1C> {
        let method = T::methods().get(num)?;
        name_by_alias(method.name, method.name_ru, alias)
    }

    fn get_n_params(&mut self, num: usize) -> usize {
        let Some(info) = T::methods().get(num) else {
            return 0;
        };
        info.method.params()
    }

    fn get_param_def_value(&mut self, method_num: usize, param_num: usize, value: Variant) -> bool {
        true
    }

    fn has_ret_val(&mut self, method_num: usize) -> bool {
        true
    }

    fn call_as_proc(&mut self, method_num: usize, params: &mut [Variant]) -> bool {
        false
    }

    fn call_as_func(
        &mut self,
        method_num: usize,
        params: &mut [Variant],
        val: &mut Variant,
    ) -> bool {
        let Some(info) = T::methods().get(method_num) else {
            return false;
        };
        let name = (info.name, info.name_ru);
        let reset_error = !info.keep_error;
        run_handler(
            self,
            val.ctx,
            ErrorTarget::Method,
            name,
            reset_error,
            |addin| info.method.call(addin, params, val),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CString1C;

    macro_rules! n {
        ($t:expr) => {
            const { unsafe { CStr1C::from_bytes_unchecked(&utf16_lit::utf16_null!($t)) } }
        };
    }

    struct TestAddin;

    impl TestAddin {
        fn m0(&mut self, _ret: &mut Variant) -> AddinResult {
            Ok(())
        }
        fn get(&mut self, _val: &mut Variant) -> AddinResult {
            Ok(())
        }
    }

    impl Addin for TestAddin {
        fn name() -> &'static CStr1C {
            n!("Test")
        }

        fn methods() -> &'static [MethodInfo<Self>] {
            &[
                MethodInfo {
                    name: n!("First"),
                    name_ru: None,
                    keep_error: false,
                    method: Methods::Method0(Self::m0),
                },
                MethodInfo {
                    name: n!("Second"),
                    name_ru: Some(n!("Второй")),
                    keep_error: false,
                    method: Methods::Method0(Self::m0),
                },
            ]
        }

        fn properties() -> &'static [PropInfo<Self>] {
            &[PropInfo {
                name: n!("Prop"),
                name_ru: Some(n!("Свойство")),
                getter: Some(Self::get),
                setter: None,
            }]
        }
    }

    fn find_method(name: &str) -> Option<usize> {
        ffi::Addin::find_method(&mut TestAddin, &CString1C::new(name))
    }

    fn find_prop(name: &str) -> Option<usize> {
        ffi::Addin::find_prop(&mut TestAddin, &CString1C::new(name))
    }

    #[test]
    fn find_by_english_and_russian_names() {
        assert_eq!(find_method("First"), Some(0));
        assert_eq!(find_method("Second"), Some(1));
        assert_eq!(find_method("Второй"), Some(1));
        assert_eq!(find_method("Третий"), None);
        assert_eq!(find_prop("Prop"), Some(0));
        assert_eq!(find_prop("Свойство"), Some(0));
    }

    /// An English name wins over a local name of an earlier item.
    #[test]
    fn english_name_has_priority() {
        let items = [(n!("A"), Some(n!("B"))), (n!("B"), None)];
        assert_eq!(find_by_name(&items, n!("B"), |x| *x), Some(1));
        assert_eq!(find_by_name(&items, n!("A"), |x| *x), Some(0));
    }

    #[test]
    fn names_by_alias() {
        let name = |num, alias| {
            ffi::Addin::get_method_name(&mut TestAddin, num, alias)
                .map(|s| String::from_utf16_lossy(s.as_slice_without_nul()))
        };
        assert_eq!(name(0, 0).as_deref(), Some("First"));
        assert_eq!(name(0, 1).as_deref(), Some("First"));
        assert_eq!(name(1, 0).as_deref(), Some("Second"));
        assert_eq!(name(1, 1).as_deref(), Some("Второй"));
        assert_eq!(name(1, 2), None);
        assert_eq!(name(2, 0), None);

        let prop = ffi::Addin::get_prop_name(&mut TestAddin, 0, 1)
            .map(|s| String::from_utf16_lossy(s.as_slice_without_nul()));
        assert_eq!(prop.as_deref(), Some("Свойство"));
    }

    #[test]
    fn case_sensitivity() {
        let expected = if cfg!(feature = "ignore-case") {
            Some(1)
        } else {
            None
        };
        assert_eq!(find_method("second"), expected);
        assert_eq!(find_method("ВТОРОЙ"), expected);
        assert_eq!(
            find_prop("свойство"),
            if cfg!(feature = "ignore-case") {
                Some(0)
            } else {
                None
            }
        );
    }
}
