use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+quaternion")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "quaternion", feature = "Unity+Mathematics+quaternion")]
    struct quaternion {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::quaternion>,
            crate::System::IFormattable,
        }
        fields {
            pub value: crate::Unity::Mathematics::float4,
        }
        methods {
            static fn AxisAngle(axis: crate::Unity::Mathematics::float3, angle: f32) -> crate::Unity::Mathematics::quaternion;
            virtual(0) fn Equals_Il2CppObject1(x: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_quaternion0(x: crate::Unity::Mathematics::quaternion) -> bool = "Equals";
            static fn EulerXYZ_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::quaternion = "EulerXYZ";
            static fn EulerXYZ_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion = "EulerXYZ";
            static fn EulerXZY_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::quaternion = "EulerXZY";
            static fn EulerXZY_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion = "EulerXZY";
            static fn EulerYXZ_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::quaternion = "EulerYXZ";
            static fn EulerYXZ_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion = "EulerYXZ";
            static fn EulerYZX_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::quaternion = "EulerYZX";
            static fn EulerYZX_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion = "EulerYZX";
            static fn EulerZXY_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::quaternion = "EulerZXY";
            static fn EulerZXY_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion = "EulerZXY";
            static fn EulerZYX_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::quaternion = "EulerZYX";
            static fn EulerZYX_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion = "EulerZYX";
            static fn Euler_f32_f32_f32_math_RotationOrder1(x: f32, y: f32, z: f32, order: crate::Unity::Mathematics::math_RotationOrder) -> crate::Unity::Mathematics::quaternion = "Euler";
            static fn Euler_float3_math_RotationOrder0(xyz: crate::Unity::Mathematics::float3, order: crate::Unity::Mathematics::math_RotationOrder) -> crate::Unity::Mathematics::quaternion = "Euler";
            virtual(2) fn GetHashCode() -> i32;
            static fn LookRotation(forward: crate::Unity::Mathematics::float3, up: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion;
            static fn LookRotationSafe(forward: crate::Unity::Mathematics::float3, up: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::quaternion;
            static fn RotateX(angle: f32) -> crate::Unity::Mathematics::quaternion;
            static fn RotateY(angle: f32) -> crate::Unity::Mathematics::quaternion;
            static fn RotateZ(angle: f32) -> crate::Unity::Mathematics::quaternion;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_f32_f32_f32_f32_0(x: f32, y: f32, z: f32, w: f32) = ".ctor";
            inst fn _ctor_float3x3_2(m: crate::Unity::Mathematics::float3x3) = ".ctor";
            inst fn _ctor_float4_1(value: crate::Unity::Mathematics::float4) = ".ctor";
            inst fn _ctor_float4x4_3(m: crate::Unity::Mathematics::float4x4) = ".ctor";
            static fn op_Implicit_Quaternion1(q: crate::UnityEngine::Quaternion) -> crate::Unity::Mathematics::quaternion = "op_Implicit";
            static fn op_Implicit_float4_2(v: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::quaternion = "op_Implicit";
            static fn op_Implicit_quaternion0(q: crate::Unity::Mathematics::quaternion) -> crate::UnityEngine::Quaternion = "op_Implicit";
        }
    }
}
