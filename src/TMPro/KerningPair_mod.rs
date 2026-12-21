use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+KerningPair")]
cordl_type! {
    #[il2cpp("TMPro", "KerningPair", feature = "TMPro+KerningPair")]
    class KerningPair: __il::Il2CppObject {
        fields {
            pub m_FirstGlyph: u32,
            pub m_FirstGlyphAdjustments: crate::TMPro::GlyphValueRecord_Legacy,
            pub m_SecondGlyph: u32,
            pub m_SecondGlyphAdjustments: crate::TMPro::GlyphValueRecord_Legacy,
            pub xOffset: f32,
            pub m_IgnoreSpacingAdjustments: bool,
        }
        methods {
            inst fn ConvertLegacyKerningData();
            ctor fn New_0();
            ctor fn New_u32_GlyphValueRecord_Legacy_u32_GlyphValueRecord_Legacy2(firstGlyph: u32, firstGlyphAdjustments: crate::TMPro::GlyphValueRecord_Legacy, secondGlyph: u32, secondGlyphAdjustments: crate::TMPro::GlyphValueRecord_Legacy);
            ctor fn New_u32_u32_f32_1(left: u32, right: u32, offset: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_u32_GlyphValueRecord_Legacy_u32_GlyphValueRecord_Legacy2(firstGlyph: u32, firstGlyphAdjustments: crate::TMPro::GlyphValueRecord_Legacy, secondGlyph: u32, secondGlyphAdjustments: crate::TMPro::GlyphValueRecord_Legacy) = ".ctor";
            inst fn _ctor_u32_u32_f32_1(left: u32, right: u32, offset: f32) = ".ctor";
            inst fn get_firstGlyph() -> u32;
            inst fn get_firstGlyphAdjustments() -> crate::TMPro::GlyphValueRecord_Legacy;
            inst fn get_ignoreSpacingAdjustments() -> bool;
            inst fn get_secondGlyph() -> u32;
            inst fn get_secondGlyphAdjustments() -> crate::TMPro::GlyphValueRecord_Legacy;
            inst fn set_firstGlyph(value: u32);
            inst fn set_secondGlyph(value: u32);
        }
    }
}
