use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimationPlayMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationPlayMode")]
    enum AnimationPlayMode: i32 {
        Mix = 2i32,
        Queue = 1i32,
        Stop = 0i32,
    }
}
