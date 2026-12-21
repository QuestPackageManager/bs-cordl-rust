use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsStructs+sockaddr")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.MacOsStructs", "sockaddr", feature = "System+Net+NetworkInformation+MacOsStructs+sockaddr")]
    struct sockaddr {
        fields {
            pub sa_len: u8,
            pub sa_family: u8,
        }
    }
}
