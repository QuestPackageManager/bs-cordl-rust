use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SpriteCharacter")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SpriteCharacter", feature = "TMPro+TMP_SpriteCharacter")]
    class TMP_SpriteCharacter: crate::TMPro::TMP_TextElement {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_u32_TMP_SpriteAsset_TMP_SpriteGlyph2(unicode: u32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, glyph: __il::Gc<crate::TMPro::TMP_SpriteGlyph>);
            ctor fn New_u32_TMP_SpriteGlyph1(unicode: u32, glyph: __il::Gc<crate::TMPro::TMP_SpriteGlyph>);
            ctor fn New_u32_u32_3(unicode: u32, glyphIndex: u32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_u32_TMP_SpriteAsset_TMP_SpriteGlyph2(unicode: u32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, glyph: __il::Gc<crate::TMPro::TMP_SpriteGlyph>) = ".ctor";
            inst fn _ctor_u32_TMP_SpriteGlyph1(unicode: u32, glyph: __il::Gc<crate::TMPro::TMP_SpriteGlyph>) = ".ctor";
            inst fn _ctor_u32_u32_3(unicode: u32, glyphIndex: u32) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
