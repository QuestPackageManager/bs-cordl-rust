use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+GlyphPairKey")]
cordl_type! {
    #[il2cpp("TMPro", "GlyphPairKey", feature = "TMPro+GlyphPairKey")]
    struct GlyphPairKey {
        fields {
            pub firstGlyphIndex: u32,
            pub secondGlyphIndex: u32,
            pub key: u32,
        }
        methods {
            inst fn _ctor_TMP_GlyphPairAdjustmentRecord1(record: __il::Gc<crate::TMPro::TMP_GlyphPairAdjustmentRecord>) = ".ctor";
            inst fn _ctor_u32_u32_0(firstGlyphIndex: u32, secondGlyphIndex: u32) = ".ctor";
        }
    }
}
