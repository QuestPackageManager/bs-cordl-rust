use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+sockaddr_in6")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "sockaddr_in6", feature = "System+Net+NetworkInformation+sockaddr_in6")]
    struct sockaddr_in6 {
        fields {
            pub sin6_family: u16,
            pub sin6_port: u16,
            pub sin6_flowinfo: u32,
            pub sin6_addr: crate::System::Net::NetworkInformation::in6_addr,
            pub sin6_scope_id: u32,
        }
    }
}
