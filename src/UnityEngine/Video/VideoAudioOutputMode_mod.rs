use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoAudioOutputMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoAudioOutputMode")]
    enum VideoAudioOutputMode: i32 {
        APIOnly = 3i32,
        AudioSource = 1i32,
        Direct = 2i32,
        None = 0i32,
    }
}
