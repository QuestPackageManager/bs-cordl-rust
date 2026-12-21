use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebExceptionMapping")]
cordl_type! {
    #[il2cpp("System.Net", "WebExceptionMapping", feature = "System+Net+WebExceptionMapping")]
    class WebExceptionMapping: __il::Il2CppObject {
        methods {
            static fn GetWebStatusString(status: crate::System::Net::WebExceptionStatus) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
