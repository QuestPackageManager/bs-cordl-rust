use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VectorImageVertex")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VectorImageVertex", feature = "UnityEngine+UIElements+VectorImageVertex")]
    struct VectorImageVertex {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub tint: crate::UnityEngine::Color32,
            pub uv: crate::UnityEngine::Vector2,
            pub settingIndex: u32,
            pub flags: crate::UnityEngine::Color32,
            pub circle: crate::UnityEngine::Vector4,
        }
    }
}
