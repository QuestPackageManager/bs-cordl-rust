use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+ConnectionState")]
cordl_type! {
    #[il2cpp("LiteNetLib", "ConnectionState")]
    enum ConnectionState: u8 {
        Any = 14u8,
        Connected = 4u8,
        Disconnected = 16u8,
        Outgoing = 2u8,
        ShutdownRequested = 8u8,
    }
}
