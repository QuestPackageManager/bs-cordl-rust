use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IPAddressParser")]
cordl_type! {
    #[il2cpp("System.Net", "IPAddressParser", feature = "System+Net+IPAddressParser")]
    class IPAddressParser: __il::Il2CppObject {
        methods {
            static fn AppendHex(value: u16, buffer: __il::Gc<crate::System::Text::StringBuilder>);
            static fn AppendSections(address: __il::Gc<__il::Il2CppArray<u16>>, fromInclusive: i32, toExclusive: i32, buffer: __il::Gc<crate::System::Text::StringBuilder>);
            static fn ExtractIPv4Address(address: __il::Gc<__il::Il2CppArray<u16>>) -> u32;
            static fn FormatIPv4AddressNumber(number: i32, addressString: __il::Gc<__il::Il2CppObject>, offset: __il::ByRefMut<i32>);
            static fn IPv4AddressToStringHelper(address: u32, addressString: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn IPv4AddressToString_StringBuilder1(address: u32, destination: __il::Gc<crate::System::Text::StringBuilder>) = "IPv4AddressToString";
            static fn IPv4AddressToString_u32_0(address: u32) -> __il::Gc<__il::Il2CppString> = "IPv4AddressToString";
            static fn IPv6AddressToString(address: __il::Gc<__il::Il2CppArray<u16>>, scopeId: u32) -> __il::Gc<__il::Il2CppString>;
            static fn IPv6AddressToStringHelper(address: __il::Gc<__il::Il2CppArray<u16>>, scopeId: u32) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn Ipv4StringToAddress(ipSpan: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, address: __il::ByRefMut<i64>) -> bool;
            static fn Ipv6StringToAddress(ipSpan: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, numbers: __il::Gc<__il::Il2CppObject>, numbersLength: i32, scope: __il::ByRefMut<u32>) -> bool;
            static fn Parse(ipSpan: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, tryParse: bool) -> __il::Gc<crate::System::Net::IPAddress>;
            static fn Reverse(number: u16) -> u16;
        }
    }
}
