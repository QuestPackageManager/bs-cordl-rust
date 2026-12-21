use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+CopyDepthMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "CopyDepthMode")]
    enum CopyDepthMode: i32 {
        AfterOpaques = 0i32,
        AfterTransparents = 1i32,
        ForcePrepass = 2i32,
    }
}
