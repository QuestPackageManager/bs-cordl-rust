use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+GlyphValueRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "GlyphValueRecord", feature = "UnityEngine+TextCore+LowLevel+GlyphValueRecord")]
    struct GlyphValueRecord {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord>,
        }
        fields {
            pub m_XPlacement: f32,
            pub m_YPlacement: f32,
            pub m_XAdvance: f32,
            pub m_YAdvance: f32,
        }
        methods {
            inst fn Equals_GlyphValueRecord1(other: crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(xPlacement: f32, yPlacement: f32, xAdvance: f32, yAdvance: f32) = ".ctor";
            inst fn get_xAdvance() -> f32;
            inst fn get_xPlacement() -> f32;
            inst fn get_yAdvance() -> f32;
            inst fn get_yPlacement() -> f32;
            static fn op_Addition(a: crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord, b: crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord) -> crate::UnityEngine::TextCore::LowLevel::GlyphValueRecord;
            inst fn set_xAdvance(value: f32);
            inst fn set_xPlacement(value: f32);
            inst fn set_yPlacement(value: f32);
        }
    }
}
