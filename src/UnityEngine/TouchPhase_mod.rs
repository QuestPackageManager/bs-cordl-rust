use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TouchPhase")]
cordl_type! {
    #[il2cpp("UnityEngine", "TouchPhase")]
    enum TouchPhase: i32 {
        Began = 0i32,
        Canceled = 4i32,
        Ended = 3i32,
        Moved = 1i32,
        Stationary = 2i32,
    }
}
