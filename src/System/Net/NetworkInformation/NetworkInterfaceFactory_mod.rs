use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+NetworkInterfaceFactory")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "NetworkInterfaceFactory", feature = "System+Net+NetworkInformation+NetworkInterfaceFactory")]
    class NetworkInterfaceFactory: __il::Il2CppObject, contract = NetworkInterfaceFactory_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Net::NetworkInformation::NetworkInterfaceFactory>;
            abstract(4) fn GetAllNetworkInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::NetworkInformation::NetworkInterface>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
