use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IPv6AddressHelper")]
cordl_type! {
    #[il2cpp("System", "IPv6AddressHelper", feature = "System+IPv6AddressHelper")]
    class IPv6AddressHelper: __il::Il2CppObject {
        methods {
            static fn FindCompressionRange(numbers: crate::System::ReadOnlySpan_1<u16>) -> crate::System::ValueTuple_2<i32, i32>;
            static fn InternalIsValid(name: __il::Gc<__il::Il2CppObject>, start: i32, end: __il::ByRefMut<i32>, validateStrictAddress: bool) -> bool;
            static fn IsLoopback(numbers: crate::System::ReadOnlySpan_1<u16>) -> bool;
            static fn IsValid(name: __il::Gc<__il::Il2CppObject>, start: i32, end: __il::ByRefMut<i32>) -> bool;
            static fn IsValidStrict(name: __il::Gc<__il::Il2CppObject>, start: i32, end: __il::ByRefMut<i32>) -> bool;
            static fn Parse(address: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, numbers: __il::Gc<__il::Il2CppObject>, start: i32, scopeId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn ParseCanonicalName(str: __il::Gc<__il::Il2CppString>, start: i32, isLoopback: __il::ByRefMut<bool>, scopeId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppString>;
            static fn ShouldHaveIpv4Embedded(numbers: crate::System::ReadOnlySpan_1<u16>) -> bool;
        }
    }
}
