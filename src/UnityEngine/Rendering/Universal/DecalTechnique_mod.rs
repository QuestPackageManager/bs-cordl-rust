use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalTechnique")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalTechnique")]
    enum DecalTechnique: i32 {
        DBuffer = 1i32,
        GBuffer = 3i32,
        Invalid = 0i32,
        ScreenSpace = 2i32,
    }
}
