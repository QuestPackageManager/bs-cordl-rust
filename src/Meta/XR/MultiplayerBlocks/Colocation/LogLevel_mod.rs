use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+LogLevel")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "LogLevel")]
    enum LogLevel: i32 {
        Error = 3i32,
        Info = 1i32,
        SharedSpatialAnchorsError = 4i32,
        Verbose = 0i32,
        Warning = 2i32,
    }
}
