use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioClipLoadType")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioClipLoadType")]
    enum AudioClipLoadType: i32 {
        CompressedInMemory = 1i32,
        DecompressOnLoad = 0i32,
        Streaming = 2i32,
    }
}
