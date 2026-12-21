use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontStyleStack")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FontStyleStack", feature = "UnityEngine+TextCore+Text+FontStyleStack")]
    struct FontStyleStack {
        fields {
            pub bold: u8,
            pub italic: u8,
            pub underline: u8,
            pub strikethrough: u8,
            pub highlight: u8,
            pub superscript: u8,
            pub subscript: u8,
            pub uppercase: u8,
            pub lowercase: u8,
            pub smallcaps: u8,
        }
        methods {
            inst fn Add(style: crate::UnityEngine::TextCore::Text::FontStyles) -> u8;
            inst fn Clear();
            inst fn Remove(style: crate::UnityEngine::TextCore::Text::FontStyles) -> u8;
        }
    }
}
