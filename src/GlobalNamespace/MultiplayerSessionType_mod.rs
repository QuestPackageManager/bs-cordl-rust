use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSessionType")]
cordl_type! {
    #[il2cpp("", "MultiplayerSessionType")]
    enum MultiplayerSessionType: i32 {
        DedicatedServer = 2i32,
        Player = 0i32,
        Spectator = 1i32,
    }
}
