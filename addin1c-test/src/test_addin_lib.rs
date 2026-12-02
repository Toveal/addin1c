use std::{
    collections::HashMap,
    error::Error,
    ffi::{c_long, c_void, OsStr},
    ptr::{self},
    slice,
};

use libloading::Library;

use crate::{
    ffi::{
        ConnectionClearMessages, ConnectionGetMessage, ConnectionMessageCount, CreateConnection,
        DeleteConnection,
    },
    memory_manager::MemoryManager,
    test_addin_object::TestAddinObject,
};

/// Message passed by the add-in to the platform via `AddError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddinMessage {
    pub wcode: u16,
    pub source: String,
    pub descr: String,
    pub scode: c_long,
}

/// Fake platform connection (`IAddInDefBaseEx`), records `AddError` messages.
pub(crate) struct TestConnection(*mut c_void);

impl TestConnection {
    fn new() -> Self {
        Self(unsafe { CreateConnection() })
    }

    pub(crate) fn as_ptr(&self) -> *const c_void {
        self.0
    }

    pub(crate) fn clear_messages(&self) {
        unsafe { ConnectionClearMessages(self.0) }
    }

    pub(crate) fn messages(&self) -> Vec<AddinMessage> {
        let count = unsafe { ConnectionMessageCount(self.0) };
        (0..count)
            .filter_map(|i| {
                let mut wcode = 0;
                let mut source = ptr::null();
                let mut descr = ptr::null();
                let mut scode = 0;
                let ok = unsafe {
                    ConnectionGetMessage(self.0, i, &mut wcode, &mut source, &mut descr, &mut scode)
                };
                ok.then(|| AddinMessage {
                    wcode,
                    source: str1c_to_string(source),
                    descr: str1c_to_string(descr),
                    scode,
                })
            })
            .collect()
    }
}

impl Drop for TestConnection {
    fn drop(&mut self) {
        unsafe { DeleteConnection(self.0) }
    }
}

pub struct TestAddinLib {
    lib: Library,
    classes: HashMap<String, Vec<u16>>,
    pub(crate) mem: MemoryManager,
    pub(crate) connection: TestConnection,
    language: Option<Vec<u16>>,
}

pub(crate) fn str1c_to_string(classes: *const u16) -> String {
    let mut ptr = classes;
    unsafe {
        let len = loop {
            if *ptr == 0 {
                break ptr.offset_from(classes);
            }
            ptr = ptr.add(1);
        };

        let slice = slice::from_raw_parts(classes, len as _);
        String::from_utf16_lossy(slice)
    }
}

impl TestAddinLib {
    pub fn new<P>(file_name: P) -> Result<Self, Box<dyn Error>>
    where
        P: AsRef<OsStr>,
    {
        unsafe {
            let lib = { Library::new(file_name)? };
            let mem = MemoryManager::new();

            let get_class_names: libloading::Symbol<unsafe extern "C" fn() -> *const u16> =
                { lib.get(b"GetClassNames")? };

            let class_names = { get_class_names() };

            let class_names = str1c_to_string(class_names);

            let this = Self {
                lib,
                classes: HashMap::<String, Vec<u16>>::new(),
                mem,
                connection: TestConnection::new(),
                language: None,
            };
            let mut classes = HashMap::<String, Vec<u16>>::new();

            for name in class_names.split('|') {
                let mut class = name.encode_utf16().collect::<Vec<_>>();
                class.push(0);

                let component = this.get_class_object(&class)?;
                let object = TestAddinObject::new(&this, component);

                if !object.set_mem_manager(*this.mem) {
                    return Err(format!("Не удалось установить MemManager: {name}").into());
                }

                let extension_name = object.register_extension_as()?;

                classes.insert(extension_name, class);
            }

            Ok(TestAddinLib {
                lib: this.lib,
                classes,
                mem: this.mem,
                connection: this.connection,
                language: None,
            })
        }
    }

    fn get_class_object(&self, name: &[u16]) -> Result<*mut c_void, Box<dyn Error>> {
        let mut component = ptr::null_mut::<c_void>();
        let get_class_object: libloading::Symbol<
            unsafe extern "C" fn(name: *const u16, component: *mut *mut c_void) -> c_long,
        > = unsafe { self.lib.get(b"GetClassObject")? };
        if unsafe { get_class_object(name.as_ptr(), &mut component) } == 0 {
            return Err("Не удалось создать объект".into());
        };
        Ok(component)
    }

    pub(crate) fn destroy_object(&self, ptr: *mut *mut c_void) -> Result<(), Box<dyn Error>> {
        unsafe {
            let destroy_object: libloading::Symbol<
                unsafe extern "C" fn(component: *mut *mut c_void) -> c_long,
            > = { self.lib.get(b"DestroyObject")? };

            destroy_object(ptr);
            Ok(())
        }
    }

    /// Sets the interface language code ("ru", "en") passed to new objects
    /// via `SetUserInterfaceLanguageCode`, as the platform does.
    pub fn set_language(&mut self, code: &str) {
        let mut buf = code.encode_utf16().collect::<Vec<_>>();
        buf.push(0);
        self.language = Some(buf);
    }

    /// Creates an object as the platform does: `Init`, `setMemManager`, `SetUserInterfaceLanguageCode`.
    pub fn new_addin(&self, name: &str) -> Result<TestAddinObject<'_>, Box<dyn Error>> {
        let class = self.classes.get(name).ok_or("Class not found")?;
        let component = self.get_class_object(class)?;
        let object = TestAddinObject::new(self, component);
        if !object.init(self.connection.as_ptr()) {
            return Err(format!("Компонента не инициализирована: {name}").into());
        }
        if !object.set_mem_manager(*self.mem) {
            return Err(format!("Не удалось установить MemManager: {name}").into());
        }
        if let Some(language) = &self.language {
            object.set_user_interface_language_code(language);
        }
        Ok(object)
    }

    /// Messages passed by the add-in via `AddError` during the last call.
    pub fn messages(&self) -> Vec<AddinMessage> {
        self.connection.messages()
    }
}
