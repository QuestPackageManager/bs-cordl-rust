use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionType")]
    enum InputActionType: i32 {
        Button = 1i32,
        PassThrough = 2i32,
        Value = 0i32,
    }
}
