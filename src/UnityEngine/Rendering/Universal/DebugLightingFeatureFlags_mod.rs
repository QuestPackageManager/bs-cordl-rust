use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugLightingFeatureFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugLightingFeatureFlags")]
    enum DebugLightingFeatureFlags: i32 {
        AdditionalLights = 4i32,
        AmbientOcclusion = 32i32,
        Emission = 16i32,
        GlobalIllumination = 1i32,
        MainLight = 2i32,
        None = 0i32,
        VertexLighting = 8i32,
    }
}
