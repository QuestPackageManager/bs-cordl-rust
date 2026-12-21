use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioSpeakerMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioSpeakerMode")]
    enum AudioSpeakerMode: i32 {
        Mode5point1 = 5i32,
        Mode7point1 = 6i32,
        Mono = 1i32,
        Prologic = 7i32,
        Quad = 3i32,
        Raw = 0i32,
        Stereo = 2i32,
        Surround = 4i32,
    }
}
