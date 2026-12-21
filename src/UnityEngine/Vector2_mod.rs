use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Vector2")]
cordl_type! {
    #[il2cpp("UnityEngine", "Vector2", feature = "UnityEngine+Vector2")]
    struct Vector2 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Vector2>,
            crate::System::IFormattable,
        }
        fields {
            pub x: f32,
            pub y: f32,
        }
        consts {
            kEpsilon: f32 = 0.00001f32;
            kEpsilonNormalSqrt: f32 = 0.000000000000001f32;
        }
        methods {
            static fn Angle_ByRef_ByRef1(from: __il::ByRef<crate::UnityEngine::Vector2>, to: __il::ByRef<crate::UnityEngine::Vector2>) -> f32 = "Angle";
            static fn Angle_Vector2_Vector2_0(from: crate::UnityEngine::Vector2, to: crate::UnityEngine::Vector2) -> f32 = "Angle";
            static fn ClampMagnitude(vector: crate::UnityEngine::Vector2, maxLength: f32) -> crate::UnityEngine::Vector2;
            static fn Distance(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> f32;
            static fn Dot_ByRef_ByRef1(lhs: __il::ByRef<crate::UnityEngine::Vector2>, rhs: __il::ByRef<crate::UnityEngine::Vector2>) -> f32 = "Dot";
            static fn Dot_Vector2_Vector2_0(lhs: crate::UnityEngine::Vector2, rhs: crate::UnityEngine::Vector2) -> f32 = "Dot";
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Vector2>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector2_1(other: crate::UnityEngine::Vector2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Lerp(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2, t: f32) -> crate::UnityEngine::Vector2;
            static fn LerpUnclamped(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2, t: f32) -> crate::UnityEngine::Vector2;
            static fn Max(lhs: crate::UnityEngine::Vector2, rhs: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn Min(lhs: crate::UnityEngine::Vector2, rhs: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn Normalize_1() = "Normalize";
            static fn Normalize_ByRef0(value: __il::ByRef<crate::UnityEngine::Vector2>) -> crate::UnityEngine::Vector2 = "Normalize";
            static fn Perpendicular(inDirection: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn Scale_Vector2_0(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "Scale";
            inst fn Scale_Vector2_1(scale: crate::UnityEngine::Vector2) = "Scale";
            static fn SignedAngle(from: crate::UnityEngine::Vector2, to: crate::UnityEngine::Vector2) -> f32;
            static fn SqrMagnitude(a: crate::UnityEngine::Vector2) -> f32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(x: f32, y: f32) = ".ctor";
            inst fn get_Item(index: i32) -> f32;
            static fn get_down() -> crate::UnityEngine::Vector2;
            static fn get_left() -> crate::UnityEngine::Vector2;
            inst fn get_magnitude() -> f32;
            static fn get_negativeInfinity() -> crate::UnityEngine::Vector2;
            inst fn get_normalized() -> crate::UnityEngine::Vector2;
            static fn get_one() -> crate::UnityEngine::Vector2;
            static fn get_right() -> crate::UnityEngine::Vector2;
            inst fn get_sqrMagnitude() -> f32;
            static fn get_up() -> crate::UnityEngine::Vector2;
            static fn get_zero() -> crate::UnityEngine::Vector2;
            static fn op_Addition(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn op_Division_Vector2_0(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "op_Division";
            static fn op_Division_f32_1(a: crate::UnityEngine::Vector2, d: f32) -> crate::UnityEngine::Vector2 = "op_Division";
            static fn op_Equality(lhs: crate::UnityEngine::Vector2, rhs: crate::UnityEngine::Vector2) -> bool;
            static fn op_Implicit_Vector2_1(v: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector3 = "op_Implicit";
            static fn op_Implicit_Vector3_0(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2 = "op_Implicit";
            static fn op_Inequality(lhs: crate::UnityEngine::Vector2, rhs: crate::UnityEngine::Vector2) -> bool;
            static fn op_Multiply_Vector2_Vector2_0(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "op_Multiply";
            static fn op_Multiply_Vector2_f32_1(a: crate::UnityEngine::Vector2, d: f32) -> crate::UnityEngine::Vector2 = "op_Multiply";
            static fn op_Multiply_f32_Vector2_2(d: f32, a: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "op_Multiply";
            static fn op_Subtraction(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn op_UnaryNegation(a: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn set_Item(index: i32, value: f32);
        }
    }
}
