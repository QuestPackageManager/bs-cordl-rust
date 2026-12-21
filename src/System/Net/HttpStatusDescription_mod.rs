use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpStatusDescription")]
cordl_type! {
    #[il2cpp("System.Net", "HttpStatusDescription", feature = "System+Net+HttpStatusDescription")]
    class HttpStatusDescription: __il::Il2CppObject {
        methods {
            static fn Get_HttpStatusCode0(code: crate::System::Net::HttpStatusCode) -> __il::Gc<__il::Il2CppString> = "Get";
            static fn Get_i32_1(code: i32) -> __il::Gc<__il::Il2CppString> = "Get";
        }
    }
}
