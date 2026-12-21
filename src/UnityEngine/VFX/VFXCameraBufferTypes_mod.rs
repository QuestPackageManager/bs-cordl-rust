use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXCameraBufferTypes")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXCameraBufferTypes")]
    enum VFXCameraBufferTypes: i32 {
        Color = 2i32,
        Depth = 1i32,
        None = 0i32,
        Normal = 4i32,
    }
}
