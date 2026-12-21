use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mail+DomainLiteralReader")]
cordl_type! {
    #[il2cpp("System.Net.Mail", "DomainLiteralReader", feature = "System+Net+Mail+DomainLiteralReader")]
    class DomainLiteralReader: __il::Il2CppObject {
        methods {
            static fn ReadReverse(data: __il::Gc<__il::Il2CppString>, index: i32) -> i32;
        }
    }
}
