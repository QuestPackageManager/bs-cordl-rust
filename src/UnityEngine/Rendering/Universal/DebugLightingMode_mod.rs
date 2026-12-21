use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugLightingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugLightingMode")]
    enum DebugLightingMode: i32 {
        GlobalIllumination = 6i32,
        LightingWithNormalMaps = 3i32,
        LightingWithoutNormalMaps = 2i32,
        None = 0i32,
        Reflections = 4i32,
        ReflectionsWithSmoothness = 5i32,
        ShadowCascades = 1i32,
    }
}
