use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontStyles")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FontStyles")]
    enum FontStyles: i32 {
        Normal = 0i32,
        Bold = 1i32,
        Italic = 2i32,
        Underline = 4i32,
        LowerCase = 8i32,
        UpperCase = 16i32,
        SmallCaps = 32i32,
        Strikethrough = 64i32,
        Superscript = 128i32,
        Subscript = 256i32,
        Highlight = 512i32,
    }
}
