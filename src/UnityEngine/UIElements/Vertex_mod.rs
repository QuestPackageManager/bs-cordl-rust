use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vertex")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vertex", feature = "UnityEngine+UIElements+Vertex")]
    struct Vertex {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub tint: crate::UnityEngine::Color32,
            pub uv: crate::UnityEngine::Vector2,
            pub layoutUV: crate::UnityEngine::Vector2,
            pub xformClipPages: crate::UnityEngine::Color32,
            pub ids: crate::UnityEngine::Color32,
            pub flags: crate::UnityEngine::Color32,
            pub opacityColorPages: crate::UnityEngine::Color32,
            pub settingIndex: crate::UnityEngine::Color32,
            pub circle: crate::UnityEngine::Vector4,
            pub textureId: f32,
        }
    }
}
