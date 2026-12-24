use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IPv4AddressHelper")]
cordl_type! {
    #[il2cpp("System", "IPv4AddressHelper", feature = "System+IPv4AddressHelper")]
    class IPv4AddressHelper: __il::Il2CppObject {
        methods {
            static fn IsValid(name: __il::Gc<__il::Il2CppObject>, start: i32, end: __il::ByRefMut<i32>, allowIPv6: bool, notImplicitFile: bool, unknownScheme: bool) -> bool;
            static fn IsValidCanonical(name: __il::Gc<__il::Il2CppObject>, start: i32, end: __il::ByRefMut<i32>, allowIPv6: bool, notImplicitFile: bool) -> bool;
            static fn Parse(name: __il::Gc<__il::Il2CppString>, numbers: __il::Gc<__il::Il2CppObject>, start: i32, end: i32) -> bool;
            static fn ParseCanonical(name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, numbers: __il::Gc<__il::Il2CppObject>, start: i32, end: i32) -> bool;
            static fn ParseCanonicalName(str: __il::Gc<__il::Il2CppString>, start: i32, end: i32, isLoopback: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString>;
            static fn ParseHostNumber(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, start: i32, end: i32) -> i32;
            static fn ParseNonCanonical(name: __il::Gc<__il::Il2CppObject>, start: i32, end: __il::ByRefMut<i32>, notImplicitFile: bool) -> i64;
        }
    }
}
