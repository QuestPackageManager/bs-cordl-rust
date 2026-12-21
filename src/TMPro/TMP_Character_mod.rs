use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Character")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Character", feature = "TMPro+TMP_Character")]
    class TMP_Character: crate::TMPro::TMP_TextElement {
        methods {
            ctor fn New_0();
            ctor fn New_u32_Glyph1(unicode: u32, glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>);
            ctor fn New_u32_TMP_FontAsset_Glyph2(unicode: u32, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>);
            ctor fn New_u32_u32_3(unicode: u32, glyphIndex: u32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_u32_Glyph1(unicode: u32, glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>) = ".ctor";
            inst fn _ctor_u32_TMP_FontAsset_Glyph2(unicode: u32, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>) = ".ctor";
            inst fn _ctor_u32_u32_3(unicode: u32, glyphIndex: u32) = ".ctor";
        }
    }
}
