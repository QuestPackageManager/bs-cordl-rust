use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CharacterInfo")]
cordl_type! {
    #[il2cpp("UnityEngine", "CharacterInfo", feature = "UnityEngine+CharacterInfo")]
    struct CharacterInfo {
        fields {
            pub index: i32,
            pub uv: crate::UnityEngine::Rect,
            pub vert: crate::UnityEngine::Rect,
            pub width: f32,
            pub _cordl_size: i32,
            pub style: crate::UnityEngine::FontStyle,
            pub flipped: bool,
        }
    }
}
