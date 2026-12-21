use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+ColocationFailedReason")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "ColocationFailedReason")]
    enum ColocationFailedReason: i32 {
        AutomaticFailedToCreateAnchor = 0i32,
        AutomaticFailedToLocalizeAnchor = 3i32,
        AutomaticFailedToSaveAnchorToCloud = 1i32,
        AutomaticFailedToShareAnchor = 2i32,
    }
}
