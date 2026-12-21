use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+ConnectRequestResult")]
cordl_type! {
    #[il2cpp("LiteNetLib", "ConnectRequestResult")]
    enum ConnectRequestResult: i32 {
        NewConnection = 3i32,
        None = 0i32,
        P2PLose = 1i32,
        Reconnection = 2i32,
    }
}
