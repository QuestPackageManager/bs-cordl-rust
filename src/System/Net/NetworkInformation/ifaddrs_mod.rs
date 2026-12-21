use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+ifaddrs")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "ifaddrs", feature = "System+Net+NetworkInformation+ifaddrs")]
    struct ifaddrs {
        fields {
            pub ifa_next: crate::System::IntPtr,
            pub ifa_name: __il::Gc<__il::Il2CppString>,
            pub ifa_flags: u32,
            pub ifa_addr: crate::System::IntPtr,
            pub ifa_netmask: crate::System::IntPtr,
            pub ifa_ifu: crate::System::Net::NetworkInformation::ifa_ifu,
            pub ifa_data: crate::System::IntPtr,
        }
    }
}
