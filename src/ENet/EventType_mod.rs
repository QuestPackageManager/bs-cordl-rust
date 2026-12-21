use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+EventType")]
cordl_type! {
    #[il2cpp("ENet", "EventType")]
    enum EventType: i32 {
        Connect = 1i32,
        Disconnect = 2i32,
        None = 0i32,
        Receive = 3i32,
        Timeout = 4i32,
    }
}
