use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpValidationHelpers")]
cordl_type! {
    #[il2cpp("System.Net", "HttpValidationHelpers", feature = "System+Net+HttpValidationHelpers")]
    class HttpValidationHelpers: __il::Il2CppObject {
        methods {
            static fn IsInvalidMethodOrHeaderString(stringValue: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
