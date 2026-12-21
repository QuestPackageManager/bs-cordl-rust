use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsNetworkInterfaceAPI")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "MacOsNetworkInterfaceAPI", feature = "System+Net+NetworkInformation+MacOsNetworkInterfaceAPI")]
    class MacOsNetworkInterfaceAPI: crate::System::Net::NetworkInformation::UnixNetworkInterfaceAPI {
        fields {
            pub AF_INET6: i32,
        }
        methods {
            virtual(4) fn GetAllNetworkInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::NetworkInformation::NetworkInterface>>>;
            ctor fn New_0();
            ctor fn New_i32_1(AF_INET6: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(AF_INET6: i32) = ".ctor";
        }
    }
}
