use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mail+QuotedStringFormatReader")]
cordl_type! {
    #[il2cpp("System.Net.Mail", "QuotedStringFormatReader", feature = "System+Net+Mail+QuotedStringFormatReader")]
    class QuotedStringFormatReader: __il::Il2CppObject {
        methods {
            static fn IsValidQtext(allowUnicode: bool, ch: __il::Il2CppChar) -> bool;
            static fn ReadReverseQuoted(data: __il::Gc<__il::Il2CppString>, index: i32, permitUnicode: bool) -> i32;
            static fn ReadReverseUnQuoted(data: __il::Gc<__il::Il2CppString>, index: i32, permitUnicode: bool, expectCommaDelimiter: bool) -> i32;
        }
    }
}
