use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+StringUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "StringUtils", feature = "Newtonsoft+Json+Utilities+StringUtils")]
    class StringUtils: __il::Il2CppObject {
        consts {
            CarriageReturn: __il::Il2CppChar = __il::Il2CppChar('\r' as u16);
            CarriageReturnLineFeed: &'static str = "\\r\\n";
            Empty: &'static str = "";
            LineFeed: __il::Il2CppChar = __il::Il2CppChar('\n' as u16);
            Tab: __il::Il2CppChar = __il::Il2CppChar('\t' as u16);
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Utilities+StringUtils+SeparatedCaseState")]
            pub SeparatedCaseState = crate::Newtonsoft::Json::Utilities::StringUtils_SeparatedCaseState;
        }
        methods {
            static fn CreateStringWriter(capacity: i32) -> __il::Gc<crate::System::IO::StringWriter>;
            static fn EndsWith(source: __il::Gc<__il::Il2CppString>, value: __il::Il2CppChar) -> bool;
            static fn ForgivingCaseSensitiveFind<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, valueSelector: __il::Gc<crate::System::Func_2<TSource, __il::Gc<__il::Il2CppString>>>, testValue: __il::Gc<__il::Il2CppString>) -> TSource;
            static fn FormatWith_Il2CppArray4(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "FormatWith";
            static fn FormatWith_Il2CppObject0(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, arg0: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "FormatWith";
            static fn FormatWith_Il2CppObject_Il2CppObject1(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "FormatWith";
            static fn FormatWith_Il2CppObject_Il2CppObject_Il2CppObject2(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "FormatWith";
            static fn FormatWith_Il2CppObject_Il2CppObject_Il2CppObject_Il2CppObject3(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>, arg3: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "FormatWith";
            static fn IndexOf(s: __il::Gc<__il::Il2CppString>, c: __il::Il2CppChar) -> i32;
            static fn IsHighSurrogate(c: __il::Il2CppChar) -> bool;
            static fn IsLowSurrogate(c: __il::Il2CppChar) -> bool;
            static fn IsNullOrEmpty(value: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsWhiteSpace(s: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Replace(s: __il::Gc<__il::Il2CppString>, oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn StartsWith(source: __il::Gc<__il::Il2CppString>, value: __il::Il2CppChar) -> bool;
            static fn ToCamelCase(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ToCharAsUnicode(c: __il::Il2CppChar, buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            static fn ToKebabCase(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ToLower(c: __il::Il2CppChar) -> __il::Il2CppChar;
            static fn ToSeparatedCase(s: __il::Gc<__il::Il2CppString>, separator: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString>;
            static fn ToSnakeCase(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Trim(s: __il::Gc<__il::Il2CppString>, start: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+StringUtils+SeparatedCaseState")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "StringUtils/SeparatedCaseState")]
    enum StringUtils_SeparatedCaseState: i32 {
        Lower = 1i32,
        NewWord = 3i32,
        Start = 0i32,
        Upper = 2i32,
    }
}
