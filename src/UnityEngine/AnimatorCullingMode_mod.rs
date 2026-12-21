use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimatorCullingMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorCullingMode")]
    enum AnimatorCullingMode: i32 {
        AlwaysAnimate = 0i32,
        CullCompletely = 2i32,
        CullUpdateTransforms = 1i32,
    }
}
