use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+GlyphPairAdjustmentRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "GlyphPairAdjustmentRecord", feature = "UnityEngine+TextCore+LowLevel+GlyphPairAdjustmentRecord")]
    struct GlyphPairAdjustmentRecord {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>,
        }
        fields {
            pub m_FirstAdjustmentRecord: crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord,
            pub m_SecondAdjustmentRecord: crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord,
            pub m_FeatureLookupFlags: crate::UnityEngine::TextCore::LowLevel::FontFeatureLookupFlags,
        }
        methods {
            inst fn Equals_GlyphPairAdjustmentRecord1(other: crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(firstAdjustmentRecord: crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord, secondAdjustmentRecord: crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord) = ".ctor";
            inst fn get_featureLookupFlags() -> crate::UnityEngine::TextCore::LowLevel::FontFeatureLookupFlags;
            inst fn get_firstAdjustmentRecord() -> crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord;
            inst fn get_secondAdjustmentRecord() -> crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord;
            inst fn set_firstAdjustmentRecord(value: crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord);
        }
    }
}
