use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+GlyphMetrics")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "GlyphMetrics", feature = "UnityEngine+TextCore+GlyphMetrics")]
    struct GlyphMetrics {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::TextCore::GlyphMetrics>,
        }
        fields {
            pub m_Width: f32,
            pub m_Height: f32,
            pub m_HorizontalBearingX: f32,
            pub m_HorizontalBearingY: f32,
            pub m_HorizontalAdvance: f32,
        }
        methods {
            inst fn Equals_GlyphMetrics1(other: crate::UnityEngine::TextCore::GlyphMetrics) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(width: f32, height: f32, bearingX: f32, bearingY: f32, advance: f32) = ".ctor";
            inst fn get_height() -> f32;
            inst fn get_horizontalAdvance() -> f32;
            inst fn get_horizontalBearingX() -> f32;
            inst fn get_horizontalBearingY() -> f32;
            inst fn get_width() -> f32;
        }
    }
}
