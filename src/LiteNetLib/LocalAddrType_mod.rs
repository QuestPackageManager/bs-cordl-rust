use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+LocalAddrType")]
cordl_type! {
    #[il2cpp("LiteNetLib", "LocalAddrType")]
    enum LocalAddrType: i32 {
        All = 3i32,
        IPv4 = 1i32,
        IPv6 = 2i32,
    }
}
