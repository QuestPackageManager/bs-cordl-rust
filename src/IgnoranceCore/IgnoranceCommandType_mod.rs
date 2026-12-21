use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceCommandType")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceCommandType")]
    enum IgnoranceCommandType: i32 {
        ClientStatusRequest = 1i32,
        ClientWantsToStop = 0i32,
        ServerKickPeer = 2i32,
        ServerStatusRequest = 3i32,
    }
}
