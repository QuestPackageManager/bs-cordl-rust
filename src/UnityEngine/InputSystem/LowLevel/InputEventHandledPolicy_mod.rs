use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventHandledPolicy")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventHandledPolicy")]
    enum InputEventHandledPolicy: i32 {
        SuppressActionEventNotifications = 1i32,
        SuppressStateUpdates = 0i32,
    }
}
