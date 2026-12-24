use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+IPInterfaceProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "IPInterfaceProperties", feature = "System+Net+NetworkInformation+IPInterfaceProperties")]
    class IPInterfaceProperties: __il::Il2CppObject, contract = IPInterfaceProperties_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_GatewayAddresses() -> __il::Gc<crate::System::Net::NetworkInformation::GatewayIPAddressInformationCollection>;
            abstract(4) fn get_UnicastAddresses() -> __il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformationCollection>;
        }
    }
}
