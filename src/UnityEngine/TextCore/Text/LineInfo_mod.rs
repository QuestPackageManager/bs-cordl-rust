use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+LineInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "LineInfo", feature = "UnityEngine+TextCore+Text+LineInfo")]
    struct LineInfo {
        fields {
            pub controlCharacterCount: i32,
            pub characterCount: i32,
            pub visibleCharacterCount: i32,
            pub visibleSpaceCount: i32,
            pub spaceCount: i32,
            pub wordCount: i32,
            pub firstCharacterIndex: i32,
            pub firstVisibleCharacterIndex: i32,
            pub lastCharacterIndex: i32,
            pub lastVisibleCharacterIndex: i32,
            pub length: f32,
            pub lineHeight: f32,
            pub ascender: f32,
            pub baseline: f32,
            pub descender: f32,
            pub maxAdvance: f32,
            pub width: f32,
            pub marginLeft: f32,
            pub marginRight: f32,
            pub alignment: crate::UnityEngine::TextCore::Text::TextAlignment,
            pub lineExtents: crate::UnityEngine::TextCore::Text::Extents,
        }
    }
}
