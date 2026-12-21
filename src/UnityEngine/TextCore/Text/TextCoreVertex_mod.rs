use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextCoreVertex")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextCoreVertex", feature = "UnityEngine+TextCore+Text+TextCoreVertex")]
    struct TextCoreVertex {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub color: crate::UnityEngine::Color32,
            pub uv0: crate::UnityEngine::Vector2,
            pub uv2: crate::UnityEngine::Vector2,
        }
    }
}
