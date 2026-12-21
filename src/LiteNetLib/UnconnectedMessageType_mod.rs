use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+UnconnectedMessageType")]
cordl_type! {
    #[il2cpp("LiteNetLib", "UnconnectedMessageType")]
    enum UnconnectedMessageType: i32 {
        BasicMessage = 0i32,
        Broadcast = 1i32,
    }
}
