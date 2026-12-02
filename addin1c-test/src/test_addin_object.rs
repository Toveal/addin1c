use std::{
    error::Error,
    ffi::c_void,
    ptr::{null, null_mut},
};

use crate::{
    ffi::{
        CallAsFunc, FindMethod, FindProp, GetNParams, GetPropVal, Init, RegisterExtensionAs,
        SetMemManager, SetPropVal, SetUserInterfaceLanguageCode,
    },
    test_addin_lib::{str1c_to_string, TestAddinLib},
    Variant,
};

pub struct TestAddinObject<'a> {
    ptr: *mut c_void,
    lib: &'a TestAddinLib,
}

impl<'a> TestAddinObject<'a> {
    pub(crate) fn new(lib: &'a TestAddinLib, ptr: *mut c_void) -> Self {
        Self { lib, ptr }
    }

    pub(crate) fn init(&self, connection: *const c_void) -> bool {
        unsafe { Init(self.ptr, connection) }
    }

    pub(crate) fn set_user_interface_language_code(&self, lang: &[u16]) {
        unsafe { SetUserInterfaceLanguageCode(self.ptr, lang.as_ptr()) }
    }

    /// Emulates the platform after a call: an `AddError` with a non-zero `scode`
    /// raises an exception regardless of the result; `false` raises `default_error`.
    fn check_call(&self, ok: bool, default_error: &str) -> Result<(), Box<dyn Error>> {
        let messages = self.lib.connection.messages();
        if let Some(m) = messages.iter().find(|m| m.scode != 0) {
            return Err(m.descr.clone().into());
        }
        if ok {
            Ok(())
        } else {
            Err(default_error.into())
        }
    }

    pub(crate) fn set_mem_manager(&self, mem: *const c_void) -> bool {
        unsafe { SetMemManager(self.ptr, mem) }
    }

    pub(crate) fn register_extension_as(&self) -> Result<String, Box<dyn Error>> {
        let mut class_name = null_mut::<u16>();
        if !unsafe { RegisterExtensionAs(self.ptr, &mut class_name) } {
            return Err("Не удалось получить имя класса:".into());
        }

        let extenion_name = str1c_to_string(class_name);
        self.lib.mem.free_str(&mut class_name);
        Ok(extenion_name)
    }

    pub fn set_property(&self, name: &[u16], val: &Variant) -> Result<(), Box<dyn Error>> {
        let num = unsafe { FindProp(self.ptr, name.as_ptr()) };
        if num < 0 {
            return Err("Property not found".into());
        }
        self.lib.connection.clear_messages();
        let ok = unsafe { SetPropVal(self.ptr, num, val.as_ptr()) };
        self.check_call(ok, "Failed to set property")
    }

    pub fn get_property(&self, name: &[u16]) -> Result<Variant, Box<dyn Error>> {
        let num = unsafe { FindProp(self.ptr, name.as_ptr()) };
        if num < 0 {
            return Err("Property not found".into());
        }
        let val = Variant::new();
        self.lib.connection.clear_messages();
        let ok = unsafe { GetPropVal(self.ptr, num, val.as_ptr()) };
        self.check_call(ok, "Failed to get property")?;
        Ok(val)
    }

    pub fn call_as_func<const PARAMS: usize>(
        &self,
        name: &[u16],
        params: &mut [Variant; PARAMS],
    ) -> Result<Variant, Box<dyn Error>> {
        let num = unsafe { FindMethod(self.ptr, name.as_ptr()) };
        if num < 0 {
            return Err("Method not found".into());
        }

        let nparams = unsafe { GetNParams(self.ptr, num) } as usize;
        #[allow(clippy::comparison_chain)]
        if nparams > PARAMS {
            return Err("Too many parameters".into());
        } else if nparams < PARAMS {
            return Err("Not enough parameters".into());
        }

        let result = Variant::new();

        self.lib.connection.clear_messages();
        let ok = unsafe {
            CallAsFunc(
                self.ptr,
                num,
                result.as_ptr(),
                if PARAMS > 0 {
                    params[0].as_ptr()
                } else {
                    null()
                },
                PARAMS as _,
            )
        };
        self.check_call(ok, "Failed to call function")?;

        Ok(result)
    }
}

impl Drop for TestAddinObject<'_> {
    fn drop(&mut self) {
        let _ = self.lib.destroy_object(&mut self.ptr);
    }
}
