use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CursorLockMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "CursorLockMode")]
    enum CursorLockMode: i32 {
        Confined = 2i32,
        Locked = 1i32,
        None = 0i32,
    }
}
