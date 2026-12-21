use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Quaternion")]
cordl_type! {
    #[il2cpp("UnityEngine", "Quaternion", feature = "UnityEngine+Quaternion")]
    struct Quaternion {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Quaternion>,
            crate::System::IFormattable,
        }
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
            pub w: f32,
        }
        consts {
            kEpsilon: f32 = 0.000001f32;
        }
        methods {
            static fn Angle(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>) -> f32;
            static fn AngleAxis(angle: f32, axis: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            static fn Dot(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>) -> f32;
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Quaternion>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Quaternion1(other: crate::UnityEngine::Quaternion) -> bool = "Equals";
            static fn Euler_Vector3_1(euler: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion = "Euler";
            static fn Euler_f32_f32_f32_0(x: f32, y: f32, z: f32) -> crate::UnityEngine::Quaternion = "Euler";
            static fn FromToRotation(fromDirection: crate::UnityEngine::Vector3, toDirection: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            virtual(2) fn GetHashCode() -> i32;
            static fn Internal_AngleAxis(angle: f32, axis: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Quaternion;
            static fn Internal_AngleAxis_Injected(angle: f32, axis: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_FromEulerRad(euler: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Quaternion;
            static fn Internal_FromEulerRad_Injected(euler: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_FromToRotation(fromDirection: __il::ByRef<crate::UnityEngine::Vector3>, toDirection: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Quaternion;
            static fn Internal_FromToRotation_Injected(fromDirection: __il::ByRef<crate::UnityEngine::Vector3>, toDirection: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_Inverse(rotation: __il::ByRef<crate::UnityEngine::Quaternion>) -> crate::UnityEngine::Quaternion;
            static fn Internal_Inverse_Injected(rotation: __il::ByRef<crate::UnityEngine::Quaternion>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_Lerp(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>, t: f32) -> crate::UnityEngine::Quaternion;
            static fn Internal_Lerp_Injected(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>, t: f32, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_LookRotation(forward: __il::ByRef<crate::UnityEngine::Vector3>, upwards: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Quaternion;
            static fn Internal_LookRotation_Injected(forward: __il::ByRef<crate::UnityEngine::Vector3>, upwards: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_MakePositive(euler: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn Internal_Slerp(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>, t: f32) -> crate::UnityEngine::Quaternion;
            static fn Internal_SlerpUnclamped(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>, t: f32) -> crate::UnityEngine::Quaternion;
            static fn Internal_SlerpUnclamped_Injected(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>, t: f32, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_Slerp_Injected(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>, t: f32, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn Internal_ToAxisAngleRad(q: __il::ByRef<crate::UnityEngine::Quaternion>, axis: __il::ByRefMut<crate::UnityEngine::Vector3>, angle: __il::ByRefMut<f32>);
            static fn Internal_ToEulerRad(rotation: __il::ByRef<crate::UnityEngine::Quaternion>) -> crate::UnityEngine::Vector3;
            static fn Internal_ToEulerRad_Injected(rotation: __il::ByRef<crate::UnityEngine::Quaternion>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn Inverse(rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
            static fn IsEqualUsingDot(dot: f32) -> bool;
            static fn Lerp(a: crate::UnityEngine::Quaternion, b: crate::UnityEngine::Quaternion, t: f32) -> crate::UnityEngine::Quaternion;
            static fn LookRotation_ByRef_ByRef1(forward: __il::ByRef<crate::UnityEngine::Vector3>, upwards: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Quaternion = "LookRotation";
            static fn LookRotation_Vector3_2(forward: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion = "LookRotation";
            static fn LookRotation_Vector3_Vector3_0(forward: crate::UnityEngine::Vector3, upwards: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion = "LookRotation";
            inst fn Normalize_1() = "Normalize";
            static fn Normalize_ByRef0(q: __il::ByRef<crate::UnityEngine::Quaternion>) -> crate::UnityEngine::Quaternion = "Normalize";
            static fn RotateTowards(from: crate::UnityEngine::Quaternion, to: crate::UnityEngine::Quaternion, maxDegreesDelta: f32) -> crate::UnityEngine::Quaternion;
            inst fn SetLookRotation_ByRef_ByRef2(view: __il::ByRef<crate::UnityEngine::Vector3>, up: __il::ByRef<crate::UnityEngine::Vector3>) = "SetLookRotation";
            inst fn SetLookRotation_Vector3_0(view: crate::UnityEngine::Vector3) = "SetLookRotation";
            inst fn SetLookRotation_Vector3_Vector3_1(view: crate::UnityEngine::Vector3, up: crate::UnityEngine::Vector3) = "SetLookRotation";
            static fn Slerp(a: crate::UnityEngine::Quaternion, b: crate::UnityEngine::Quaternion, t: f32) -> crate::UnityEngine::Quaternion;
            static fn SlerpUnclamped_ByRef_ByRef1(a: __il::ByRef<crate::UnityEngine::Quaternion>, b: __il::ByRef<crate::UnityEngine::Quaternion>, t: f32) -> crate::UnityEngine::Quaternion = "SlerpUnclamped";
            static fn SlerpUnclamped_Quaternion_Quaternion0(a: crate::UnityEngine::Quaternion, b: crate::UnityEngine::Quaternion, t: f32) -> crate::UnityEngine::Quaternion = "SlerpUnclamped";
            inst fn ToAngleAxis(angle: __il::ByRefMut<f32>, axis: __il::ByRefMut<crate::UnityEngine::Vector3>);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(x: f32, y: f32, z: f32, w: f32) = ".ctor";
            inst fn get_eulerAngles() -> crate::UnityEngine::Vector3;
            static fn get_identity() -> crate::UnityEngine::Quaternion;
            inst fn get_normalized() -> crate::UnityEngine::Quaternion;
            static fn op_Equality(lhs: crate::UnityEngine::Quaternion, rhs: crate::UnityEngine::Quaternion) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::Quaternion, rhs: crate::UnityEngine::Quaternion) -> bool;
            static fn op_Multiply_Quaternion0(lhs: crate::UnityEngine::Quaternion, rhs: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion = "op_Multiply";
            static fn op_Multiply_Vector3_1(rotation: crate::UnityEngine::Quaternion, point: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "op_Multiply";
            inst fn set_eulerAngles(value: crate::UnityEngine::Vector3);
        }
    }
}
