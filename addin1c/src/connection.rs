use std::ffi::{c_long, c_ushort};

use crate::{tvariant::TVariant, CStr1C};

#[repr(C)]
struct ConnectionVTable {
    dtor: usize,
    #[cfg(target_family = "unix")]
    dtor2: usize,
    add_error:
        unsafe extern "system" fn(&Connection, c_ushort, *const u16, *const u16, c_long) -> bool,
    read: unsafe extern "system" fn(
        &Connection,
        *mut u16,
        &mut TVariant,
        c_long,
        *mut *mut u16,
    ) -> bool,
    write: unsafe extern "system" fn(&Connection, *mut u16, &mut TVariant) -> bool,
    register_profile_as: unsafe extern "system" fn(&Connection, *mut u16) -> bool,
    set_event_buffer_depth: unsafe extern "system" fn(&Connection, c_long) -> bool,
    get_event_buffer_depth: unsafe extern "system" fn(&Connection) -> c_long,
    external_event:
        unsafe extern "system" fn(&Connection, *const u16, *const u16, *const u16) -> bool,
    clean_event_buffer: unsafe extern "system" fn(&Connection),
    set_status_line: unsafe extern "system" fn(&Connection, *mut u16) -> bool,
    reset_status_line: unsafe extern "system" fn(&Connection),
}

#[repr(C)]
pub struct Connection {
    vptr1: &'static ConnectionVTable,
}

impl Connection {
    /// Adds a message about the add-in's work (`IAddInDefBase::AddError`).
    ///
    /// `code` - message code, see [`message_code`](crate::message_code).
    /// If `scode` is non-zero, the platform raises an exception after the current call returns,
    /// regardless of the value returned by the method.
    ///
    /// Call only synchronously from a method called by the platform.
    pub fn add_error(
        &self,
        code: u16,
        source: impl AsRef<CStr1C>,
        description: impl AsRef<CStr1C>,
        scode: c_long,
    ) -> bool {
        unsafe {
            (self.vptr1.add_error)(
                self,
                code,
                source.as_ref().as_ptr(),
                description.as_ref().as_ptr(),
                scode,
            )
        }
    }

    pub fn external_event(
        &self,
        source: impl AsRef<CStr1C>,
        message: impl AsRef<CStr1C>,
        data: impl AsRef<CStr1C>,
    ) -> bool {
        unsafe {
            (self.vptr1.external_event)(
                self,
                source.as_ref().as_ptr(),
                message.as_ref().as_ptr(),
                data.as_ref().as_ptr(),
            )
        }
    }

    pub fn set_event_buffer_depth(&self, depth: c_long) -> bool {
        unsafe { (self.vptr1.set_event_buffer_depth)(self, depth) }
    }

    pub fn get_event_buffer_depth(&self) -> c_long {
        unsafe { (self.vptr1.get_event_buffer_depth)(self) }
    }

    pub fn clean_event_buffer(&self) {
        unsafe { (self.vptr1.clean_event_buffer)(self) }
    }
}
