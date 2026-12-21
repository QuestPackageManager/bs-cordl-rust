use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+TouchPhase")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "TouchPhase")]
    enum TouchPhase: i32 {
        Began = 1i32,
        Canceled = 4i32,
        Ended = 3i32,
        Moved = 2i32,
        None = 0i32,
        Stationary = 5i32,
    }
}
