use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+StringExtensions")]
cordl_type! {
    #[il2cpp("System", "StringExtensions", feature = "System+StringExtensions")]
    class StringExtensions: __il::Il2CppObject {
        methods {
            static fn SubstringTrim(value: __il::Gc<__il::Il2CppString>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
