use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkMessageType")]
cordl_type! {
    #[il2cpp("", "NetworkMessageType")]
    enum NetworkMessageType: u8 {
        GameplayRpc = 1u8,
        MenuRpc = 0u8,
        NodePoseSyncState = 2u8,
        NodePoseSyncStateDelta = 4u8,
        OptionalAvatarData = 6u8,
        ScoreSyncState = 3u8,
        ScoreSyncStateDelta = 5u8,
    }
}
