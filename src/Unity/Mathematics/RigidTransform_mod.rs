use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+RigidTransform")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "RigidTransform", feature = "Unity+Mathematics+RigidTransform")]
    struct RigidTransform {
        fields {
            pub rot: crate::Unity::Mathematics::quaternion,
            pub pos: crate::Unity::Mathematics::float3,
        }
        methods {
            static fn AxisAngle(axis: crate::Unity::Mathematics::float3, angle: f32) -> crate::Unity::Mathematics::RigidTransform;
            virtual(0) fn Equals_Il2CppObject1(x: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RigidTransform0(x: crate::Unity::Mathematics::RigidTransform) -> bool = "Equals";
            static fn EulerXYZ_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::RigidTransform = "EulerXYZ";
            static fn EulerXYZ_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::RigidTransform = "EulerXYZ";
            static fn EulerXZY_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::RigidTransform = "EulerXZY";
            static fn EulerXZY_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::RigidTransform = "EulerXZY";
            static fn EulerYXZ_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::RigidTransform = "EulerYXZ";
            static fn EulerYXZ_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::RigidTransform = "EulerYXZ";
            static fn EulerYZX_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::RigidTransform = "EulerYZX";
            static fn EulerYZX_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::RigidTransform = "EulerYZX";
            static fn EulerZXY_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::RigidTransform = "EulerZXY";
            static fn EulerZXY_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::RigidTransform = "EulerZXY";
            static fn EulerZYX_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::RigidTransform = "EulerZYX";
            static fn EulerZYX_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::RigidTransform = "EulerZYX";
            static fn Euler_f32_f32_f32_math_RotationOrder1(x: f32, y: f32, z: f32, order: crate::Unity::Mathematics::math_RotationOrder) -> crate::Unity::Mathematics::RigidTransform = "Euler";
            static fn Euler_float3_math_RotationOrder0(xyz: crate::Unity::Mathematics::float3, order: crate::Unity::Mathematics::math_RotationOrder) -> crate::Unity::Mathematics::RigidTransform = "Euler";
            virtual(2) fn GetHashCode() -> i32;
            static fn RotateX(angle: f32) -> crate::Unity::Mathematics::RigidTransform;
            static fn RotateY(angle: f32) -> crate::Unity::Mathematics::RigidTransform;
            static fn RotateZ(angle: f32) -> crate::Unity::Mathematics::RigidTransform;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn Translate(vector: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::RigidTransform;
            inst fn _ctor_float3x3_float3_1(rotation: crate::Unity::Mathematics::float3x3, translation: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_float4x4_2(transform: crate::Unity::Mathematics::float4x4) = ".ctor";
            inst fn _ctor_quaternion_float3_0(rotation: crate::Unity::Mathematics::quaternion, translation: crate::Unity::Mathematics::float3) = ".ctor";
        }
    }
}
