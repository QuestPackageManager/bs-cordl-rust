use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriHostNameType")]
cordl_type! {
    #[il2cpp("System", "UriHostNameType")]
    enum UriHostNameType: i32 {
        Basic = 1i32,
        Dns = 2i32,
        IPv4 = 3i32,
        IPv6 = 4i32,
        Unknown = 0i32,
    }
}
