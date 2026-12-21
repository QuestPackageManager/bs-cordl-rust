use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+ConnectionRequestResult")]
cordl_type! {
    #[il2cpp("LiteNetLib", "ConnectionRequestResult")]
    enum ConnectionRequestResult: i32 {
        Accept = 1i32,
        None = 0i32,
        Reject = 2i32,
        RejectForce = 3i32,
    }
}
