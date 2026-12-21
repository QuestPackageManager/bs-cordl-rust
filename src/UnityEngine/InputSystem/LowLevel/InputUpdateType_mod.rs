use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputUpdateType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputUpdateType")]
    enum InputUpdateType: i32 {
        BeforeRender = 4i32,
        Default = 11i32,
        Dynamic = 1i32,
        Editor = 8i32,
        Fixed = 2i32,
        Manual = 16i32,
        None = 0i32,
    }
}
