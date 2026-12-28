use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CameraClearFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "CameraClearFlags")]
    enum CameraClearFlags: i32 {
        Skybox = 1i32,
        Color = 2i32,
        Depth = 3i32,
        Nothing = 4i32,
        ;
        SolidColor = Color,
    }
}
