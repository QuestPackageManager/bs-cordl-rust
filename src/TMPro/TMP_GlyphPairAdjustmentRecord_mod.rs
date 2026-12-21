use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_GlyphPairAdjustmentRecord")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_GlyphPairAdjustmentRecord", feature = "TMPro+TMP_GlyphPairAdjustmentRecord")]
    class TMP_GlyphPairAdjustmentRecord: __il::Il2CppObject {
        fields {
            pub m_FirstAdjustmentRecord: crate::TMPro::TMP_GlyphAdjustmentRecord,
            pub m_SecondAdjustmentRecord: crate::TMPro::TMP_GlyphAdjustmentRecord,
            pub m_FeatureLookupFlags: crate::TMPro::FontFeatureLookupFlags,
        }
        methods {
            ctor fn New_GlyphPairAdjustmentRecord1(glyphPairAdjustmentRecord: crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord);
            ctor fn New_TMP_GlyphAdjustmentRecord_TMP_GlyphAdjustmentRecord0(firstAdjustmentRecord: crate::TMPro::TMP_GlyphAdjustmentRecord, secondAdjustmentRecord: crate::TMPro::TMP_GlyphAdjustmentRecord);
            inst fn _ctor_GlyphPairAdjustmentRecord1(glyphPairAdjustmentRecord: crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord) = ".ctor";
            inst fn _ctor_TMP_GlyphAdjustmentRecord_TMP_GlyphAdjustmentRecord0(firstAdjustmentRecord: crate::TMPro::TMP_GlyphAdjustmentRecord, secondAdjustmentRecord: crate::TMPro::TMP_GlyphAdjustmentRecord) = ".ctor";
            inst fn get_featureLookupFlags() -> crate::TMPro::FontFeatureLookupFlags;
            inst fn get_firstAdjustmentRecord() -> crate::TMPro::TMP_GlyphAdjustmentRecord;
            inst fn get_secondAdjustmentRecord() -> crate::TMPro::TMP_GlyphAdjustmentRecord;
            inst fn set_featureLookupFlags(value: crate::TMPro::FontFeatureLookupFlags);
            inst fn set_firstAdjustmentRecord(value: crate::TMPro::TMP_GlyphAdjustmentRecord);
            inst fn set_secondAdjustmentRecord(value: crate::TMPro::TMP_GlyphAdjustmentRecord);
        }
    }
}
