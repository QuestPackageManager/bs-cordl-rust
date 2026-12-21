use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UncNameHelper")]
cordl_type! {
    #[il2cpp("System", "UncNameHelper", feature = "System+UncNameHelper")]
    class UncNameHelper: __il::Il2CppObject {
        methods {
            static fn IsValid(name: __il::Gc<__il::Il2CppObject>, start: u16, returnedEnd: __il::ByRefMut<i32>, notImplicitFile: bool) -> bool;
            static fn ParseCanonicalName(str: __il::Gc<__il::Il2CppString>, start: i32, end: i32, loopback: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
