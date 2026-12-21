use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoRenderMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoRenderMode")]
    enum VideoRenderMode: i32 {
        APIOnly = 4i32,
        CameraFarPlane = 0i32,
        CameraNearPlane = 1i32,
        MaterialOverride = 3i32,
        RenderTexture = 2i32,
    }
}
