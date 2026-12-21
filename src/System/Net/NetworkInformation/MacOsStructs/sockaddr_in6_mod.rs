use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsStructs+sockaddr_in6")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.MacOsStructs", "sockaddr_in6", feature = "System+Net+NetworkInformation+MacOsStructs+sockaddr_in6")]
    struct sockaddr_in6 {
        fields {
            pub sin6_len: u8,
            pub sin6_family: u8,
            pub sin6_port: u16,
            pub sin6_flowinfo: u32,
            pub sin6_addr: crate::System::Net::NetworkInformation::MacOsStructs::in6_addr,
            pub sin6_scope_id: u32,
        }
    }
}
