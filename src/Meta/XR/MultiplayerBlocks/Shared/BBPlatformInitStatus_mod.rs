use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+BBPlatformInitStatus")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "BBPlatformInitStatus")]
    enum BBPlatformInitStatus: i32 {
        Failed = 3i32,
        Initializing = 1i32,
        NotStarted = 0i32,
        Succeeded = 2i32,
    }
}
