use std::{error::Error, thread, time::Duration};

use addin1c::{
    addin_error, cstr1c, message_code, name, AddinError, AddinResult, CStr1C, CString1C,
    Connection, MethodInfo, Methods, PropInfo, ResultExt, SimpleAddin, Variant,
};
use chrono::Utc;

pub struct Addin2 {
    prop1: i32,
    last_error: Option<Box<dyn Error>>,
    interface: Option<&'static Connection>,
    /// Skip `report_error` once (for `AddErrorTest` with `result = false`)
    skip_report: bool,
}

impl Addin2 {
    pub fn new() -> Addin2 {
        Addin2 {
            prop1: 0,
            last_error: None,
            interface: None,
            skip_report: false,
        }
    }

    fn last_error(&mut self, value: &mut Variant) -> AddinResult {
        match &self.last_error {
            Some(err) => value
                .set_str1c(err.to_string().as_str())
                .map_err(|e| e.into()),
            None => value.set_str1c("").map_err(|e| e.into()),
        }
    }

    fn method1(&mut self, param: &mut Variant, ret_value: &mut Variant) -> AddinResult {
        let value = param.get_i32()?;
        self.prop1 = value;
        ret_value.set_i32(value * 2);
        Ok(())
    }

    fn method2(
        &mut self,
        param1: &mut Variant,
        param2: &mut Variant,
        ret_value: &mut Variant,
    ) -> AddinResult {
        let value1 = param1.get_i32()?;
        let value2 = param2.get_i32()?;
        self.prop1 = value1 + value2;
        ret_value.set_i32(self.prop1);
        Ok(())
    }

    fn set_prop1(&mut self, value: &Variant) -> AddinResult {
        let value = value.get_i32()?;
        self.prop1 = value;
        Ok(())
    }

    fn get_prop1(&mut self, value: &mut Variant) -> AddinResult {
        value.set_i32(self.prop1);
        Ok(())
    }

    fn panic1(&mut self, _ret_value: &mut Variant) -> AddinResult {
        panic!("Panic1")
    }

    fn panic2(&mut self, _ret_value: &mut Variant) -> AddinResult {
        panic!("Panic{}", self.prop1)
    }

    fn method_no_params(&mut self, _ret_value: &mut Variant) -> AddinResult {
        Ok(())
    }

    /// Own error in Russian and English
    fn check_key(&mut self, key: &mut Variant, ret_value: &mut Variant) -> AddinResult {
        let key = key.get_string()?;
        if key.is_empty() {
            return Err(addin_error!(ru: "Не указан ключ", en: "Key is not specified"));
        }
        if !key.starts_with("KEY-") {
            return Err(addin_error!(
                ru: "Неверный формат ключа {key}",
                en: "Invalid key format {key}"
            ));
        }
        ret_value.set_bool(true);
        Ok(())
    }

    /// A third-party error with a translated context
    fn parse_number(&mut self, text: &mut Variant, ret_value: &mut Variant) -> AddinResult {
        let text = text.get_string()?;
        let number: i32 = text
            .trim()
            .parse()
            .context("Некорректное число", "Invalid number")?;
        ret_value.set_i32(number);
        Ok(())
    }

    fn utc(&mut self, ret_value: &mut Variant) -> AddinResult {
        ret_value.set_date(Utc::now().into());
        Ok(())
    }

    /// Diagnostics of `AddError` behavior in the platform:
    /// calls `AddError(wcode, "Class2", "Тестовое сообщение AddError", scode)` and returns `result`.
    #[allow(clippy::useless_conversion)] // c_long is i64 on Linux
    fn add_error_test(
        &mut self,
        wcode: &mut Variant,
        scode: &mut Variant,
        result: &mut Variant,
        ret_value: &mut Variant,
    ) -> AddinResult {
        let wcode = u16::try_from(wcode.get_i32()?)?;
        let scode = scode.get_i32()?;
        let result = result.get_bool()?;
        let interface = self.interface.ok_or("нет интерфейса")?;
        interface.add_error(
            wcode,
            cstr1c!("Class2"),
            cstr1c!("Тестовое сообщение AddError"),
            scode.into(),
        );
        if !result {
            // return `false` to the platform without our own AddError
            self.skip_report = true;
            return Err("AddErrorTest: result = false".into());
        }
        ret_value.set_bool(result);
        Ok(())
    }

