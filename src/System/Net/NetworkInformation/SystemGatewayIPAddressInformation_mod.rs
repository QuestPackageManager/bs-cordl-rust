use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+SystemGatewayIPAddressInformation")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "SystemGatewayIPAddressInformation", feature = "System+Net+NetworkInformation+SystemGatewayIPAddressInformation")]
    class SystemGatewayIPAddressInformation: crate::System::Net::NetworkInformation::GatewayIPAddressInformation {
        fields {
            pub address: __il::Gc<crate::System::Net::IPAddress>,
        }
        methods {
            ctor fn New(address: __il::Gc<crate::System::Net::IPAddress>);
            static fn ToGatewayIpAddressInformationCollection(addresses: __il::Gc<crate::System::Net::NetworkInformation::IPAddressCollection>) -> __il::Gc<crate::System::Net::NetworkInformation::GatewayIPAddressInformationCollection>;
            inst fn _ctor(address: __il::Gc<crate::System::Net::IPAddress>) = ".ctor";
        }
    }
}
