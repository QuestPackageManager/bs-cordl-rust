use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimationCullingType")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationCullingType")]
    enum AnimationCullingType: i32 {
        AlwaysAnimate = 0i32,
        BasedOnClipBounds = 2i32,
        BasedOnRenderers = 1i32,
        BasedOnUserBounds = 3i32,
    }
}
