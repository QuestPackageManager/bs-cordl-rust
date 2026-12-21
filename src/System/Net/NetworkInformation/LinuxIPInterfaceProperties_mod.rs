use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+LinuxIPInterfaceProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "LinuxIPInterfaceProperties", feature = "System+Net+NetworkInformation+LinuxIPInterfaceProperties")]
    class LinuxIPInterfaceProperties: crate::System::Net::NetworkInformation::UnixIPInterfaceProperties {
        methods {
            ctor fn New(iface: __il::Gc<crate::System::Net::NetworkInformation::LinuxNetworkInterface>, addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>);
            inst fn ParseRouteInfo(iface: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::NetworkInformation::IPAddressCollection>;
            inst fn _ctor(iface: __il::Gc<crate::System::Net::NetworkInformation::LinuxNetworkInterface>, addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>) = ".ctor";
            virtual(5) fn get_GatewayAddresses() -> __il::Gc<crate::System::Net::NetworkInformation::GatewayIPAddressInformationCollection>;
        }
    }
}
