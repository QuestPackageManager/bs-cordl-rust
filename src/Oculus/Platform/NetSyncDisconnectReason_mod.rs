use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+NetSyncDisconnectReason")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "NetSyncDisconnectReason")]
    enum NetSyncDisconnectReason: i32 {
        Failed = 3i32,
        LocalTerminated = 1i32,
        Lost = 4i32,
        ServerTerminated = 2i32,
        Unknown = 0i32,
    }
}
