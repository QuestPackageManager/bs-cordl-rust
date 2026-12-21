use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Vector3")]
cordl_type! {
    #[il2cpp("UnityEngine", "Vector3", feature = "UnityEngine+Vector3")]
    struct Vector3 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Vector3>,
            crate::System::IFormattable,
        }
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
        }
        consts {
            kEpsilon: f32 = 0.00001f32;
            kEpsilonNormalSqrt: f32 = 0.000000000000001f32;
        }
        methods {
            static fn Angle(from: crate::UnityEngine::Vector3, to: crate::UnityEngine::Vector3) -> f32;
            static fn Cross(lhs: crate::UnityEngine::Vector3, rhs: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn Distance(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3) -> f32;
            static fn Dot(lhs: crate::UnityEngine::Vector3, rhs: crate::UnityEngine::Vector3) -> f32;
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector3_1(other: crate::UnityEngine::Vector3) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Lerp(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, t: f32) -> crate::UnityEngine::Vector3;
            static fn LerpUnclamped(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, t: f32) -> crate::UnityEngine::Vector3;
            static fn Magnitude(vector: crate::UnityEngine::Vector3) -> f32;
            static fn Max(lhs: crate::UnityEngine::Vector3, rhs: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn Min(lhs: crate::UnityEngine::Vector3, rhs: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn Normalize_1() = "Normalize";
            static fn Normalize_Vector3_0(value: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "Normalize";
            static fn OrthoNormalize(normal: __il::ByRefMut<crate::UnityEngine::Vector3>, tangent: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn OrthoNormalize2(a: __il::ByRefMut<crate::UnityEngine::Vector3>, b: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn Project(vector: crate::UnityEngine::Vector3, onNormal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn ProjectOnPlane(vector: crate::UnityEngine::Vector3, planeNormal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn Reflect(inDirection: crate::UnityEngine::Vector3, inNormal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn Scale_Vector3_0(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "Scale";
            inst fn Scale_Vector3_1(scale: crate::UnityEngine::Vector3) = "Scale";
            static fn SignedAngle(from: crate::UnityEngine::Vector3, to: crate::UnityEngine::Vector3, axis: crate::UnityEngine::Vector3) -> f32;
            static fn SqrMagnitude(vector: crate::UnityEngine::Vector3) -> f32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_f32_0(x: f32, y: f32, z: f32) = ".ctor";
            inst fn _ctor_f32_f32_1(x: f32, y: f32) = ".ctor";
            inst fn get_Item(index: i32) -> f32;
            static fn get_back() -> crate::UnityEngine::Vector3;
            static fn get_down() -> crate::UnityEngine::Vector3;
            static fn get_forward() -> crate::UnityEngine::Vector3;
            static fn get_left() -> crate::UnityEngine::Vector3;
            inst fn get_magnitude() -> f32;
            inst fn get_normalized() -> crate::UnityEngine::Vector3;
            static fn get_one() -> crate::UnityEngine::Vector3;
            static fn get_positiveInfinity() -> crate::UnityEngine::Vector3;
            static fn get_right() -> crate::UnityEngine::Vector3;
            inst fn get_sqrMagnitude() -> f32;
            static fn get_up() -> crate::UnityEngine::Vector3;
            static fn get_zero() -> crate::UnityEngine::Vector3;
            static fn op_Addition(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn op_Division(a: crate::UnityEngine::Vector3, d: f32) -> crate::UnityEngine::Vector3;
            static fn op_Equality(lhs: crate::UnityEngine::Vector3, rhs: crate::UnityEngine::Vector3) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::Vector3, rhs: crate::UnityEngine::Vector3) -> bool;
            static fn op_Multiply_Vector3_f32_0(a: crate::UnityEngine::Vector3, d: f32) -> crate::UnityEngine::Vector3 = "op_Multiply";
            static fn op_Multiply_f32_Vector3_1(d: f32, a: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "op_Multiply";
            static fn op_Subtraction(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn op_UnaryNegation(a: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn set_Item(index: i32, value: f32);
        }
    }
}
