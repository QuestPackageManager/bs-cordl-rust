use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Address")]
cordl_type! {
    #[il2cpp("ENet", "Address", feature = "ENet+Address")]
    struct Address {
        fields {
            pub nativeAddress: crate::ENet::ENetAddress,
        }
        methods {
            inst fn GetHost() -> __il::Gc<__il::Il2CppString>;
            inst fn GetIP() -> __il::Gc<__il::Il2CppString>;
            inst fn SetHost(hostName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn SetIP(ip: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor(address: crate::ENet::ENetAddress) = ".ctor";
            inst fn get_NativeData() -> crate::ENet::ENetAddress;
            inst fn get_Port() -> u16;
            inst fn set_NativeData(value: crate::ENet::ENetAddress);
            inst fn set_Port(value: u16);
        }
    }
}
