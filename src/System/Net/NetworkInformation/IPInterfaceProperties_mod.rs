use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+IPInterfaceProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "IPInterfaceProperties", feature = "System+Net+NetworkInformation+IPInterfaceProperties")]
    class IPInterfaceProperties: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_GatewayAddresses() -> __il::Gc<crate::System::Net::NetworkInformation::GatewayIPAddressInformationCollection>;
            virtual(4) fn get_UnicastAddresses() -> __il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformationCollection>;
        }
    }
}
