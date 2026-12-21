use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+DepthTextureMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "DepthTextureMode")]
    enum DepthTextureMode: i32 {
        Depth = 1i32,
        DepthNormals = 2i32,
        MotionVectors = 4i32,
        None = 0i32,
    }
}
