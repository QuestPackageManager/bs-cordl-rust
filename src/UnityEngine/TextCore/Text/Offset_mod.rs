use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+Offset")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "Offset", feature = "UnityEngine+TextCore+Text+Offset")]
    struct Offset {
        fields {
            pub m_Left: f32,
            pub m_Right: f32,
            pub m_Top: f32,
            pub m_Bottom: f32,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(left: f32, right: f32, top: f32, bottom: f32) = ".ctor";
            inst fn get_bottom() -> f32;
            inst fn get_left() -> f32;
            inst fn get_right() -> f32;
            inst fn get_top() -> f32;
            static fn get_zero() -> crate::UnityEngine::TextCore::Text::Offset;
            static fn op_Equality(lhs: crate::UnityEngine::TextCore::Text::Offset, rhs: crate::UnityEngine::TextCore::Text::Offset) -> bool;
            static fn op_Multiply(a: crate::UnityEngine::TextCore::Text::Offset, b: f32) -> crate::UnityEngine::TextCore::Text::Offset;
        }
    }
}
