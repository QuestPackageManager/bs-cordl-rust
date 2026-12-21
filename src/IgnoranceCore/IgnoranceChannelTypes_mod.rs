use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceChannelTypes")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceChannelTypes")]
    enum IgnoranceChannelTypes: i32 {
        Reliable = 1i32,
        ReliableUnsequenced = 3i32,
        Unreliable = 2i32,
        UnreliableFragmented = 8i32,
        UnreliableSequenced = 0i32,
        Unthrottled = 32i32,
    }
}
