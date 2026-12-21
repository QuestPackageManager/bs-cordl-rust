use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimatorUpdateMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorUpdateMode")]
    enum AnimatorUpdateMode: i32 {
        Fixed = 1i32,
        Normal = 0i32,
        UnscaledTime = 2i32,
    }
}
