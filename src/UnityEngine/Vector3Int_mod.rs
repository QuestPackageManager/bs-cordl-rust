use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Vector3Int")]
cordl_type! {
    #[il2cpp("UnityEngine", "Vector3Int", feature = "UnityEngine+Vector3Int")]
    struct Vector3Int {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Vector3Int>,
            crate::System::IFormattable,
        }
        fields {
            pub m_X: i32,
            pub m_Y: i32,
            pub m_Z: i32,
        }
        methods {
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Vector3Int>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector3Int1(other: crate::UnityEngine::Vector3Int) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Max(lhs: crate::UnityEngine::Vector3Int, rhs: crate::UnityEngine::Vector3Int) -> crate::UnityEngine::Vector3Int;
            static fn Min(lhs: crate::UnityEngine::Vector3Int, rhs: crate::UnityEngine::Vector3Int) -> crate::UnityEngine::Vector3Int;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(x: i32, y: i32, z: i32) = ".ctor";
            static fn get_one() -> crate::UnityEngine::Vector3Int;
            inst fn get_x() -> i32;
            inst fn get_y() -> i32;
            inst fn get_z() -> i32;
            static fn get_zero() -> crate::UnityEngine::Vector3Int;
            static fn op_Addition(a: crate::UnityEngine::Vector3Int, b: crate::UnityEngine::Vector3Int) -> crate::UnityEngine::Vector3Int;
            static fn op_Division(a: crate::UnityEngine::Vector3Int, b: i32) -> crate::UnityEngine::Vector3Int;
            static fn op_Equality(lhs: crate::UnityEngine::Vector3Int, rhs: crate::UnityEngine::Vector3Int) -> bool;
            static fn op_Implicit(v: crate::UnityEngine::Vector3Int) -> crate::UnityEngine::Vector3;
            static fn op_Multiply(a: crate::UnityEngine::Vector3Int, b: i32) -> crate::UnityEngine::Vector3Int;
            static fn op_Subtraction(a: crate::UnityEngine::Vector3Int, b: crate::UnityEngine::Vector3Int) -> crate::UnityEngine::Vector3Int;
            inst fn set_x(value: i32);
            inst fn set_y(value: i32);
            inst fn set_z(value: i32);
        }
    }
}
