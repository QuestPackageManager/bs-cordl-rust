use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixAddressFamily")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "AixAddressFamily")]
    enum AixAddressFamily: i32 {
        AF_INET = 2i32,
        AF_INET6 = 24i32,
        AF_LINK = 18i32,
    }
}
