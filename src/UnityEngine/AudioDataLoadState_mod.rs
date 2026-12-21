use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioDataLoadState")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioDataLoadState")]
    enum AudioDataLoadState: i32 {
        Failed = 3i32,
        Loaded = 2i32,
        Loading = 1i32,
        Unloaded = 0i32,
    }
}
