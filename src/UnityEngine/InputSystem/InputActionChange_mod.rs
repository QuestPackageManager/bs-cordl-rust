use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionChange")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionChange")]
    enum InputActionChange: i32 {
        ActionCanceled = 6i32,
        ActionDisabled = 1i32,
        ActionEnabled = 0i32,
        ActionMapDisabled = 3i32,
        ActionMapEnabled = 2i32,
        ActionPerformed = 5i32,
        ActionStarted = 4i32,
        BoundControlsAboutToChange = 7i32,
        BoundControlsChanged = 8i32,
    }
}
