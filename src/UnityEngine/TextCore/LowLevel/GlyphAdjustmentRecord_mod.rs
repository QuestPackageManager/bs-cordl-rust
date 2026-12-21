use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+GlyphAdjustmentRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "GlyphAdjustmentRecord", feature = "UnityEngine+TextCore+LowLevel+GlyphAdjustmentRecord")]
    struct GlyphAdjustmentRecord {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord>,
        }
        fields {
            pub m_GlyphIndex: u32,
            pub m_GlyphValueRecord: crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord,
        }
        methods {
            inst fn Equals_GlyphAdjustmentRecord1(other: crate::UnityEngine::TextCore::LowLevel::GlyphAdjustmentRecord) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(glyphIndex: u32, glyphValueRecord: crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord) = ".ctor";
            inst fn get_glyphIndex() -> u32;
            inst fn get_glyphValueRecord() -> crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord;
        }
    }
}
