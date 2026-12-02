# addin1c
Helper for creating 1C:Enterprise 8 add-ins with Native API technology

References:
* [1C:Enterprise Guide (ru)](https://its.1c.ru/db/metod8dev#content:3221:hdoc)
* [1C:Enterprise Guide (en)](https://kb.1ci.com/1C_Enterprise_Platform/Guides/Developer_Guides/Extra/Add-in_Development_Technology/Creating_add-ins_with_Native_API_technology/)

See [example](example):
* [addin1.rs](example/src/addin1.rs) - raw interface
* [addin2.rs](example/src/addin2.rs) - simple interface

## Local (Russian) names
In the simple interface every method and property can have a second, local name (`alias = 1`):
```rust
MethodInfo {
    name: name!("Method1"),
    name_ru: Some(name!("Метод1")),
    method: Methods::Method1(Self::method1),
}
```
`FindMethod`/`FindProp` look up the English name first, then the local one.
`GetMethodName`/`GetPropName` return the English name for `alias = 0` and the local name
(or the English one if `name_ru` is `None`) for `alias = 1`.

Note: the platform itself parses asynchronous call names (`BeginCalling…`/`НачатьВызов…`,
`…Async`/`…Асинх`, `Get…Async`/`Получить…Асинх`, etc.) and strips the prefix/suffix
before calling `FindMethod`/`FindProp`, so avoid method names matching these patterns.

## Errors
In the simple interface errors carry context and are reported to 1C:
* `Variant::get_*` returns `IncompatibleTypeError` with the expected and actual types and the parameter index.
* Message example: `параметр 2: ожидалось Число (целое), получено Строка`. The method/property name
  is not included in the text (it is visible in the 1C call stack), but is available in `AddinError::name`.
* Panics in methods and property handlers are caught (`PanicError`).
* The language of messages follows the language passed by the platform
  (`SetUserInterfaceLanguageCode`, or `SetLocale` as a fallback); return 3 or more from
  `SetPlatformCapabilities` to receive the interface language code.
* `SimpleAddin::report_error` (by default) calls `Connection::add_error` with `message_code::FAIL`
  and a non-zero `scode`, so 1C raises an exception. Override it to change or disable this.
* `SimpleAddin::save_error` receives the `AddinError` (use `AddinError::inner` for the original error).
* The last error is reset (`save_error(None)`) before each method call and property assignment,
  but not before reading a property. For a method that returns the last error set
  `keep_error: true` in its `MethodInfo`, otherwise the call would clear the error.

## Errors in the user's language
The message passed to 1C is in the user's language (`Lang`). Errors of the library are translated;
for your own and third-party errors:
```rust
// your own error: in Russian and English
return Err(addin_error!(ru: "Не найден ключ {key}", en: "Key {key} not found"));

// a third-party error: a translated context, the original text remains as a detail
// ru: "Некорректное число: invalid digit found in string"
let number: i32 = text.parse().context("Некорректное число", "Invalid number")?;
let config = load(&path).with_context(|| (format!("Не удалось загрузить {path}"), format!("Failed to load {path}")))?;

// your own error type: implement `LocalizedError` and box it with `localized(err)`
```
* `Display` of the library's errors is English (as usual in Rust); `localize(err, lang)` and
  `AddinError::message(lang)` give the message in the given language.
* Errors that cannot be translated (third-party, `std`) give their `Display` text.

## Features
* `chrono` - conversions between `Tm` and `chrono` types.
* `ignore-case` - case-insensitive (Unicode-aware, including Cyrillic) lookup of method
  and property names in the simple interface. For the raw interface use `CStr1C::eq_ignore_case`.

## Debugging in Visual Studio Code
Create a `.vscode/launch.json` file:
```json
{
    "version": "0.2.0",
    "configurations": [
        {
            "type": "lldb",
            "request": "launch",
            "name": "Debug 1С",
            "program": "path/to/1cv8c",
            "args": [
                "/IBName",
                "Test1"
            ],
            "cwd": "${workspaceFolder}",
            "preLaunchTask": "rust: cargo build",
            "env": {"DISPLAY": ":1"}, // only for Linux
        }
    ]
}
```
