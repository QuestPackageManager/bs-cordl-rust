use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UpdateConnectionStateReason")]
cordl_type! {
    #[il2cpp("", "UpdateConnectionStateReason")]
    enum UpdateConnectionStateReason: i32 {
        Connected = 2i32,
        ConnectionFailed = 8i32,
        Init = 0i32,
        ManualDisconnect = 6i32,
        OnDestroy = 9i32,
        PlayerOrderChanged = 1i32,
        RemoteDisconnect = 7i32,
        StartDedicatedServer = 4i32,
        StartSession = 3i32,
        SyncTimeInitialized = 5i32,
    }
}
