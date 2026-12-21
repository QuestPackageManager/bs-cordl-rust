use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+UIPointerType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "UIPointerType")]
    enum UIPointerType: i32 {
        MouseOrPen = 1i32,
        None = 0i32,
        Touch = 2i32,
        Tracked = 3i32,
    }
}
