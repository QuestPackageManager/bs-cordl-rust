use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UICharInfo")]
cordl_type! {
    #[il2cpp("UnityEngine", "UICharInfo", feature = "UnityEngine+UICharInfo")]
    struct UICharInfo {
        fields {
            pub cursorPos: crate::UnityEngine::Vector2,
            pub charWidth: f32,
        }
    }
}
