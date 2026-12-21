use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXSpace")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXSpace")]
    enum VFXSpace: i32 {
        Local = 0i32,
        None = -1i32,
        World = 1i32,
    }
}
