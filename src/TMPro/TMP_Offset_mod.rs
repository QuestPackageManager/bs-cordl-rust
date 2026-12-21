use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Offset")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Offset", feature = "TMPro+TMP_Offset")]
    struct TMP_Offset {
        fields {
            pub m_Left: f32,
            pub m_Right: f32,
            pub m_Top: f32,
            pub m_Bottom: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TMP_Offset1(other: crate::TMPro::TMP_Offset) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_f32_f32_0(left: f32, right: f32, top: f32, bottom: f32) = ".ctor";
            inst fn _ctor_f32_f32_1(horizontal: f32, vertical: f32) = ".ctor";
            inst fn get_bottom() -> f32;
            inst fn get_horizontal() -> f32;
            inst fn get_left() -> f32;
            inst fn get_right() -> f32;
            inst fn get_top() -> f32;
            inst fn get_vertical() -> f32;
            static fn get_zero() -> crate::TMPro::TMP_Offset;
            static fn op_Equality(lhs: crate::TMPro::TMP_Offset, rhs: crate::TMPro::TMP_Offset) -> bool;
            static fn op_Inequality(lhs: crate::TMPro::TMP_Offset, rhs: crate::TMPro::TMP_Offset) -> bool;
            static fn op_Multiply(a: crate::TMPro::TMP_Offset, b: f32) -> crate::TMPro::TMP_Offset;
            inst fn set_bottom(value: f32);
            inst fn set_horizontal(value: f32);
            inst fn set_left(value: f32);
            inst fn set_right(value: f32);
            inst fn set_top(value: f32);
            inst fn set_vertical(value: f32);
        }
    }
}
