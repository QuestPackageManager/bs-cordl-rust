use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerUnavailableReason")]
cordl_type! {
    #[il2cpp("", "MultiplayerUnavailableReason")]
    enum MultiplayerUnavailableReason: i32 {
        MaintenanceMode = 4i32,
        NetworkUnreachable = 1i32,
        ServerOffline = 3i32,
        UpdateRequired = 2i32,
    }
}
