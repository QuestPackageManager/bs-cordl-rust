use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextVertex")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextVertex", feature = "UnityEngine+TextCore+Text+TextVertex")]
    struct TextVertex {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub uv: crate::UnityEngine::Vector4,
            pub uv2: crate::UnityEngine::Vector2,
            pub color: crate::UnityEngine::Color32,
        }
    }
}
