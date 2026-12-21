use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsStructs+sockaddr_in")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.MacOsStructs", "sockaddr_in", feature = "System+Net+NetworkInformation+MacOsStructs+sockaddr_in")]
    struct sockaddr_in {
        fields {
            pub sin_len: u8,
            pub sin_family: u8,
            pub sin_port: u16,
            pub sin_addr: u32,
        }
    }
}
