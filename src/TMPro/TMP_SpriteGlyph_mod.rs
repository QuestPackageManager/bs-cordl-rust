use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SpriteGlyph")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SpriteGlyph", feature = "TMPro+TMP_SpriteGlyph")]
    class TMP_SpriteGlyph: crate::UnityEngine::TextCore::Glyph {
        fields {
            pub sprite: __il::Gc<crate::UnityEngine::Sprite>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_u32_GlyphMetrics_GlyphRect_f32_i32_1(index: u32, metrics: crate::UnityEngine::TextCore::GlyphMetrics, glyphRect: crate::UnityEngine::TextCore::GlyphRect, scale: f32, atlasIndex: i32);
            ctor fn New_u32_GlyphMetrics_GlyphRect_f32_i32_Sprite2(index: u32, metrics: crate::UnityEngine::TextCore::GlyphMetrics, glyphRect: crate::UnityEngine::TextCore::GlyphRect, scale: f32, atlasIndex: i32, sprite: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_u32_GlyphMetrics_GlyphRect_f32_i32_1(index: u32, metrics: crate::UnityEngine::TextCore::GlyphMetrics, glyphRect: crate::UnityEngine::TextCore::GlyphRect, scale: f32, atlasIndex: i32) = ".ctor";
            inst fn _ctor_u32_GlyphMetrics_GlyphRect_f32_i32_Sprite2(index: u32, metrics: crate::UnityEngine::TextCore::GlyphMetrics, glyphRect: crate::UnityEngine::TextCore::GlyphRect, scale: f32, atlasIndex: i32, sprite: __il::Gc<crate::UnityEngine::Sprite>) = ".ctor";
        }
    }
}
