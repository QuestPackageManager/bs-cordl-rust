use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Vector4")]
cordl_type! {
    #[il2cpp("UnityEngine", "Vector4", feature = "UnityEngine+Vector4")]
    struct Vector4 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Vector4>,
            crate::System::IFormattable,
        }
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
            pub w: f32,
        }
        consts {
            kEpsilon: f32 = 0.00001f32;
        }
        methods {
            static fn Dot_ByRef_ByRef1(a: __il::ByRef<crate::UnityEngine::Vector4>, b: __il::ByRef<crate::UnityEngine::Vector4>) -> f32 = "Dot";
            static fn Dot_Vector4_Vector4_0(a: crate::UnityEngine::Vector4, b: crate::UnityEngine::Vector4) -> f32 = "Dot";
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Vector4>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector4_1(other: crate::UnityEngine::Vector4) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Lerp(a: crate::UnityEngine::Vector4, b: crate::UnityEngine::Vector4, t: f32) -> crate::UnityEngine::Vector4;
            static fn Magnitude(a: __il::ByRef<crate::UnityEngine::Vector4>) -> f32;
            inst fn Normalize_1() = "Normalize";
            static fn Normalize_ByRef0(a: __il::ByRef<crate::UnityEngine::Vector4>) -> crate::UnityEngine::Vector4 = "Normalize";
            inst fn Scale(scale: crate::UnityEngine::Vector4);
            inst fn Set(newX: f32, newY: f32, newZ: f32, newW: f32);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_f32_1(x: f32, y: f32, z: f32) = ".ctor";
            inst fn _ctor_f32_f32_0(x: f32, y: f32, z: f32, w: f32) = ".ctor";
            inst fn _ctor_f32_f32_2(x: f32, y: f32) = ".ctor";
            inst fn get_Item(index: i32) -> f32;
            inst fn get_magnitude() -> f32;
            inst fn get_normalized() -> crate::UnityEngine::Vector4;
            static fn get_one() -> crate::UnityEngine::Vector4;
            inst fn get_sqrMagnitude() -> f32;
            static fn get_zero() -> crate::UnityEngine::Vector4;
            static fn op_Addition(a: crate::UnityEngine::Vector4, b: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4;
            static fn op_Division(a: crate::UnityEngine::Vector4, d: f32) -> crate::UnityEngine::Vector4;
            static fn op_Equality(lhs: crate::UnityEngine::Vector4, rhs: crate::UnityEngine::Vector4) -> bool;
            static fn op_Implicit_Vector2_2(v: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector4 = "op_Implicit";
            static fn op_Implicit_Vector3_0(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector4 = "op_Implicit";
            static fn op_Implicit_Vector4_1(v: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector3 = "op_Implicit";
            static fn op_Implicit_Vector4_3(v: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector2 = "op_Implicit";
            static fn op_Inequality(lhs: crate::UnityEngine::Vector4, rhs: crate::UnityEngine::Vector4) -> bool;
            static fn op_Multiply_Vector4_f32_0(a: crate::UnityEngine::Vector4, d: f32) -> crate::UnityEngine::Vector4 = "op_Multiply";
            static fn op_Multiply_f32_Vector4_1(d: f32, a: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4 = "op_Multiply";
            static fn op_Subtraction(a: crate::UnityEngine::Vector4, b: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4;
            static fn op_UnaryNegation(a: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4;
            inst fn set_Item(index: i32, value: f32);
        }
    }
}
