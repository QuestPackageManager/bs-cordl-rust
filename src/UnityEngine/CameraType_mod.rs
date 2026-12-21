use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CameraType")]
cordl_type! {
    #[il2cpp("UnityEngine", "CameraType")]
    enum CameraType: i32 {
        Game = 1i32,
        Preview = 4i32,
        Reflection = 16i32,
        SceneView = 2i32,
        VR = 8i32,
    }
}
