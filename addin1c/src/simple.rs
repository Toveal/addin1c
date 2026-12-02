use core::fmt;
use std::{error::Error, panic::AssertUnwindSafe};

use crate::{
    ffi::{self},
    CStr1C, Connection, Variant,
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

#[derive(Debug)]
struct ParamError {}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ParamError")
    }
}

impl std::error::Error for ParamError {}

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

    #[allow(unused_variables)]
    fn call(&self, addin: &mut T, params: &mut [Variant], val: &mut Variant) -> AddinResult {
        match self {
            Methods::Method0(f) => f(addin, val),
            Methods::Method1(f) => {
                let Some((p1, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                f(addin, p1, val)
            }
            Methods::Method2(f) => {
                let Some((p1, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p2, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                f(addin, p1, p2, val)
            }
            Methods::Method3(f) => {
                let Some((p1, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p2, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p3, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                f(addin, p1, p2, p3, val)
            }
            Methods::Method4(f) => {
                let Some((p1, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p2, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p3, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p4, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                f(addin, p1, p2, p3, p4, val)
            }

            Methods::Method5(f) => {
                let Some((p1, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p2, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p3, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p4, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p5, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                f(addin, p1, p2, p3, p4, p5, val)
            }

            Methods::Method6(f) => {
                let Some((p1, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p2, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p3, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p4, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p5, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p6, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                f(addin, p1, p2, p3, p4, p5, p6, val)
            }

            Methods::Method7(f) => {
                let Some((p1, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p2, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p3, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p4, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p5, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p6, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                let Some((p7, params)) = params.split_first_mut() else {
                    return Err(ParamError {}.into());
                };
                f(addin, p1, p2, p3, p4, p5, p6, p7, val)
            }
        }
    }
}

pub struct MethodInfo<T> {
    /// English name (alias 0)
    pub name: &'static CStr1C,
    /// Local (Russian) name (alias 1), optional
    pub name_ru: Option<&'static CStr1C>,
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
fn find_by_name<I>(
    items: &[I],
    name: &CStr1C,
    get: impl Fn(&I) -> (&'static CStr1C, Option<&'static CStr1C>),
) -> Option<usize> {
    items
        .iter()
        .position(|x| names_eq(get(x).0, name))
        .or_else(|| {
            items
                .iter()
                .position(|x| get(x).1.is_some_and(|n| names_eq(n, name)))
        })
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

#[allow(unused_variables)]
pub trait Addin {
    fn name() -> &'static CStr1C;

    fn init(&mut self, interface: &'static Connection) -> bool {
        true
    }

    fn get_info() -> u16 {
        2000
    }

    fn save_error(&mut self, err: Option<Box<dyn Error>>) {}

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
        match getter(self, val) {
            Ok(_) => true,
            Err(err) => {
                self.save_error(Some(err));
                false
            }
        }
    }

    fn set_prop_val(&mut self, num: usize, val: &Variant) -> bool {
        self.save_error(None);
        let Some(property) = T::properties().get(num) else {
            return false;
        };
        let Some(setter) = property.setter else {
            return false;
        };
        match setter(self, val) {
            Ok(_) => true,
            Err(err) => {
                self.save_error(Some(err));
                false
            }
        }
    }

    fn is_prop_readable(&mut self, num: usize) -> bool {
        T::properties()[num].getter.is_some()
    }

    fn is_prop_writable(&mut self, num: usize) -> bool {
        T::properties()[num].setter.is_some()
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
        self.save_error(None);
        let Some(info) = T::methods().get(method_num) else {
            return false;
        };

        let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
            match info.method.call(self, params, val) {
                Ok(_) => true,
                Err(err) => {
                    self.save_error(Some(err));
                    false
                }
            }
        }));

        match result {
            Ok(r) => r,
            Err(err) => {
                match err.downcast::<&str>() {
                    Ok(s) => {
                        self.save_error(Some((*s).into()));
                    }
                    Err(e) => match e.downcast::<String>() {
                        Ok(s) => {
                            self.save_error(Some((*s).into()));
                        }
                        Err(_) => self.save_error(Some("Unknown error".into())),
                    },
                };
                false
            }
        }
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
                    method: Methods::Method0(Self::m0),
                },
                MethodInfo {
                    name: n!("Second"),
                    name_ru: Some(n!("Второй")),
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
