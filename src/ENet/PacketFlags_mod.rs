use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+PacketFlags")]
cordl_type! {
    #[il2cpp("ENet", "PacketFlags")]
    enum PacketFlags: i32 {
        Instant = 16i32,
        NoAllocate = 4i32,
        None = 0i32,
        Reliable = 1i32,
        Sent = 256i32,
        UnreliableFragmented = 8i32,
        Unsequenced = 2i32,
        Unthrottled = 32i32,
    }
}
