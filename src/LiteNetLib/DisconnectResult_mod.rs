use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+DisconnectResult")]
cordl_type! {
    #[il2cpp("LiteNetLib", "DisconnectResult")]
    enum DisconnectResult: i32 {
        Disconnect = 2i32,
        None = 0i32,
        Reject = 1i32,
    }
}
