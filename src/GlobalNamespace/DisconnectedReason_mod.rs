use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisconnectedReason")]
cordl_type! {
    #[il2cpp("", "DisconnectedReason")]
    enum DisconnectedReason: i32 {
        ClientConnectionClosed = 8i32,
        IncompatibleServerAPI = 11i32,
        Kicked = 4i32,
        MasterServerUnreachable = 7i32,
        NetworkDisconnected = 9i32,
        ServerAtCapacity = 5i32,
        ServerConnectionClosed = 6i32,
        ServerTerminated = 10i32,
        Timeout = 3i32,
        Unknown = 1i32,
        UserInitiated = 2i32,
    }
}
