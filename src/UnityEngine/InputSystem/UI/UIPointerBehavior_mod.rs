use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+UIPointerBehavior")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "UIPointerBehavior")]
    enum UIPointerBehavior: i32 {
        AllPointersAsIs = 2i32,
        SingleMouseOrPenButMultiTouchAndTrack = 0i32,
        SingleUnifiedPointer = 1i32,
    }
}
