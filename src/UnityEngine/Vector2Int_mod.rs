use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Vector2Int")]
cordl_type! {
    #[il2cpp("UnityEngine", "Vector2Int", feature = "UnityEngine+Vector2Int")]
    struct Vector2Int {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Vector2Int>,
            crate::System::IFormattable,
        }
        fields {
            pub m_X: i32,
            pub m_Y: i32,
        }
        methods {
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Vector2Int>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector2Int1(other: crate::UnityEngine::Vector2Int) -> bool = "Equals";
            static fn FloorToInt(v: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2Int;
            virtual(2) fn GetHashCode() -> i32;
            static fn Max(lhs: crate::UnityEngine::Vector2Int, rhs: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2Int;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(x: i32, y: i32) = ".ctor";
            inst fn get_magnitude() -> f32;
            static fn get_one() -> crate::UnityEngine::Vector2Int;
            inst fn get_x() -> i32;
            inst fn get_y() -> i32;
            static fn get_zero() -> crate::UnityEngine::Vector2Int;
            static fn op_Addition(a: crate::UnityEngine::Vector2Int, b: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2Int;
            static fn op_Division(a: crate::UnityEngine::Vector2Int, b: i32) -> crate::UnityEngine::Vector2Int;
            static fn op_Equality(lhs: crate::UnityEngine::Vector2Int, rhs: crate::UnityEngine::Vector2Int) -> bool;
            static fn op_Implicit(v: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2;
            static fn op_Inequality(lhs: crate::UnityEngine::Vector2Int, rhs: crate::UnityEngine::Vector2Int) -> bool;
            static fn op_Multiply(a: i32, b: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2Int;
            inst fn set_x(value: i32);
            inst fn set_y(value: i32);
        }
    }
}
