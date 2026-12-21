use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+IdnMapping")]
cordl_type! {
    #[il2cpp("System.Globalization", "IdnMapping", feature = "System+Globalization+IdnMapping")]
    class IdnMapping: __il::Il2CppObject {
        fields {
            pub allow_unassigned: bool,
            pub use_std3: bool,
            pub puny: __il::Gc<crate::System::Globalization::Punycode>,
        }
        methods {
            inst fn Convert(input: __il::Gc<__il::Il2CppString>, index: i32, count: i32, toAscii: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetAscii_Il2CppString0(unicode: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAscii";
            inst fn GetAscii_i32_i32_1(unicode: __il::Gc<__il::Il2CppString>, index: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "GetAscii";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetUnicode_Il2CppString0(ascii: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetUnicode";
            inst fn GetUnicode_i32_i32_1(ascii: __il::Gc<__il::Il2CppString>, index: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "GetUnicode";
            inst fn NamePrep(s: __il::Gc<__il::Il2CppString>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn ToAscii(s: __il::Gc<__il::Il2CppString>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn ToUnicode(s: __il::Gc<__il::Il2CppString>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn VerifyLength(s: __il::Gc<__il::Il2CppString>, offset: i32);
            inst fn VerifyProhibitedCharacters(s: __il::Gc<__il::Il2CppString>, offset: i32);
            inst fn VerifyStd3AsciiRules(s: __il::Gc<__il::Il2CppString>, offset: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
