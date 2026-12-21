use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ValidationHelper")]
cordl_type! {
    #[il2cpp("System.Net", "ValidationHelper", feature = "System+Net+ValidationHelper")]
    class ValidationHelper: __il::Il2CppObject {
        methods {
            static fn IsBlankString(stringValue: __il::Gc<__il::Il2CppString>) -> bool;
            static fn MakeStringNull(stringValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ValidateTcpPort(port: i32) -> bool;
        }
    }
}
