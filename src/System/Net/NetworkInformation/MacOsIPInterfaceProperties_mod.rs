use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsIPInterfaceProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "MacOsIPInterfaceProperties", feature = "System+Net+NetworkInformation+MacOsIPInterfaceProperties")]
    class MacOsIPInterfaceProperties: crate::System::Net::NetworkInformation::UnixIPInterfaceProperties {
        methods {
            ctor fn New(iface: __il::Gc<crate::System::Net::NetworkInformation::MacOsNetworkInterface>, addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>);
            static fn ParseRouteInfo_icall(iface: __il::Gc<__il::Il2CppString>, gw_addr_list: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>) -> bool;
            inst fn _ctor(iface: __il::Gc<crate::System::Net::NetworkInformation::MacOsNetworkInterface>, addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>) = ".ctor";
            virtual(5) fn get_GatewayAddresses() -> __il::Gc<crate::System::Net::NetworkInformation::GatewayIPAddressInformationCollection>;
        }
    }
}
