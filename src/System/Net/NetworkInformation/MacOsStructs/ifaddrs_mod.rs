use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsStructs+ifaddrs")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.MacOsStructs", "ifaddrs", feature = "System+Net+NetworkInformation+MacOsStructs+ifaddrs")]
    struct ifaddrs {
        fields {
            pub ifa_next: crate::System::IntPtr,
            pub ifa_name: __il::Gc<__il::Il2CppString>,
            pub ifa_flags: u32,
            pub ifa_addr: crate::System::IntPtr,
            pub ifa_netmask: crate::System::IntPtr,
            pub ifa_dstaddr: crate::System::IntPtr,
            pub ifa_data: crate::System::IntPtr,
        }
    }
}
