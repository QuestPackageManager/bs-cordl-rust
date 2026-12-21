use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_GlyphAdjustmentRecord")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_GlyphAdjustmentRecord", feature = "TMPro+TMP_GlyphAdjustmentRecord")]
    struct TMP_GlyphAdjustmentRecord {
        fields {
            pub m_GlyphIndex: u32,
            pub m_GlyphValueRecord: crate::TMPro::TMP_GlyphValueRecord,
        }
        methods {
            inst fn _ctor_GlyphAdjustmentRecord1(adjustmentRecord: crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord) = ".ctor";
            inst fn _ctor_u32_TMP_GlyphValueRecord0(glyphIndex: u32, glyphValueRecord: crate::TMPro::TMP_GlyphValueRecord) = ".ctor";
            inst fn get_glyphIndex() -> u32;
            inst fn get_glyphValueRecord() -> crate::TMPro::TMP_GlyphValueRecord;
            inst fn set_glyphIndex(value: u32);
            inst fn set_glyphValueRecord(value: crate::TMPro::TMP_GlyphValueRecord);
        }
    }
}
