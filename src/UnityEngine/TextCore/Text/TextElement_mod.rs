use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextElement")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextElement", feature = "UnityEngine+TextCore+Text+TextElement")]
    class TextElement: __il::Il2CppObject, contract = TextElement_Methods {
        fields {
            pub m_ElementType: crate::UnityEngine::TextCore::Text::TextElementType,
            pub m_Unicode: u32,
            pub m_TextAsset: __il::Gc<crate::UnityEngine::TextCore::Text::TextAsset>,
            pub m_Glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>,
            pub m_GlyphIndex: u32,
            pub m_Scale: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_elementType() -> crate::UnityEngine::TextCore::Text::TextElementType;
            inst fn get_glyph() -> __il::Gc<crate::UnityEngine::TextCore::Glyph>;
            inst fn get_glyphIndex() -> u32;
            inst fn get_scale() -> f32;
            inst fn get_textAsset() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextAsset>;
            inst fn get_unicode() -> u32;
            inst fn set_glyph(value: __il::Gc<crate::UnityEngine::TextCore::Glyph>);
            inst fn set_glyphIndex(value: u32);
            inst fn set_scale(value: f32);
            inst fn set_textAsset(value: __il::Gc<crate::UnityEngine::TextCore::Text::TextAsset>);
            inst fn set_unicode(value: u32);
        }
    }
}
