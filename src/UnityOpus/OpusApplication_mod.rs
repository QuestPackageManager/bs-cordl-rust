use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityOpus+OpusApplication")]
cordl_type! {
    #[il2cpp("UnityOpus", "OpusApplication")]
    enum OpusApplication: i32 {
        Audio = 2049i32,
        RestrictedLowDelay = 2051i32,
        VoIP = 2048i32,
    }
}
