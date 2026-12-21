use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+DisconnectReason")]
cordl_type! {
    #[il2cpp("LiteNetLib", "DisconnectReason")]
    enum DisconnectReason: i32 {
        ConnectionFailed = 0i32,
        ConnectionRejected = 6i32,
        DisconnectPeerCalled = 5i32,
        HostUnreachable = 2i32,
        InvalidProtocol = 7i32,
        NetworkUnreachable = 3i32,
        PeerToPeerConnection = 10i32,
        Reconnect = 9i32,
        RemoteConnectionClose = 4i32,
        Timeout = 1i32,
        UnknownHost = 8i32,
    }
}
