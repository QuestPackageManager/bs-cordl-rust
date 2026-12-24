use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnixIPInterfaceProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnixIPInterfaceProperties", feature = "System+Net+NetworkInformation+UnixIPInterfaceProperties")]
    class UnixIPInterfaceProperties: crate::System::Net::NetworkInformation::IPInterfaceProperties, contract = UnixIPInterfaceProperties_Methods {
        fields {
            pub iface: __il::Gc<crate::System::Net::NetworkInformation::UnixNetworkInterface>,
            pub addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>,
        }
        methods {
            ctor fn New(iface: __il::Gc<crate::System::Net::NetworkInformation::UnixNetworkInterface>, addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>);
            inst fn _ctor(iface: __il::Gc<crate::System::Net::NetworkInformation::UnixNetworkInterface>, addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>) = ".ctor";
            virtual(4) fn get_UnicastAddresses() -> __il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformationCollection>;
        }
    }
}
