use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+Character")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "Character", feature = "UnityEngine+TextCore+Text+Character")]
    class Character: crate::UnityEngine::TextCore::Text::TextElement {
        methods {
            ctor fn New_0();
            ctor fn New_u32_FontAsset_Glyph1(unicode: u32, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>);
            ctor fn New_u32_u32_2(unicode: u32, glyphIndex: u32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_u32_FontAsset_Glyph1(unicode: u32, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>) = ".ctor";
            inst fn _ctor_u32_u32_2(unicode: u32, glyphIndex: u32) = ".ctor";
        }
    }
}
