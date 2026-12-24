use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+CommonUnixIPGlobalProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "CommonUnixIPGlobalProperties", feature = "System+Net+NetworkInformation+CommonUnixIPGlobalProperties")]
    class CommonUnixIPGlobalProperties: crate::System::Net::NetworkInformation::IPGlobalProperties, contract = CommonUnixIPGlobalProperties_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_DomainName() -> __il::Gc<__il::Il2CppString>;
            static fn getdomainname(name: __il::Gc<__il::Il2CppArray<u8>>, len: i32) -> i32;
        }
    }
}
