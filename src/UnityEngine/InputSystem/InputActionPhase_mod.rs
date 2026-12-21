use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionPhase")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionPhase")]
    enum InputActionPhase: i32 {
        Canceled = 4i32,
        Disabled = 0i32,
        Performed = 3i32,
        Started = 2i32,
        Waiting = 1i32,
    }
}
