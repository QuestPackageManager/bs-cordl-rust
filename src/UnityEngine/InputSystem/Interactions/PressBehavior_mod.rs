use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Interactions+PressBehavior")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Interactions", "PressBehavior")]
    enum PressBehavior: i32 {
        PressAndRelease = 2i32,
        PressOnly = 0i32,
        ReleaseOnly = 1i32,
    }
}
