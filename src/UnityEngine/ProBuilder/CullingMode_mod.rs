use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+CullingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "CullingMode")]
    enum CullingMode: i32 {
        Back = 1i32,
        Front = 2i32,
        FrontBack = 3i32,
        None = 0i32,
    }
}
