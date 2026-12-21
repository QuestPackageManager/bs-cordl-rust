use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_GlyphValueRecord")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_GlyphValueRecord", feature = "TMPro+TMP_GlyphValueRecord")]
    struct TMP_GlyphValueRecord {
        fields {
            pub m_XPlacement: f32,
            pub m_YPlacement: f32,
            pub m_XAdvance: f32,
            pub m_YAdvance: f32,
        }
        methods {
            inst fn _ctor_GlyphValueRecord2(valueRecord: crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord) = ".ctor";
            inst fn _ctor_GlyphValueRecord_Legacy1(valueRecord: crate::TMPro::GlyphValueRecord_Legacy) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_0(xPlacement: f32, yPlacement: f32, xAdvance: f32, yAdvance: f32) = ".ctor";
            inst fn get_xAdvance() -> f32;
            inst fn get_xPlacement() -> f32;
            inst fn get_yAdvance() -> f32;
            inst fn get_yPlacement() -> f32;
            static fn op_Addition(a: crate::TMPro::TMP_GlyphValueRecord, b: crate::TMPro::TMP_GlyphValueRecord) -> crate::TMPro::TMP_GlyphValueRecord;
            inst fn set_xAdvance(value: f32);
            inst fn set_xPlacement(value: f32);
            inst fn set_yAdvance(value: f32);
            inst fn set_yPlacement(value: f32);
        }
    }
}
