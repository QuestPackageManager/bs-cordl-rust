use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Vertex")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Vertex", feature = "TMPro+TMP_Vertex")]
    struct TMP_Vertex {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub uv: crate::UnityEngine::Vector4,
            pub uv2: crate::UnityEngine::Vector2,
            pub color: crate::UnityEngine::Color32,
        }
        methods {
            static fn get_zero() -> crate::TMPro::TMP_Vertex;
        }
    }
}
