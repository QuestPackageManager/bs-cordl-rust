use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+TcpValidationHelpers")]
cordl_type! {
    #[il2cpp("System.Net", "TcpValidationHelpers", feature = "System+Net+TcpValidationHelpers")]
    class TcpValidationHelpers: __il::Il2CppObject {
        methods {
            static fn ValidatePortNumber(port: i32) -> bool;
        }
    }
}
