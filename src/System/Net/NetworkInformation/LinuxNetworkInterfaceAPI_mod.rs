use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+LinuxNetworkInterfaceAPI")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "LinuxNetworkInterfaceAPI", feature = "System+Net+NetworkInformation+LinuxNetworkInterfaceAPI")]
    class LinuxNetworkInterfaceAPI: crate::System::Net::NetworkInformation::UnixNetworkInterfaceAPI {
        methods {
            static fn FreeInterfaceAddresses(ifap: crate::System::IntPtr);
            virtual(4) fn GetAllNetworkInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::NetworkInformation::NetworkInterface>>>;
            static fn GetInterfaceAddresses(ifap: __il::ByRefMut<crate::System::IntPtr>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
