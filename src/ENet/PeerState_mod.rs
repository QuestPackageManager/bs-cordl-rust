use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+PeerState")]
cordl_type! {
    #[il2cpp("ENet", "PeerState")]
    enum PeerState: i32 {
        AcknowledgingConnect = 2i32,
        AcknowledgingDisconnect = 8i32,
        Connected = 5i32,
        Connecting = 1i32,
        ConnectionPending = 3i32,
        ConnectionSucceeded = 4i32,
        DisconnectLater = 6i32,
        Disconnected = 0i32,
        Disconnecting = 7i32,
        Uninitialized = -1i32,
        Zombie = 9i32,
    }
}
