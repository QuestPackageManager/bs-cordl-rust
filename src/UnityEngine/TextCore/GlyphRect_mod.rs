use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+GlyphRect")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "GlyphRect", feature = "UnityEngine+TextCore+GlyphRect")]
    struct GlyphRect {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::TextCore::GlyphRect>,
        }
        fields {
            pub m_X: i32,
            pub m_Y: i32,
            pub m_Width: i32,
            pub m_Height: i32,
        }
        methods {
            inst fn Equals_GlyphRect1(other: crate::UnityEngine::TextCore::GlyphRect) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(x: i32, y: i32, width: i32, height: i32) = ".ctor";
            inst fn get_height() -> i32;
            inst fn get_width() -> i32;
            inst fn get_x() -> i32;
            inst fn get_y() -> i32;
            static fn get_zero() -> crate::UnityEngine::TextCore::GlyphRect;
        }
    }
}
