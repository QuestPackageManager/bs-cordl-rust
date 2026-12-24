use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnixNetworkInterface")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnixNetworkInterface", feature = "System+Net+NetworkInformation+UnixNetworkInterface")]
    class UnixNetworkInterface: crate::System::Net::NetworkInformation::NetworkInterface, contract = UnixNetworkInterface_Methods {
        fields {
            pub ipproperties: __il::Gc<crate::System::Net::NetworkInformation::IPInterfaceProperties>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub addresses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::IPAddress>>>,
            pub macAddress: __il::Gc<__il::Il2CppArray<u8>>,
            pub _cordl_type: crate::System::Net::NetworkInformation::NetworkInterfaceType,
        }
        methods {
            inst fn AddAddress(address: __il::Gc<crate::System::Net::IPAddress>);
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn SetLinkLayerInfo(index: i32, macAddress: __il::Gc<__il::Il2CppArray<u8>>, _cordl_type: crate::System::Net::NetworkInformation::NetworkInterfaceType);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(4) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_NetworkInterfaceType() -> crate::System::Net::NetworkInformation::NetworkInterfaceType;
        }
    }
}
