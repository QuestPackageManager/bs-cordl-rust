use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Net+IPAddress")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Net", "IPAddress", feature = "Org+BouncyCastle+Utilities+Net+IPAddress")]
    class IPAddress: __il::Il2CppObject {
        methods {
            static fn IsMaskValue(component: __il::Gc<__il::Il2CppString>, _cordl_size: i32) -> bool;
            static fn IsValid(address: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidIPv4(address: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidIPv4WithNetmask(address: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidIPv6(address: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidIPv6WithNetmask(address: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsValidWithNetMask(address: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn unsafeIsValidIPv4(address: __il::Gc<__il::Il2CppString>) -> bool;
            static fn unsafeIsValidIPv6(address: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
