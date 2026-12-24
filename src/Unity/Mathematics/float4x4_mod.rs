use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+float4x4")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "float4x4", feature = "Unity+Mathematics+float4x4")]
    struct float4x4 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::float4x4>,
            crate::System::IFormattable,
        }
        fields {
            pub c0: crate::Unity::Mathematics::float4,
            pub c1: crate::Unity::Mathematics::float4,
            pub c2: crate::Unity::Mathematics::float4,
            pub c3: crate::Unity::Mathematics::float4,
        }
        methods {
            static fn AxisAngle(axis: crate::Unity::Mathematics::float3, angle: f32) -> crate::Unity::Mathematics::float4x4;
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_float4x4_0(rhs: crate::Unity::Mathematics::float4x4) -> bool = "Equals";
            static fn EulerXYZ_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::float4x4 = "EulerXYZ";
            static fn EulerXYZ_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4 = "EulerXYZ";
            static fn EulerXZY_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::float4x4 = "EulerXZY";
            static fn EulerXZY_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4 = "EulerXZY";
            static fn EulerYXZ_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::float4x4 = "EulerYXZ";
            static fn EulerYXZ_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4 = "EulerYXZ";
            static fn EulerYZX_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::float4x4 = "EulerYZX";
            static fn EulerYZX_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4 = "EulerYZX";
            static fn EulerZXY_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::float4x4 = "EulerZXY";
            static fn EulerZXY_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4 = "EulerZXY";
            static fn EulerZYX_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::float4x4 = "EulerZYX";
            static fn EulerZYX_float3_0(xyz: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4 = "EulerZYX";
            static fn Euler_f32_f32_f32_math_RotationOrder1(x: f32, y: f32, z: f32, order: crate::Unity::Mathematics::math_RotationOrder) -> crate::Unity::Mathematics::float4x4 = "Euler";
            static fn Euler_float3_math_RotationOrder0(xyz: crate::Unity::Mathematics::float3, order: crate::Unity::Mathematics::math_RotationOrder) -> crate::Unity::Mathematics::float4x4 = "Euler";
            virtual(2) fn GetHashCode() -> i32;
            static fn LookAt(eye: crate::Unity::Mathematics::float3, target: crate::Unity::Mathematics::float3, up: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4;
            static fn Ortho(width: f32, height: f32, near: f32, far: f32) -> crate::Unity::Mathematics::float4x4;
            static fn OrthoOffCenter(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> crate::Unity::Mathematics::float4x4;
            static fn PerspectiveFov(verticalFov: f32, aspect: f32, near: f32, far: f32) -> crate::Unity::Mathematics::float4x4;
            static fn PerspectiveOffCenter(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> crate::Unity::Mathematics::float4x4;
            static fn RotateX(angle: f32) -> crate::Unity::Mathematics::float4x4;
            static fn RotateY(angle: f32) -> crate::Unity::Mathematics::float4x4;
            static fn RotateZ(angle: f32) -> crate::Unity::Mathematics::float4x4;
            static fn Scale_f32_0(s: f32) -> crate::Unity::Mathematics::float4x4 = "Scale";
            static fn Scale_f32_f32_f32_1(x: f32, y: f32, z: f32) -> crate::Unity::Mathematics::float4x4 = "Scale";
            static fn Scale_float3_2(scales: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4 = "Scale";
            static fn TRS(translation: crate::Unity::Mathematics::float3, rotation: crate::Unity::Mathematics::quaternion, scale: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn Translate(vector: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4x4;
            inst fn _ctor_RigidTransform13(transform: crate::Unity::Mathematics::RigidTransform) = ".ctor";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool4x4_4(v: crate::Unity::Mathematics::bool4x4) = ".ctor";
            inst fn _ctor_double4x4_10(v: crate::Unity::Mathematics::double4x4) = ".ctor";
            inst fn _ctor_f32_2(v: f32) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_1(m00: f32, m01: f32, m02: f32, m03: f32, m10: f32, m11: f32, m12: f32, m13: f32, m20: f32, m21: f32, m22: f32, m23: f32, m30: f32, m31: f32, m32: f32, m33: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float3x3_float3_11(rotation: crate::Unity::Mathematics::float3x3, translation: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_float4_float4_float4_float4_0(c0: crate::Unity::Mathematics::float4, c1: crate::Unity::Mathematics::float4, c2: crate::Unity::Mathematics::float4, c3: crate::Unity::Mathematics::float4) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int4x4_6(v: crate::Unity::Mathematics::int4x4) = ".ctor";
            inst fn _ctor_quaternion_float3_12(rotation: crate::Unity::Mathematics::quaternion, translation: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint4x4_8(v: crate::Unity::Mathematics::uint4x4) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::float4 as __il::ByRefMut<crate::Unity::Mathematics::float4>;
            static fn op_Addition_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Addition";
            static fn op_Addition_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::float4x4 = "op_Addition";
            static fn op_Addition_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4;
            static fn op_Division_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Division";
            static fn op_Division_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::float4x4 = "op_Division";
            static fn op_Division_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Division";
            static fn op_Equality_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_Equality_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_Equality_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::float4x4 = "op_Explicit";
            static fn op_Explicit_bool4x4_1(v: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::float4x4 = "op_Explicit";
            static fn op_Explicit_double4x4_3(v: crate::Unity::Mathematics::double4x4) -> crate::Unity::Mathematics::float4x4 = "op_Explicit";
            static fn op_Explicit_f64_2(v: f64) -> crate::Unity::Mathematics::float4x4 = "op_Explicit";
            static fn op_GreaterThanOrEqual_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThan";
            static fn op_GreaterThan_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThan";
            static fn op_GreaterThan_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThan";
            static fn op_Implicit_Matrix4x4_5(m: crate::UnityEngine::Matrix4x4) -> crate::Unity::Mathematics::float4x4 = "op_Implicit";
            static fn op_Implicit_f32_0(v: f32) -> crate::Unity::Mathematics::float4x4 = "op_Implicit";
            static fn op_Implicit_float4x4_6(m: crate::Unity::Mathematics::float4x4) -> crate::UnityEngine::Matrix4x4 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::float4x4 = "op_Implicit";
            static fn op_Implicit_int4x4_2(v: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::float4x4 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::float4x4 = "op_Implicit";
            static fn op_Implicit_uint4x4_4(v: crate::Unity::Mathematics::uint4x4) -> crate::Unity::Mathematics::float4x4 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4;
            static fn op_Inequality_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_Inequality_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_Inequality_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_LessThanOrEqual_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::bool4x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThanOrEqual";
            static fn op_LessThan_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThan";
            static fn op_LessThan_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::bool4x4 = "op_LessThan";
            static fn op_LessThan_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThan";
            static fn op_Modulus_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Modulus";
            static fn op_Modulus_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::float4x4 = "op_Modulus";
            static fn op_Modulus_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Modulus";
            static fn op_Multiply_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Multiply";
            static fn op_Multiply_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::float4x4 = "op_Multiply";
            static fn op_Multiply_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Multiply";
            static fn op_Subtraction_f32_float4x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Subtraction";
            static fn op_Subtraction_float4x4_f32_1(lhs: crate::Unity::Mathematics::float4x4, rhs: f32) -> crate::Unity::Mathematics::float4x4 = "op_Subtraction";
            static fn op_Subtraction_float4x4_float4x4_0(lhs: crate::Unity::Mathematics::float4x4, rhs: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4;
        }
    }
}
