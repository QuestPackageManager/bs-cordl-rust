use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RectInt")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectInt", feature = "UnityEngine+RectInt")]
    struct RectInt {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::RectInt>,
            crate::System::IFormattable,
        }
        fields {
            pub m_XMin: i32,
            pub m_YMin: i32,
            pub m_Width: i32,
            pub m_Height: i32,
        }
        methods {
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::RectInt>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RectInt1(other: crate::UnityEngine::RectInt) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Overlaps(other: crate::UnityEngine::RectInt) -> bool;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(xMin: i32, yMin: i32, width: i32, height: i32) = ".ctor";
            inst fn get_height() -> i32;
            inst fn get_width() -> i32;
            inst fn get_x() -> i32;
            inst fn get_xMax() -> i32;
            inst fn get_xMin() -> i32;
            inst fn get_y() -> i32;
            inst fn get_yMax() -> i32;
            inst fn get_yMin() -> i32;
            static fn get_zero() -> crate::UnityEngine::RectInt;
            static fn op_Equality(lhs: crate::UnityEngine::RectInt, rhs: crate::UnityEngine::RectInt) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::RectInt, rhs: crate::UnityEngine::RectInt) -> bool;
            inst fn set_height(value: i32);
            inst fn set_width(value: i32);
            inst fn set_x(value: i32);
            inst fn set_y(value: i32);
        }
    }
}