    fn call_external_event(&mut self, ret_value: &mut Variant) -> AddinResult {
        if let Some(interface) = self.interface {
            let buffer_depth1 = interface.get_event_buffer_depth();
            interface.set_event_buffer_depth(100);
            let buffer_depth2 = interface.get_event_buffer_depth();
            let result =
                interface.external_event(cstr1c!("Addin2"), cstr1c!("Message1"), cstr1c!("Test1"));
            ret_value.set_str1c(format!(
                "result: {result}, buffer_depth1: {buffer_depth1}, buffer_depth2: {buffer_depth2}"
            ))?;

            thread::spawn(move || {
                let interface = interface;
                for i in 2..6 {
                    thread::sleep(Duration::from_millis(500));
                    interface.external_event(
                        cstr1c!("Addin2"),
                        CString1C::new(&format!("Message{i}")),
                        CString1C::new(&format!("Test{i}")),
                    );
                }
                interface.external_event(
                    cstr1c!("Addin2"),
                    cstr1c!("Shutdown"),
                    cstr1c!("Shutdown"),
                );
            });
        } else {
            ret_value.set_str1c("нет интерфейса")?;
        }
        Ok(())
    }
}

impl SimpleAddin for Addin2 {
    fn name() -> &'static CStr1C {
        name!("Class2")
    }

    fn init(&mut self, interface: &'static Connection) -> bool {
        self.interface = Some(interface);
        true
    }

    fn save_error(&mut self, err: Option<Box<dyn Error>>) {
        self.last_error = err;
    }

    fn report_error(&mut self, connection: &Connection, error: &AddinError) {
        if std::mem::take(&mut self.skip_report) {
            return;
        }
        connection.add_error(
            message_code::FAIL,
            Self::name(),
            CString1C::new(&error.to_string()),
            1,
        );
    }

    fn methods() -> &'static [MethodInfo<Self>] {
        &[
            MethodInfo {
                name: name!("Method1"),
                name_ru: Some(name!("Метод1")),
                keep_error: false,
                method: Methods::Method1(Self::method1),
            },
            MethodInfo {
                name: name!("Method2"),
                name_ru: Some(name!("Метод2")),
                keep_error: false,
                method: Methods::Method2(Self::method2),
            },
            MethodInfo {
                name: name!("GetLastError"),
                name_ru: Some(name!("ПолучитьПоследнююОшибку")),
                // the method returns the last error: it must not reset it
                keep_error: true,
                method: Methods::Method0(Self::last_error),
            },
            MethodInfo {
                name: name!("Panic1"),
                name_ru: Some(name!("Паника1")),
                keep_error: false,
                method: Methods::Method0(Self::panic1),
            },
            MethodInfo {
                name: name!("Panic2"),
                name_ru: Some(name!("Паника2")),
                keep_error: false,
                method: Methods::Method0(Self::panic2),
            },
            MethodInfo {
                name: name!("MethodNoParams"),
                name_ru: Some(name!("МетодБезПараметров")),
                keep_error: false,
                method: Methods::Method0(Self::method_no_params),
            },
            MethodInfo {
                name: name!("CheckKey"),
                name_ru: Some(name!("ПроверитьКлюч")),
                keep_error: false,
                method: Methods::Method1(Self::check_key),
            },
            MethodInfo {
                name: name!("ParseNumber"),
                name_ru: Some(name!("РазобратьЧисло")),
                keep_error: false,
                method: Methods::Method1(Self::parse_number),
            },
            MethodInfo {
                name: name!("Utc"),
                name_ru: Some(name!("ВремяUTC")),
                keep_error: false,
                method: Methods::Method0(Self::utc),
            },
            MethodInfo {
                name: name!("AddErrorTest"),
                name_ru: Some(name!("ТестAddError")),
                keep_error: false,
                method: Methods::Method3(Self::add_error_test),
            },
            MethodInfo {
                name: name!("CallExternalEvent"),
                name_ru: Some(name!("ВызватьВнешнееСобытие")),
                keep_error: false,
                method: Methods::Method0(Self::call_external_event),
            },
        ]
    }

    fn properties() -> &'static [PropInfo<Self>] {
        &[
            PropInfo {
                name: name!("Prop1"),
                name_ru: Some(name!("Свойство1")),
                getter: Some(Self::get_prop1),
                setter: Some(Self::set_prop1),
            },
            PropInfo {
                name: name!("LastError"),
                name_ru: Some(name!("ПоследняяОшибка")),
                getter: Some(Self::last_error),
                setter: None,
            },
        ]
    }
}
