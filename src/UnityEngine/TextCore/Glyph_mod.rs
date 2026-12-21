use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Glyph")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "Glyph", feature = "UnityEngine+TextCore+Glyph")]
    class Glyph: __il::Il2CppObject {
        fields {
            pub m_Index: u32,
            pub m_Metrics: crate::UnityEngine::TextCore::GlyphMetrics,
            pub m_GlyphRect: crate::UnityEngine::TextCore::GlyphRect,
            pub m_Scale: f32,
            pub m_AtlasIndex: i32,
            pub m_ClassDefinitionType: crate::UnityEngine::TextCore::GlyphClassDefinitionType,
        }
        methods {
            ctor fn New_0();
            ctor fn New_GlyphMarshallingStruct1(glyphStruct: crate::UnityEngine::TextCore::LowLevel::GlyphMarshallingStruct);
            ctor fn New_u32_GlyphMetrics_GlyphRect_f32_i32_2(index: u32, metrics: crate::UnityEngine::TextCore::GlyphMetrics, glyphRect: crate::UnityEngine::TextCore::GlyphRect, scale: f32, atlasIndex: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_GlyphMarshallingStruct1(glyphStruct: crate::UnityEngine::TextCore::LowLevel::GlyphMarshallingStruct) = ".ctor";
            inst fn _ctor_u32_GlyphMetrics_GlyphRect_f32_i32_2(index: u32, metrics: crate::UnityEngine::TextCore::GlyphMetrics, glyphRect: crate::UnityEngine::TextCore::GlyphRect, scale: f32, atlasIndex: i32) = ".ctor";
            inst fn get_atlasIndex() -> i32;
            inst fn get_glyphRect() -> crate::UnityEngine::TextCore::GlyphRect;
            inst fn get_index() -> u32;
            inst fn get_metrics() -> crate::UnityEngine::TextCore::GlyphMetrics;
            inst fn get_scale() -> f32;
            inst fn set_atlasIndex(value: i32);
            inst fn set_glyphRect(value: crate::UnityEngine::TextCore::GlyphRect);
            inst fn set_index(value: u32);
            inst fn set_metrics(value: crate::UnityEngine::TextCore::GlyphMetrics);
            inst fn set_scale(value: f32);
        }
    }
}
