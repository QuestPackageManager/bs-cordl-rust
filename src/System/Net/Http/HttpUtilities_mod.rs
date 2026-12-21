use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpUtilities")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpUtilities", feature = "System+Net+Http+HttpUtilities")]
    class HttpUtilities: __il::Il2CppObject {
        methods {
            static fn IsSecureWebSocketScheme(scheme: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsSupportedSecureScheme(scheme: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
