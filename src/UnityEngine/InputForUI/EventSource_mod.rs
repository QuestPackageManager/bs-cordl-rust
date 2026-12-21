use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventSource")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventSource")]
    enum EventSource: i32 {
        Gamepad = 2i32,
        Keyboard = 1i32,
        Mouse = 3i32,
        Pen = 4i32,
        Touch = 5i32,
        TrackedDevice = 6i32,
        Unspecified = 0i32,
    }
}
