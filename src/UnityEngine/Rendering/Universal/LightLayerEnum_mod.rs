use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightLayerEnum")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightLayerEnum")]
    enum LightLayerEnum: i32 {
        Everything = 255i32,
        LightLayer1 = 2i32,
        LightLayer2 = 4i32,
        LightLayer3 = 8i32,
        LightLayer4 = 16i32,
        LightLayer5 = 32i32,
        LightLayer6 = 64i32,
        LightLayer7 = 128i32,
        LightLayerDefault = 1i32,
        Nothing = 0i32,
    }
}
