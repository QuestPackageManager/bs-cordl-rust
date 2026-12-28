use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioType")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioType")]
    enum AudioType: i32 {
        UNKNOWN = 0i32,
        ACC = 1i32,
        AIFF = 2i32,
        IT = 10i32,
        _cordl_MOD = 12i32 => "MOD",
        MPEG = 13i32,
        OGGVORBIS = 14i32,
        S3M = 17i32,
        WAV = 20i32,
        XM = 21i32,
        XMA = 22i32,
        VAG = 23i32,
        AUDIOQUEUE = 24i32,
    }
}
