use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightRenderingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightRenderingMode")]
    enum LightRenderingMode: i32 {
        Disabled = 0i32,
        PerPixel = 1i32,
        PerVertex = 2i32,
    }
}
