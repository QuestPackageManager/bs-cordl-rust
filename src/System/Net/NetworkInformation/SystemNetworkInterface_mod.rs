use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+SystemNetworkInterface")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "SystemNetworkInterface", feature = "System+Net+NetworkInformation+SystemNetworkInterface")]
    class SystemNetworkInterface: __il::Il2CppObject {
        methods {
            static fn GetNetworkInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::NetworkInformation::NetworkInterface>>>;
        }
    }
}
