use std::error::Error;

use addin1c_test::{name, str1c, TestAddinLib, Variant};

use colored::Colorize;

fn main() -> Result<(), Box<dyn Error>> {
    let addin_lib = TestAddinLib::new(path_addin())?;
    let object1 = addin_lib.new_addin("Class1")?;

    let value = Variant::new_i32(321);
    object1.set_property(name!("PropI32"), &value)?;

    let new_value = object1.get_property(name!("PropI32"))?;
    assert_eq!(new_value.get_i32(), Some(321));

    let str1c = "Привет из Rust!".encode_utf16().collect::<Vec<_>>();
    let value = Variant::new_str(&str1c);
    object1.set_property(name!("PropStr"), &value)?;

    let new_value = object1.get_property(name!("PropStr"))?;
    assert_eq!(Some(str1c.as_slice()), new_value.get_str());

    let mut params = [
        Variant::new_str(str1c!("11")),
        Variant::new_str(str1c!("22")),
        Variant::new_str(str1c!("33")),
    ];

    let result = object1.call_as_func(name!("Method1"), &mut params)?;
    assert_eq!(result.get_str(), Some(str1c!("112233").as_slice()));

    // Class2 (SimpleAddin): русские имена и поиск без учёта регистра (фича ignore-case)
    let object2 = addin_lib.new_addin("Class2")?;

    let value = Variant::new_i32(5);
    object2.set_property(name!("Свойство1"), &value)?;
    let new_value = object2.get_property(name!("prop1"))?;
    assert_eq!(new_value.get_i32(), Some(5));

    let mut params = [Variant::new_i32(21)];
    let result = object2.call_as_func(name!("Метод1"), &mut params)?;
    assert_eq!(result.get_i32(), Some(42));

    let mut params = [Variant::new_i32(10)];
    let result = object2.call_as_func(name!("мЕТОД1"), &mut params)?;
    assert_eq!(result.get_i32(), Some(20));

    let mut params = [Variant::new_i32(1), Variant::new_i32(2)];
    let result = object2.call_as_func(name!("METHOD2"), &mut params)?;
    assert_eq!(result.get_i32(), Some(3));

    // Ошибки: язык по умолчанию (английский, SetUserInterfaceLanguageCode не вызывался)
    let mut params = [Variant::new_str(str1c!("abc"))];
    let err = object2
        .call_as_func(name!("Method1"), &mut params)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "parameter 1: expected Number (integer), got String"
    );
    let messages = addin_lib.messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].wcode, 1006); // ADDIN_E_FAIL
    assert_eq!(messages[0].source, "Class2");
    assert_ne!(messages[0].scode, 0);

    let last_error = object2.get_property(name!("LastError"))?;
    assert_eq!(
        last_error.get_str(),
        Some(str1c!("parameter 1: expected Number (integer), got String").as_slice())
    );

    // метод, возвращающий последнюю ошибку (keep_error: true), её не сбрасывает
    for _ in 0..2 {
        let last_error = object2.call_as_func(name!("GetLastError"), &mut [])?;
        assert_eq!(
            last_error.get_str(),
            Some(str1c!("parameter 1: expected Number (integer), got String").as_slice())
        );
    }
    // обычный метод сбрасывает ошибку
    object2.call_as_func(name!("MethodNoParams"), &mut [])?;
    let last_error = object2.call_as_func(name!("ПолучитьПоследнююОшибку"), &mut [])?;
    assert_eq!(last_error.get_str(), Some(str1c!("").as_slice()));

    // Ошибки на русском: платформа передала код языка интерфейса "ru"
    let mut addin_lib_ru = TestAddinLib::new(path_addin())?;
    addin_lib_ru.set_language("ru");
    let object_ru = addin_lib_ru.new_addin("Class2")?;

    let mut params = [Variant::new_i32(1), Variant::new_str(str1c!("abc"))];
    let err = object_ru
        .call_as_func(name!("Метод2"), &mut params)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "параметр 2: ожидалось Число (целое), получено Строка"
    );

    let err = object_ru
        .set_property(name!("Свойство1"), &Variant::new_str(str1c!("x")))
        .unwrap_err();
    assert_eq!(err.to_string(), "ожидалось Число (целое), получено Строка");

    let err = object_ru
        .call_as_func(name!("Panic1"), &mut [])
        .unwrap_err();
    assert_eq!(err.to_string(), "паника: Panic1");

    // Свои ошибки на двух языках и переведённый контекст чужой ошибки
    let mut params = [Variant::new_str(str1c!(""))];
    let err = object2
        .call_as_func(name!("CheckKey"), &mut params)
        .unwrap_err();
    assert_eq!(err.to_string(), "Key is not specified");
    let err = object_ru
        .call_as_func(name!("ПроверитьКлюч"), &mut params)
        .unwrap_err();
    assert_eq!(err.to_string(), "Не указан ключ");

    let mut params = [Variant::new_str(str1c!("abc"))];
    let err = object_ru
        .call_as_func(name!("CheckKey"), &mut params)
        .unwrap_err();
    assert_eq!(err.to_string(), "Неверный формат ключа abc");

    let mut params = [Variant::new_str(str1c!("KEY-1"))];
    let result = object_ru.call_as_func(name!("CheckKey"), &mut params)?;
    assert_eq!(result.get_bool(), Some(true));

    let mut params = [Variant::new_str(str1c!("x"))];
    let err = object2
        .call_as_func(name!("ParseNumber"), &mut params)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "Invalid number: invalid digit found in string"
    );
    let err = object_ru
        .call_as_func(name!("РазобратьЧисло"), &mut params)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "Некорректное число: invalid digit found in string"
    );

    println!("{}", "Test result: Ok".green());
    Ok(())
}

fn path_addin() -> &'static str {
    match (cfg!(windows), cfg!(debug_assertions)) {
        (true, true) => "../addin1c/target/debug/addin.dll",
        (true, false) => "../addin1c/target/release/addin.dll",
        (false, true) => "../addin1c/target/debug/libaddin.so",
        (false, false) => "../addin1c/target/release/libaddin.so",
    }
}
