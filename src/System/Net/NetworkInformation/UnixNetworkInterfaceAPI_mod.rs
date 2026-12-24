use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnixNetworkInterfaceAPI")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnixNetworkInterfaceAPI", feature = "System+Net+NetworkInformation+UnixNetworkInterfaceAPI")]
    class UnixNetworkInterfaceAPI: crate::System::Net::NetworkInformation::NetworkInterfaceFactory, contract = UnixNetworkInterfaceAPI_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn freeifaddrs(ifap: crate::System::IntPtr);
            static fn getifaddrs(ifap: __il::ByRefMut<crate::System::IntPtr>) -> i32;
        }
    }
}
