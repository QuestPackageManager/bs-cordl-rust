use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimatorRecorderMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorRecorderMode")]
    enum AnimatorRecorderMode: i32 {
        Offline = 0i32,
        Playback = 1i32,
        Record = 2i32,
    }
}
