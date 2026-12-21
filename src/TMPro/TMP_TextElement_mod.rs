use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_TextElement")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_TextElement", feature = "TMPro+TMP_TextElement")]
    class TMP_TextElement: __il::Il2CppObject {
        fields {
            pub m_ElementType: crate::TMPro::TextElementType,
            pub m_Unicode: u32,
            pub m_TextAsset: __il::Gc<crate::TMPro::TMP_Asset>,
            pub m_Glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>,
            pub m_GlyphIndex: u32,
            pub m_Scale: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_elementType() -> crate::TMPro::TextElementType;
            inst fn get_glyph() -> __il::Gc<crate::UnityEngine::TextCore::Glyph>;
            inst fn get_glyphIndex() -> u32;
            inst fn get_scale() -> f32;
            inst fn get_textAsset() -> __il::Gc<crate::TMPro::TMP_Asset>;
            inst fn get_unicode() -> u32;
            inst fn set_glyph(value: __il::Gc<crate::UnityEngine::TextCore::Glyph>);
            inst fn set_glyphIndex(value: u32);
            inst fn set_scale(value: f32);
            inst fn set_textAsset(value: __il::Gc<crate::TMPro::TMP_Asset>);
            inst fn set_unicode(value: u32);
        }
    }
}
