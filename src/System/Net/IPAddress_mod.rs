use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IPAddress")]
cordl_type! {
    #[il2cpp("System.Net", "IPAddress", feature = "System+Net+IPAddress")]
    class IPAddress: __il::Il2CppObject {
        fields {
            pub _addressOrScopeId: u32,
            pub _numbers: __il::Gc<__il::Il2CppArray<u16>>,
            pub _toString: __il::Gc<__il::Il2CppString>,
            pub _hashCode: i32,
        }
        consts {
            LoopbackMask: i64 = 255i64;
            NumberOfLabels: i32 = 8i32;
        }
        types {
            #[cfg(feature = "System+Net+IPAddress+ReadOnlyIPAddress")]
            pub ReadOnlyIPAddress = crate::System::Net::IPAddress_ReadOnlyIPAddress;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(comparand: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals__cordl_bool0(comparandObj: __il::Gc<__il::Il2CppObject>, compareScopeId: bool) -> bool = "Equals";
            inst fn GetAddressBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            static fn IsLoopback(address: __il::Gc<crate::System::Net::IPAddress>) -> bool;
            inst fn MapToIPv6() -> __il::Gc<crate::System::Net::IPAddress>;
            ctor fn New_Il2CppArray5(address: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i64_1(address: __il::Gc<__il::Il2CppArray<u8>>, scopeid: i64);
            ctor fn New_Il2CppArray_u32_4(numbers: __il::Gc<__il::Il2CppArray<u16>>, scopeid: u32);
            ctor fn New_Il2CppObject_i32_u32_3(numbers: __il::Gc<__il::Il2CppObject>, numbersLength: i32, scopeid: u32);
            ctor fn New_ReadOnlySpan_1_6(address: crate::System::ReadOnlySpan_1<u8>);
            ctor fn New_ReadOnlySpan_1_i64_2(address: crate::System::ReadOnlySpan_1<u8>, scopeid: i64);
            ctor fn New_i64_0(newAddress: i64);
            static fn Parse(ipString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::IPAddress>;
            static fn ThrowAddressNullException() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(ipString: __il::Gc<__il::Il2CppString>, address: __il::ByRefMut<__il::Gc<crate::System::Net::IPAddress>>) -> bool;
            inst fn TryWriteBytes(destination: crate::System::Span_1<u8>, bytesWritten: __il::ByRefMut<i32>) -> bool;
            inst fn WriteIPv4Bytes(destination: crate::System::Span_1<u8>);
            inst fn WriteIPv6Bytes(destination: crate::System::Span_1<u8>);
            inst fn _ctor_Il2CppArray5(address: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i64_1(address: __il::Gc<__il::Il2CppArray<u8>>, scopeid: i64) = ".ctor";
            inst fn _ctor_Il2CppArray_u32_4(numbers: __il::Gc<__il::Il2CppArray<u16>>, scopeid: u32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_u32_3(numbers: __il::Gc<__il::Il2CppObject>, numbersLength: i32, scopeid: u32) = ".ctor";
            inst fn _ctor_ReadOnlySpan_1_6(address: crate::System::ReadOnlySpan_1<u8>) = ".ctor";
            inst fn _ctor_ReadOnlySpan_1_i64_2(address: crate::System::ReadOnlySpan_1<u8>, scopeid: i64) = ".ctor";
            inst fn _ctor_i64_0(newAddress: i64) = ".ctor";
            inst fn get_AddressFamily() -> crate::System::Net::Sockets::AddressFamily;
            inst fn get_IsIPv4() -> bool;
            inst fn get_IsIPv6() -> bool;
            inst fn get_IsIPv6Multicast() -> bool;
            inst fn get_PrivateAddress() -> u32;
            inst fn get_PrivateScopeId() -> u32;
            inst fn get_ScopeId() -> i64;
            inst fn set_PrivateAddress(value: u32);
            inst fn set_PrivateScopeId(value: u32);
        }
    }
}
