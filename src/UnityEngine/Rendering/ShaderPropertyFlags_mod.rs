use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderPropertyFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderPropertyFlags")]
    enum ShaderPropertyFlags: i32 {
        Gamma = 32i32,
        HDR = 16i32,
        HideInInspector = 1i32,
        MainColor = 256i32,
        MainTexture = 128i32,
        NoScaleOffset = 4i32,
        NonModifiableTextureData = 64i32,
        None = 0i32,
        Normal = 8i32,
        PerRendererData = 2i32,
        Vector2 = 512i32,
        Vector3 = 1024i32,
    }
}
