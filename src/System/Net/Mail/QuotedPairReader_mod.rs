use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mail+QuotedPairReader")]
cordl_type! {
    #[il2cpp("System.Net.Mail", "QuotedPairReader", feature = "System+Net+Mail+QuotedPairReader")]
    class QuotedPairReader: __il::Il2CppObject {
        methods {
            static fn CountBackslashes(data: __il::Gc<__il::Il2CppString>, index: i32) -> i32;
            static fn CountQuotedChars(data: __il::Gc<__il::Il2CppString>, index: i32, permitUnicodeEscaping: bool) -> i32;
        }
    }
}
