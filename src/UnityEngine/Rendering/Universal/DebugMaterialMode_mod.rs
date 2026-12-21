use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugMaterialMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugMaterialMode")]
    enum DebugMaterialMode: i32 {
        Albedo = 1i32,
        Alpha = 3i32,
        AmbientOcclusion = 5i32,
        Emission = 6i32,
        LightingComplexity = 9i32,
        Metallic = 10i32,
        None = 0i32,
        NormalTangentSpace = 8i32,
        NormalWorldSpace = 7i32,
        RenderingLayerMasks = 12i32,
        Smoothness = 4i32,
        Specular = 2i32,
        SpriteMask = 11i32,
    }
}
