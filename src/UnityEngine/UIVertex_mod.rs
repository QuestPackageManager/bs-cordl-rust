use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIVertex")]
cordl_type! {
    #[il2cpp("UnityEngine", "UIVertex", feature = "UnityEngine+UIVertex")]
    struct UIVertex {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub normal: crate::UnityEngine::Vector3,
            pub tangent: crate::UnityEngine::Vector4,
            pub color: crate::UnityEngine::Color32,
            pub uv0: crate::UnityEngine::Vector4,
            pub uv1: crate::UnityEngine::Vector4,
            pub uv2: crate::UnityEngine::Vector4,
            pub uv3: crate::UnityEngine::Vector4,
        }
    }
}
