use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnixNetworkInterfaceFactoryPal")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnixNetworkInterfaceFactoryPal", feature = "System+Net+NetworkInformation+UnixNetworkInterfaceFactoryPal")]
    class UnixNetworkInterfaceFactoryPal: __il::Il2CppObject {
        methods {
            static fn Create() -> __il::Gc<crate::System::Net::NetworkInformation::NetworkInterfaceFactory>;
        }
    }
}
