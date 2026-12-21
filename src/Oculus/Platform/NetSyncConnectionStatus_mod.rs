use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+NetSyncConnectionStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "NetSyncConnectionStatus")]
    enum NetSyncConnectionStatus: i32 {
        Connected = 3i32,
        Connecting = 1i32,
        Disconnected = 2i32,
        Unknown = 0i32,
    }
}
