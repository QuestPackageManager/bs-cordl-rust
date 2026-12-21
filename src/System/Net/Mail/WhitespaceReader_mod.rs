use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mail+WhitespaceReader")]
cordl_type! {
    #[il2cpp("System.Net.Mail", "WhitespaceReader", feature = "System+Net+Mail+WhitespaceReader")]
    class WhitespaceReader: __il::Il2CppObject {
        methods {
            static fn ReadCfwsReverse(data: __il::Gc<__il::Il2CppString>, index: i32) -> i32;
            static fn ReadFwsReverse(data: __il::Gc<__il::Il2CppString>, index: i32) -> i32;
        }
    }
}
