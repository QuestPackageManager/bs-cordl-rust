use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+NetworkInterfaceFactoryPal")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "NetworkInterfaceFactoryPal", feature = "System+Net+NetworkInformation+NetworkInterfaceFactoryPal")]
    class NetworkInterfaceFactoryPal: __il::Il2CppObject {
        methods {
            static fn Create() -> __il::Gc<crate::System::Net::NetworkInformation::NetworkInterfaceFactory>;
        }
    }
}
