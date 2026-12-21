use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioRandomContainerPlaybackMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioRandomContainerPlaybackMode")]
    enum AudioRandomContainerPlaybackMode: i32 {
        Random = 2i32,
        Sequential = 0i32,
        Shuffle = 1i32,
    }
}
